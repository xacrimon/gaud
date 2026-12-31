//! The page with current and previously watched grids, and the characters without an order.

use super::frame::Frame;
use super::{addresses, frame, listing};
use crate::components::{self, FIELD, LABEL, SUBMIT};
use crate::data::{NOW, Rng, Universe};
use crate::{App, Page, Who, fmt};
use gaud::{Html, component, html, text};

const MAX_STRUCTURE: u32 = 500;

const ID: &str = "wabbit-grids";
// The ids of the elements that are kept up to date.
const WATCHED: &str = "wabbit-grids-watched";
const IDLE: &str = "wabbit-grids-idle";
const BEFORE: &str = "wabbit-grids-before";

/// An order for a character to watch the grid of a structure.
pub struct Watch {
    pub character_name: String,
    pub structure_id: u64,
    /// The name of the structure, or `#id` if it isn't known.
    pub name: String,
    /// `None` while the order is active.
    pub ended_at: Option<i64>,
}

/// The structure a character is docked in.
struct Docked {
    name: Option<String>,
}

struct Location {
    /// The name of the system.
    system: String,
    /// `None` if the character is in space.
    docked: Option<Docked>,
}

/// One of our characters that is online.
struct Character {
    id: u64,
    name: String,
    /// `None` until EVE has told us.
    location: Option<Location>,
}

/// How far a character is with an order that it isn't watching for yet.
enum Progress {
    /// Why it gave up.
    Stuck(String),
    /// It is in the structure. This has why it lost the grid, if it reported a reason.
    There(Option<String>),
    NoRoute,
    /// The number of jumps left.
    OnTheWay(u64),
}

/// An active order with what is known about it.
struct Ongoing {
    watch: Watch,
    /// The number of ships on the grid, or `None` if it isn't being watched right now.
    live: Option<u64>,
    /// `None` if the character isn't online.
    character: Option<Character>,
    progress: Progress,
}

pub struct Grids {
    frame: Frame,
    /// The reason an order couldn't be made.
    problem: Option<String>,
    watched: Vec<Ongoing>,
    /// Online characters without an order.
    idle: Vec<Character>,
    ended: Vec<Watch>,
}

fn show<'a>(cx: &'a App, shown: &'a Grids) -> Html<'a> {
    html!(cx,
        @frame::page(&shown.frame) {
            @components::section_head("grids") {
                @components::note { "who comes and goes at a structure, seen by a character docked in it" }
            }
            @frame::live(text!("/_" <addresses::GRIDS> "/live")) { @listed(shown) }
        }
    )
}

/// Renders the parts that are kept up to date.
///
/// The form isn't one of them, since that could interrupt someone typing in it.
fn news<'a>(cx: &'a App, shown: &'a Grids) -> Html<'a> {
    html!(cx,
        @frame::piece(WATCHED) { @watched(shown) }
        @frame::piece(IDLE) { @idle(shown) }
        @frame::piece(BEFORE) { @before(shown) }
    )
}

/// The answer to an order, which is the list again.
fn ordered<'a>(cx: &'a App, shown: &'a Grids) -> Html<'a> {
    html!(cx, @listed(shown))
}

/// Renders the watched grids, the characters without an order and the previously watched grids.
#[component]
fn listed(cx: &App, shown: &Grids) -> Html {
    html!(cx,
        div id=<ID> {
            @listing::problem(shown.problem.as_deref())
            @watched(shown)
            @components::section_head("characters") {
                @components::note { "when docked in a structure, they can watch its grid or fly to another" }
            }
            @if !shown.idle.is_empty() {
                @travel(&shown.idle)
            }
            @idle(shown)
            @before(shown)
        }
    )
}

#[component]
fn watched(cx: &App, shown: &Grids) -> Html {
    html!(cx,
        div id=<WATCHED> {
            @if shown.watched.is_empty() {
                @components::empty("No grids are being watched.")
            } @else {
                @listing::table_of(&["structure", "watched by", "on grid", ""]) {
                    @for one in &shown.watched {
                        @ongoing(one)
                    }
                }
            }
        }
    )
}

#[component]
fn idle(cx: &App, shown: &Grids) -> Html {
    html!(cx,
        div id=<IDLE> {
            @if shown.idle.is_empty() {
                @components::empty("No other characters are online.")
            } @else {
                @listing::table_of(&["name", "where", ""]) {
                    @for one in &shown.idle {
                        @character(one)
                    }
                }
            }
        }
    )
}

