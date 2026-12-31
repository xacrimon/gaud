//! The page with the Triglavian sites in Pochven: those that are up, and when each came and went.
//!
//! Both lists use the filter from the form between them, which is stored in the query string.
//! The first page is kept up to date. It also lists our characters there, since they are who
//! sees the sites, and has the form that sends more of them.

use super::filter_fields::{self, Asked};
use super::filters::{Kind, Mistakes, Source, Typed};
use super::frame::{self, Frame};
use super::history_list::{UNSEEN, cursor, duration, stay};
use super::listing::{self, CELL};
use super::{addresses, paging};
use crate::components::{self, HEADING, LABEL, SUBMIT};
use crate::data::{NOW, Named, Rng, System, Universe};
use crate::{App, Page, Who, fmt};
use gaud::{Html, component, html};

/// Changes per page.
const LIMIT: usize = 100;

// The ids of the elements that are kept up to date. The forms aren't among them, since that
// could interrupt someone filling them in.
const UP: &str = "sites-up";
const HEAD: &str = "sites-head";
const CHANGES: &str = "sites-changes";
const PRESENT: &str = "sites-present";
// This has the form that sends characters and the list of those that are present.
const CHARACTERS: &str = "sites-characters";

/// Where a character is docked. An NPC station has no name of its own.
struct Docked {
    name: Option<String>,
}

struct Location {
    system: System,
    docked: Option<Docked>,
}

/// The system a character is flying to and the jumps left.
struct Heading {
    end: String,
    left: u32,
    /// Whether it's going to Jita, where it buys a filament.
    to_jita: bool,
}

/// One of our characters that is in Pochven, or was ordered to go there.
struct Present {
    id: u64,
    name: String,
    /// `None` if it's offline.
    location: Option<Location>,
    has_order: bool,
    why_stuck: Option<String>,
    /// Only set if it has an order.
    heading: Option<Heading>,
}

struct Ours {
    present: Vec<Present>,
    /// The online characters that can be sent to a station in Pochven.
    idle: Vec<Named>,
}

/// A site that is up.
struct Up {
    system: System,
    site: String,
    /// When it was first seen, and whether we saw it appear.
    since: i64,
    since_known: bool,
}

struct SiteChange {
    system: System,
    site: String,
    /// Whether it appeared or disappeared.
    appeared: bool,
    at: i64,
    /// False if it happened while nobody was watching.
    seen: bool,
    /// How long the site was there, or `None` if it has only just appeared. This is a lower
    /// bound if `lasted_known` is false.
    lasted: Option<i64>,
    lasted_known: bool,
}

struct Shown {
    asked: Asked,
    /// The sites that are up. Only set on the first page, and if the period doesn't have an end.
    up: Option<Vec<Up>>,
    changes: Vec<SiteChange>,
    /// The value of `before` for the next page, or `None` if this is the last one.
    older: Option<String>,
    /// When we last got the sites from EVE, and whether that is recent.
    heard: Option<i64>,
    is_watched: bool,
    ours: Ours,
}

struct Sites {
    frame: Frame,
    shown: Shown,
}

/// Our characters after one of them couldn't be sent.
struct Refused {
    ours: Ours,
    problem: String,
}

fn sites_page<'a>(cx: &'a App, sites: &'a Sites) -> Html<'a> {
    html!(cx, @frame::page(&sites.frame) { @render(&sites.shown) })
}

/// Renders an update to the first page, as the stream sends it.
fn sites_live<'a>(cx: &'a App, sites: &'a Sites) -> Html<'a> {
    news(cx, &sites.shown)
}

/// Renders our characters in response to an order to send one to Pochven.
fn travel<'a>(cx: &'a App, refused: &'a Refused) -> Html<'a> {
    characters(cx, &refused.ours, Some(&refused.problem))
}

#[component]
fn render(cx: &App, shown: &Shown) -> Html {
    let asked = &shown.asked;
    let first = asked.scrolled.before.is_empty();
    let content = html!(cx,
        // This isn't about the filter or the period, so the other pages leave it out.
        @if first {
            @characters(&shown.ours, None)
        }
        @up(shown)
        @head(shown)
        form class="flex flex-col gap-3 border-b border-line px-4 py-3" action=<addresses::SITES> {
            @filter_fields::render(&asked.typed, &asked.mistakes, &[Source::Sites], true, "sites")
            @paging::period_row(&asked.scrolled.period, &|since, until| {
                asked.link(addresses::SITES, &[("from", since), ("until", until)])
            })
        }
        @changes(shown)
    );

    html!(cx,
        @if !first || !asked.mistakes.0.is_empty() {
            (content)
        } @else {
            @frame::live(&asked.link(&format!("/_{}/live", addresses::SITES), &[]), &content)
        }
    )
}

/// Renders the partials that keep the first page up to date.
#[component]
fn news(cx: &App, shown: &Shown) -> Html {
    html!(cx,
        @frame::piece(PRESENT) { @present(&shown.ours) }
        @frame::piece(UP) { @up(shown) }
        @frame::piece(HEAD) { @head(shown) }
        @frame::piece(CHANGES) { @changes(shown) }
    )
}

/// Renders our characters. `problem` is the reason one couldn't be sent.
#[component]
fn characters(cx: &App, ours: &Ours, problem: Option<&str>) -> Html {
    html!(cx,
        div id=<CHARACTERS> {
            @listing::problem(problem)
            @components::section_head("our characters", Some("each sees who is in its system"), None)
            @if !ours.idle.is_empty() {
                @send(&ours.idle)
            }
            @present(ours)
        }
    )
}

/// Renders the form that sends a character to Pochven.
#[component]
fn send(cx: &App, idle: &[Named]) -> Html {
    html!(cx,
        @listing::posting(
            &format!("{}/travel", addresses::SITES),
            &format!("#{CHARACTERS}"),
            Some(listing::ADDING),
            &[422],
            false,
        ) {
            @listing::failure("Could not send that character.")
            label class=<LABEL> for="traveller" { "send to pochven" }
            div class="flex max-w-2xl flex-wrap gap-1.5" {
                select class="h-[30px] border border-line-strong bg-bg px-2 font-mono text-xs"
                    id="traveller"
                    name="character_id" {
                    @for character in idle {
                        option value=(character.id) { (character.name) }
                    }
                }
                button class=<SUBMIT> type="submit" { "send" }
            }
            p class="font-mono text-xs text-ink-muted" {
                "The character docks in an NPC station, in a system where none of the others are if \
                 possible. From outside Pochven it first flies to Jita and buys a filament with its \
                 own ISK, for which it claims the daily goal for gate jumps if needed. It leaves any \
                 ship but a corvette behind, and may get killed on the way."
            }
        }
    )
}

#[component]
fn present(cx: &App, ours: &Ours) -> Html {
    html!(cx,
        div id=<PRESENT> {
            @if ours.present.is_empty() {
                @components::empty("None are in Pochven or on their way there.")
            } @else {
                @listing::table_of(&["name", "system", "where", ""]) {
                    @for one in &ours.present {
                        @listing::row(
                            &html!(cx, (one.name)),
                            &[
                                html!(cx,
                                    @if let Some(location) = &one.location {
                                        @frame::system(&location.system, None, None)
                                    }
                                ),
                                whereabouts(cx, one),
                            ],
                            // A character without an order gets an empty cell.
                            Some(&html!(cx, @if one.has_order { @stop(one) })),
                        )
                    }
                }
            }
        }
    )
}

#[component]
fn stop(cx: &App, one: &Present) -> Html {
    html!(cx,
        @listing::action(
            "stop",
            &format!("{}/travel/{}/stop", addresses::SITES, one.id),
            &format!("#{CHARACTERS}"),
            Some(&format!(
                "Stop sending {} to Pochven? If it is in space, it will still dock at the station \
                 it is flying to.",
                one.name,
            )),
        )
    )
}

/// Renders where a character is, and how its order is going if it has one.
#[component]
fn whereabouts(cx: &App, one: &Present) -> Html {
    html!(cx,
        @match &one.location {
            None => span class="text-loss" { "not online, goes on once it is" },
            Some(location) => {
                (place(location))
                @if !one.has_order {
                } @else if let Some(why) = &one.why_stuck {
                    ", "
                    span class="text-loss" { (why) }
                } @else if let Some(heading) = &one.heading {
                    @if heading.to_jita && heading.left == 0 {
                        ", getting a filament"
                    } @else {
                        ", on its way to " (heading.end) ", " (counted(heading.left, "jump")) " left"
                    }
                }
            }
        }
    )
}