#[component]
fn before(cx: &App, shown: &Grids) -> Html {
    html!(cx,
        div id=<BEFORE> {
            @if !shown.ended.is_empty() {
                @components::section_head("watched before") {}
                @listing::table_of(&["structure", "until"]) {
                    @for watch in &shown.ended {
                        @listing::row {
                            @listing::name { @link(watch) }
                            @listing::cell { @if let Some(at) = watch.ended_at { (fmt::timestamp(at)) } }
                        }
                    }
                }
            }
        }
    )
}

#[component]
pub fn link(cx: &App, watch: &Watch) -> Html {
    html!(cx,
        a class="text-ink-strong hover:text-accent" href=(addresses::grid(watch.structure_id)) {
            (watch.name)
        }
    )
}

#[component]
fn ongoing(cx: &App, one: &Ongoing) -> Html {
    let watch = &one.watch;
    html!(cx,
        @listing::row {
            @listing::name { @link(watch) }
            @listing::cell { (watch.character_name) }
            @listing::cell {
                @match one.live {
                    Some(count) => (count),
                    None => @why_not(one),
                }
            }
            @listing::last {
                @listing::action(
                    "stop",
                    text!((addresses::grid(watch.structure_id)) "/stop"),
                    ID,
                    Some(text!(
                        "Stop watching " (watch.name) "? If " (watch.character_name)
                        " is on the way there, it will still finish the trip and dock."
                    )),
                )
            }
        }
    )
}

/// Renders the reason a grid isn't being watched even though there is an order for it.
#[component]
fn why_not(cx: &App, one: &Ongoing) -> Html {
    let Some(character) = &one.character else {
        return html!(cx, span class="text-loss" { "not online" });
    };
    let place = place(character);

    match &one.progress {
        Progress::Stuck(why) => html!(cx, span class="text-loss" { "gave up " (place) ": " (why) }),
        Progress::There(None) => html!(cx, "waiting for EVE"),
        Progress::There(Some(problem)) => html!(cx, span class="text-loss" { (problem) }),
        Progress::NoRoute => html!(cx, span class="text-loss" { "no route there, " (place) }),
        Progress::OnTheWay(jumps) => html!(cx,
            "on the way, " (jumps) @if *jumps == 1 { " jump" } @else { " jumps" } " left, " (place)
        ),
    }
}

fn place(character: &Character) -> String {
    let Some(location) = &character.location else {
        return "somewhere".to_owned();
    };

    match &location.docked {
        Some(Docked { name: Some(name) }) => format!("in {name}"),
        Some(_) => format!("docked in {}", location.system),
        None => format!("in space in {}", location.system),
    }
}

/// Renders the form that sends an idle character to a structure.
#[component]
fn travel(cx: &App, idle: &[Character]) -> Html {
    html!(cx,
        @listing::posting(
            text!(<addresses::GRIDS> "/travel"),
            ID,
            Some(listing::ADDING),
            &[422],
            false,
        ) {
            @listing::failure("Could not send that character.")
            label class=<LABEL> for="structure" { "send to a structure" }
            div class="flex max-w-2xl flex-wrap gap-1.5" {
                select class="h-[30px] border border-line-strong bg-bg px-2 font-mono text-xs"
                    name="character_id"
                    aria-label="character" {
                    @for character in idle {
                        option value=(character.id) { (character.name) }
                    }
                }
                input class=<FIELD>
                    id="structure"
                    type="text"
                    name="structure"
                    placeholder="structure id, or a link copied from the game"
                    maxlength=(MAX_STRUCTURE)
                    autocomplete="off"
                    required;
                button class=<SUBMIT> type="submit" { "go" }
            }
            p class="font-mono text-xs text-ink-muted" {
                "The character leaves its ship behind and flies there in its capsule, through high "
                "security space where possible. It may get killed on the way."
            }
        }
    )
}

#[component]
fn character(cx: &App, character: &Character) -> Html {
    let (place, docked) = match &character.location {
        None => ("not known yet".to_owned(), false),
        Some(location) => (
            place(character),
            matches!(location.docked, Some(Docked { name: Some(_) })),
        ),
    };

    // The cell of the action is there even if it is empty.
    html!(cx,
        @listing::row {
            @listing::name { (character.name) }
            @listing::cell { (place) }
            @listing::last {
                @if docked {
                    @watch(character)
                }
            }
        }
    )
}