fn place(location: &Location) -> &str {
    match &location.docked {
        None => "in space",
        Some(Docked { name: Some(name) }) => name,
        Some(Docked { name: None }) => "docked",
    }
}

/// Formats a number with its noun, such as `1 jump` or `3 jumps`.
fn counted(number: u32, what: &str) -> String {
    format!("{number} {what}{}", if number == 1 { "" } else { "s" })
}

#[component]
fn up(cx: &App, shown: &Shown) -> Html {
    let Some(up) = &shown.up else {
        return html!(cx, div id=<UP> {});
    };

    let mut ordered: Vec<&Up> = up.iter().collect();
    ordered.sort_by_key(|one| (&one.system.name, &one.site));
    let heading = format!("sites: {} up", fmt::number(up.len() as u64));

    html!(cx,
        div id=<UP> {
            @noted_head(&heading) { @checked(shown) }
            @if shown.heard.is_none() {
                @components::empty("We haven't got the sites from EVE yet.")
            } @else if ordered.is_empty() {
                @components::empty(
                    if shown.asked.is_everything() { "No sites." } else { "No sites match the filter." }
                )
            } @else {
                @listing::table_of(&["system", "site", "up for", "first seen"]) {
                    @for one in &ordered {
                        @up_row(one, shown)
                    }
                }
            }
        }
    )
}

/// Renders the bar at the top of a section like `components::section_head`, with a note that
/// has markup in it.
#[component]
fn noted_head(cx: &App, heading: &str, note: &Html) -> Html {
    html!(cx,
        header class="flex flex-wrap items-center gap-x-4 gap-y-2 border-b border-line px-4 py-2" {
            h2 class=<HEADING> { (heading) }
            span class="font-mono text-xs text-ink-muted" { (note) }
        }
    )
}

/// Renders how old the list is, and what it takes to update it if nobody is watching.
#[component]
fn checked(cx: &App, shown: &Shown) -> Html {
    html!(cx,
        @match shown.heard.filter(|_| shown.is_watched) {
            Some(heard) => {
                span class="text-kill" { "watched" }
                ", last checked " (duration(cx.now - heard)) " ago"
            }
            None => {
                span class="text-loss" { "not watched" }
                @if let Some(heard) = shown.heard {
                    " since " (fmt::timestamp(heard))
                }
                ", which takes a character in Pochven with an up-to-date skynet"
            }
        }
    )
}

#[component]
fn up_row(cx: &App, one: &Up, shown: &Shown) -> Html {
    // If nobody is watching, we only know that it was there until then.
    let until = if shown.is_watched {
        cx.now
    } else {
        shown.heard.unwrap_or(cx.now)
    };
    let known = one.since_known && shown.is_watched;

    html!(cx,
        @listing::row(
            &system(cx, &one.system, &shown.asked),
            &[
                site(cx, &one.site),
                html!(cx, (stay(until - one.since, known))),
                html!(cx, (fmt::timestamp(one.since))),
            ],
            None,
        )
    )
}

#[component]
fn head(cx: &App, shown: &Shown) -> Html {
    html!(cx,
        div id=<HEAD> {
            @components::section_head(
                "history",
                Some("newest first, times can be some minutes late"),
                pager(cx, shown).as_ref(),
            )
        }
    )
}

fn pager<'a>(cx: &'a App, shown: &'a Shown) -> Option<Html<'a>> {
    let asked = &shown.asked;
    paging::scroller(
        cx,
        (!asked.scrolled.before.is_empty()).then(|| asked.link(addresses::SITES, &[])),
        shown
            .older
            .as_ref()
            .map(|older| asked.link(addresses::SITES, &[("before", older)])),
    )
}

#[component]
fn changes(cx: &App, shown: &Shown) -> Html {
    let nothing = if !shown.asked.mistakes.0.is_empty() {
        "The filter has errors, see above."
    } else if shown.asked.is_everything() {
        "Nothing yet."
    } else {
        "Nothing matches the filter."
    };

    html!(cx,
        div id=<CHANGES> {
            @if shown.changes.is_empty() {
                @components::empty(nothing)
            } @else {
                @listing::table_of(&["time", "system", "change"]) {
                    @for change in &shown.changes {
                        @change_row(change, shown)
                    }
                }
            }
            @paging::foot(pager(cx, shown).as_ref())
        }
    )
}

#[component]
fn change_row(cx: &App, change: &SiteChange, shown: &Shown) -> Html {
    let mut asides = Vec::new();
    if !change.seen {
        asides.push(UNSEEN.to_owned());
    }
    if let Some(lasted) = change.lasted {
        asides.push(after(lasted, change.lasted_known));
    }
    let asides = asides.join(", ");

    html!(cx,
        tr class="border-b border-line-soft" {
            td class={ <CELL> " text-ink-muted md:whitespace-nowrap" } { (fmt::timestamp(change.at)) }
            td class={ <CELL> " md:whitespace-nowrap" } { @system(&change.system, &shown.asked) }
            // `w-full` makes this cell take the remaining width.
            td class={ <CELL> " w-full text-ink-muted" } {
                @site(&change.site)
                " "
                span class=(if change.appeared { "text-kill" } else { "text-loss" }) {
                    (if change.appeared { "appeared" } else { "gone" })
                }
                " " (asides)
            }
        }
    )
}

/// Describes how long a site was there, such as `after about 2h 5m`.
///
/// The time is never exact, since we only see the sites every few minutes. If it isn't
/// `known`, the site was there for at least that long.
fn after(lasted: i64, known: bool) -> String {
    if known {
        format!("after about {}", duration(lasted))
    } else {
        format!("after {}", stay(lasted, false))
    }
}

#[component]
fn site(cx: &App, name: &str) -> Html {
    html!(cx, span class="text-ink-strong" { (name) })
}

/// Renders a system that links to the same page for just that system.
#[component]
fn system(cx: &App, system: &System, asked: &Asked) -> Html {
    let there = asked.link(
        addresses::SITES,
        &[("places", &format!("#{}", system.id)), ("exclude", "")],
    );

    html!(cx, @frame::system(system, Some(&there), None))
}

const SITES: [&str; 9] = [
    "World Ark Assault Flashpoint",
    "Stellar Observation Post",
    "Observatory Flashpoint",
    "Torpid Sleeper Hive",
    "Stellar Fleet Deployment Site",
    "Incipient Drone Swarm",
    "Bioadaptive <Cladeship> Nursery",
    "Werpost Assembly & Staging",
    "Cladistic Cache",
];

/// Makes up our characters, of which `idle` can be sent.
fn ours(universe: &Universe, rng: &mut Rng, pochven: &[System], idle: usize) -> Ours {
    let mut present: Vec<Present> = (0..9)
        .map(|at| {
            let character = &universe.pilots[200 + at * 3].character;
            let has_order = at % 3 != 0;
            let system = if has_order && rng.chance(60) {
                universe.system(rng)
            } else {
                rng.pick(pochven).clone()
            };
            let docked = rng.chance(65).then(|| Docked {
                name: rng.chance(70).then(|| {
                    format!(
                        "{} VII - Moon {} - Veles Clade <Bioadaptive> Lab",
                        system.name,
                        rng.range(1, 9)
                    )
                }),
            });
            let stuck = has_order && rng.chance(25);
            Present {
                id: character.id,
                name: character.name.clone(),
                location: (at != 4).then_some(Location { system, docked }),
                has_order,
                why_stuck: stuck
                    .then(|| "can't afford a filament, which costs 2.4m ISK".to_owned()),
                heading: (has_order && !stuck && at != 7).then(|| {
                    let to_jita = rng.chance(50);
                    Heading {
                        end: if to_jita {
                            "Jita".to_owned()
                        } else {
                            rng.pick(pochven).name.clone()
                        },
                        left: rng.range(0, 3) as u32 * rng.range(1, 14) as u32,
                        to_jita,
                    }
                }),
            }
        })
        .collect();
    present.sort_by(|one, other| one.name.cmp(&other.name));

    Ours {
        present,
        idle: (0..idle)
            .map(|at| universe.pilots[300 + at * 5].character.clone())
            .collect(),
    }
}