#[component]
fn watch(cx: &App, character: &Character) -> Html {
    html!(cx,
        @listing::posting(&addresses::GRIDS, ID, None, &[422], false) {
            input type="hidden" name="character_id" value=(character.id);
            button class="font-mono text-xs text-ink-muted hover:text-accent" type="submit" { "watch" }
        }
    )
}

const STRUCTURES: &[&str] = &[
    "Fort Knocks",
    "The Quiet <Harbor>",
    "Mothership Bellicose",
    "Trade & Tether",
    "Ashgrove \"Home\" Citadel",
    "Dunmere Refinery",
    "Gate Watch 7",
    "Halloran's Rest",
    "Deep Reach Forward Base",
    "Pemberton Yards",
];

/// Makes up the id of a structure.
pub fn structure_id(rng: &mut Rng) -> u64 {
    rng.range(1_030_000_000_000, 1_050_000_000_000)
}

/// Makes up the name of a structure in `system`, which starts with the name of the system.
pub fn structure_name(rng: &mut Rng, system: &str) -> String {
    format!("{system} - {}", rng.pick(STRUCTURES))
}

fn made_character(universe: &Universe, rng: &mut Rng) -> Character {
    let pilot = &universe.pilots[rng.index(universe.pilots.len())];
    let location = (!rng.chance(10)).then(|| {
        let system = universe.system(rng).name;
        Location {
            docked: (!rng.chance(25)).then(|| Docked {
                name: (!rng.chance(20)).then(|| structure_name(rng, &system)),
            }),
            system,
        }
    });

    Character {
        id: pilot.character.id,
        name: pilot.character.name.clone(),
        location,
    }
}

fn made_watch(universe: &Universe, rng: &mut Rng, by: &str, ended: bool) -> Watch {
    let structure_id = structure_id(rng);
    let system = universe.system(rng).name;

    Watch {
        character_name: by.to_owned(),
        structure_id,
        name: match rng.chance(8) {
            true => format!("#{structure_id}"),
            false => structure_name(rng, &system),
        },
        ended_at: ended.then(|| NOW - rng.range(600, 90 * 86_400) as i64),
    }
}

fn generate(
    universe: &Universe,
    rng: &mut Rng,
    watched: usize,
    idle: usize,
    ended: usize,
) -> Grids {
    let watched = (0..watched)
        .map(|at| {
            let character = made_character(universe, rng);
            let watch = made_watch(universe, rng, &character.name, false);
            // Most grids are being watched. The others each have a reason why not.
            let live = (at % 3 != 2).then(|| rng.range(0, 40));
            let progress = match rng.range(0, 6) {
                0 => Progress::Stuck("the route goes through a system it was killed in".to_owned()),
                1 => Progress::There(Some("EVE stopped sending the grid".to_owned())),
                2 => Progress::There(None),
                3 => Progress::NoRoute,
                _ => Progress::OnTheWay(rng.range(1, 30)),
            };
            Ongoing {
                watch,
                live,
                character: (live.is_some() || !rng.chance(20)).then_some(character),
                progress,
            }
        })
        .collect();
    let mut ended: Vec<Watch> = (0..ended)
        .map(|_| {
            let by = &universe.pilots[rng.index(universe.pilots.len())]
                .character
                .name;
            made_watch(universe, rng, by, true)
        })
        .collect();
    ended.sort_by(|a, b| a.name.cmp(&b.name));

    Grids {
        frame: Frame::new("Grids", addresses::GRIDS),
        problem: None,
        watched,
        idle: (0..idle).map(|_| made_character(universe, rng)).collect(),
        ended,
    }
}

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let rng = &mut Rng::new(300);

    pages.push(Page::new(
        "wabbit_grids",
        "/wabbit/grids",
        Who::User,
        generate(universe, rng, 9, 6, 24),
        show,
    ));
    pages.push(Page::new(
        "wabbit_grids_empty",
        "/wabbit/grids",
        Who::User,
        generate(universe, rng, 0, 0, 0),
        show,
    ));
    pages.push(Page::new(
        "wabbit_grids_live",
        "/_/wabbit/grids/live",
        Who::User,
        generate(universe, rng, 5, 3, 12),
        news,
    ));
    let mut refused = generate(universe, rng, 4, 5, 8);
    refused.problem = Some("No structure id found in that.".to_owned());
    pages.push(Page::new(
        "wabbit_grids_travel_refused",
        "POST /wabbit/grids/travel",
        Who::User,
        refused,
        ordered,
    ));
}