/// Makes up the changes of a page whose newest one happened at `newest`.
fn site_changes(rng: &mut Rng, pochven: &[System], newest: i64, limit: usize) -> Vec<SiteChange> {
    let mut at = newest;

    (0..limit)
        .map(|_| {
            at -= rng.range(1, 900) as i64;
            let appeared = rng.chance(50);
            let seen = !rng.chance(10);
            SiteChange {
                system: rng.pick(pochven).clone(),
                site: (*rng.pick(&SITES)).to_owned(),
                appeared,
                at,
                seen,
                lasted: (!appeared && !rng.chance(5)).then(|| rng.range(30, 40_000) as i64),
                lasted_known: seen && rng.chance(80),
            }
        })
        .collect()
}

fn sites_up(rng: &mut Rng, pochven: &[System], count: usize) -> Vec<Up> {
    (0..count)
        .map(|_| Up {
            system: rng.pick(pochven).clone(),
            site: (*rng.pick(&SITES)).to_owned(),
            since: NOW - rng.range(20, 30_000) as i64,
            since_known: rng.chance(85),
        })
        .collect()
}

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let rng = &mut Rng::new(203);
    let pochven = &universe.systems[40..67];
    let route = "/wabbit/sites";
    let frame = || Frame::new("Sites", addresses::SITES);

    let changes = site_changes(rng, pochven, NOW - 200, LIMIT);
    let first = Shown {
        asked: Asked::default(),
        up: Some(sites_up(rng, pochven, 42)),
        older: changes
            .last()
            .map(|last| cursor(last.at, rng.range(1, 400_000))),
        changes,
        heard: Some(NOW - 140),
        is_watched: true,
        ours: ours(universe, rng, pochven, 14),
    };
    pages.push(Page::new(
        "wabbit_sites",
        route,
        Who::User,
        Sites {
            frame: frame(),
            shown: first,
        },
        sites_page,
    ));

    let mut asked = Asked {
        typed: Typed {
            kinds: vec![Kind::SiteAppeared],
            sites: "World Ark Assault Flashpoint, Stellar Observation Post".to_owned(),
            ..Typed::default()
        },
        ..Asked::default()
    };
    asked.scrolled.period.since = fmt::local_input(NOW - 14 * 86_400);
    asked.scrolled.before = cursor(NOW - 200_000, rng.range(1, 400_000));
    let later = Shown {
        asked,
        up: None,
        changes: site_changes(rng, pochven, NOW - 200_000, 58),
        older: None,
        heard: Some(NOW - 95),
        is_watched: true,
        ours: ours(universe, rng, pochven, 0),
    };
    let later = Sites {
        frame: frame(),
        shown: later,
    };
    pages.push(Page::new(
        "wabbit_sites_filtered_page_2",
        route,
        Who::User,
        later,
        sites_page,
    ));

    let mut asked = Asked {
        mistakes: Mistakes(vec![(
            "places",
            "No system or region is named \"Kino <3\".".to_owned(),
        )]),
        ..Asked::default()
    };
    asked.typed.places = "Kino <3".to_owned();
    let mistaken = Shown {
        asked,
        up: None,
        changes: Vec::new(),
        older: None,
        heard: Some(NOW - 310),
        is_watched: true,
        ours: ours(universe, rng, pochven, 3),
    };
    let mistaken = Sites {
        frame: frame(),
        shown: mistaken,
    };
    pages.push(Page::new(
        "wabbit_sites_with_mistakes",
        route,
        Who::User,
        mistaken,
        sites_page,
    ));

    // Nobody is watching here, which is said above the sites that are up.
    let changes = site_changes(rng, pochven, NOW - 5400, LIMIT);
    let unwatched = Shown {
        asked: Asked::default(),
        up: Some(sites_up(rng, pochven, 37)),
        older: changes
            .last()
            .map(|last| cursor(last.at, rng.range(1, 400_000))),
        changes,
        heard: Some(NOW - 5400),
        is_watched: false,
        ours: ours(universe, rng, pochven, 9),
    };
    let unwatched = Sites {
        frame: frame(),
        shown: unwatched,
    };
    pages.push(Page::new(
        "wabbit_sites_live",
        "/_/wabbit/sites/live",
        Who::User,
        unwatched,
        sites_live,
    ));

    let refused = Refused {
        ours: ours(universe, rng, pochven, 11),
        problem: "Orla D'Amari isn't online anymore.".to_owned(),
    };
    pages.push(Page::new(
        "wabbit_sites_travel_refused",
        "POST /wabbit/sites/travel",
        Who::User,
        refused,
        travel,
    ));
}
