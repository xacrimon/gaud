//! The history of visits, which is shared by the pages of grids (`grid_view`) and systems
//! (`local_view`). It has the filter, the paging, the table and the partials that keep the
//! first page up to date.

use super::filter_fields::{self, Asked};
use super::filters::Source;
use super::{frame, listing, paging, reports};
use crate::components::{self, LABEL};
use crate::data::{NOW, Named, Rng, Universe};
use crate::{App, fmt};
use gaud::{Html, component, html};
use std::cmp::Reverse;

/// Visits per page.
pub const LIMIT: usize = 50;

// The ids of the elements that are kept up to date. The filter form isn't one of them, since
// that could interrupt someone typing in it.
const THERE: &str = "there";
const HEAD: &str = "visits-head";
const VISITS: &str = "visits";
const HEADINGS: [&str; 5] = ["time", "pilot", "came", "stayed", "went"];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Came {
    Undocked,
    Warped,
    Jumped,
    JumpedCovertly,
    /// A pilot got into a ship that was already there.
    Boarded,
    Decloaked,
    Appeared,
    /// Entered a system.
    Entered,
    /// Already there when watching started.
    WasThere,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Went {
    Docked,
    Warped,
    Jumped,
    JumpedCovertly,
    TookGate,
    Cloaked,
    Destroyed,
    /// The pilot got out and left the ship behind.
    LeftShip,
    Disappeared,
    /// Left a system.
    Left,
    /// Gone when watching resumed.
    WasGone,
    /// Still there when watching stopped.
    Unwatched,
}

/// How a pilot came or went.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum How {
    Came(Came),
    Went(Went),
}

impl How {
    /// Describes it, such as `warped in`.
    fn words(self) -> &'static str {
        match self {
            How::Came(Came::Undocked) => "undocked",
            How::Came(Came::Warped) => "warped in",
            How::Came(Came::Jumped) => "jumped in",
            How::Came(Came::JumpedCovertly) => "jumped in covertly",
            How::Came(Came::Boarded) => "boarded",
            How::Came(Came::Decloaked) => "decloaked",
            How::Came(Came::Appeared) => "appeared",
            How::Came(Came::Entered) => "entered",
            How::Came(Came::WasThere) => "was there",
            How::Went(Went::Docked) => "docked",
            How::Went(Went::Warped) => "warped off",
            How::Went(Went::Jumped) => "jumped out",
            How::Went(Went::JumpedCovertly) => "jumped out covertly",
            How::Went(Went::TookGate) => "took a gate",
            How::Went(Went::Cloaked) => "cloaked",
            How::Went(Went::Destroyed) => "was destroyed",
            How::Went(Went::LeftShip) => "got out of",
            How::Went(Went::Disappeared) => "disappeared",
            How::Went(Went::Left) => "left",
            How::Went(Went::WasGone) => "was gone",
            How::Went(Went::Unwatched) => "was no longer watched",
        }
    }

    /// Returns the words that are followed by the system a ship jumped to.
    fn jumped_to(self) -> Option<&'static str> {
        match self {
            How::Went(Went::Jumped) => Some("jumped to"),
            How::Went(Went::JumpedCovertly) => Some("jumped covertly to"),
            _ => None,
        }
    }

    /// Checks whether the ship is the object of the verb, as in `boarded the ship`.
    fn is_to_ship(self) -> bool {
        matches!(self, How::Came(Came::Boarded) | How::Went(Went::LeftShip))
    }

    /// Checks whether nobody saw it happen.
    fn is_unseen(self) -> bool {
        matches!(
            self,
            How::Came(Came::WasThere) | How::Went(Went::WasGone | Went::Unwatched)
        )
    }

    /// Checks whether it's shown in the accent colour.
    fn is_jump(self) -> bool {
        matches!(
            self,
            How::Came(Came::Jumped | Came::JumpedCovertly)
                | How::Went(Went::Jumped | Went::JumpedCovertly)
        )
    }
}

pub struct Pilot {
    /// The name is `#id` until it has been fetched.
    pub character: Named,
    /// `None` if EVE didn't say.
    pub corporation: Option<Named>,
    pub corporation_ticker: Option<String>,
    pub alliance: Option<Named>,
}

pub struct Visit {
    pub id: u64,
    pub pilot: Pilot,
    /// The name of the faction the pilot fights for. Only known from local chat.
    pub militia: Option<String>,
    /// `None` if the place is a system.
    pub ship: Option<Named>,
    pub arrived_at: i64,
    pub came: Came,
    /// The name of where they came from.
    pub came_from: Option<String>,
    // These are `None` while the visit is open.
    pub left_at: Option<i64>,
    pub went: Option<Went>,
    /// The name of where they went to.
    pub went_to: Option<String>,
    /// The celestial nearest to where the ship was last seen, and the distance to it in metres.
    pub last_near: Option<(f64, String)>,
}

/// A time when nobody was watching a place.
pub struct Break {
    pub started_at: i64,
    pub ended_at: i64,
}

/// When a place was last watched, which tells us how long open visits have lasted.
pub struct Watched {
    /// The current time if it is being watched now.
    pub until: i64,
    /// Whether it is being watched now.
    pub now: bool,
}

impl Watched {
    /// Describes how long a visit lasted, as a lower bound if we didn't see it start or end.
    pub fn stay(&self, visit: &Visit) -> String {
        let length = visit.left_at.unwrap_or(self.until) - visit.arrived_at;
        // We must have seen the arrival, and either the departure or that they are still there.
        let known = visit.came != Came::WasThere
            && match visit.went {
                None => self.now,
                Some(went) => !How::Went(went).is_unseen(),
            };
        stay(length, known)
    }
}

/// Formats a duration in whole minutes with at most two units: `5m`, `2h 5m`, `3d 4h`.
fn duration(seconds: i64) -> String {
    let (days, hours, minutes) = (seconds / 86_400, seconds / 3600 % 24, seconds / 60 % 60);
    match (days, hours, minutes) {
        (0, 0, _) => format!("{minutes}m"),
        (0, _, 0) => format!("{hours}h"),
        (0, _, _) => format!("{hours}h {minutes}m"),
        (_, 0, _) => format!("{days}d"),
        _ => format!("{days}d {hours}h"),
    }
}

/// Describes how long someone was there, such as `3m` or `within a minute`.
///
/// If the time isn't `known`, they were there for at least that long.
fn stay(seconds: i64, known: bool) -> String {
    match (seconds < 60, known) {
        (true, true) => "within a minute".to_owned(),
        (true, false) => "at least a moment".to_owned(),
        (false, true) => duration(seconds),
        (false, false) => format!("at least {}", duration(seconds)),
    }
}

/// Returns `pilot` for 1 and `pilots` for any other number.
fn plural(number: u64, what: &str) -> String {
    if number == 1 {
        what.to_owned()
    } else {
        format!("{what}s")
    }
}

/// A page of past visits to a place, and who is there now.
pub struct History {
    /// The path of the page.
    pub path: String,
    pub asked: Asked,
    /// The open visits that match the filter. Only set on the first page.
    pub there: Vec<Visit>,
    pub visits: Vec<Visit>,
    /// The value of `before` for the next page, or `None` if this is the last one.
    pub older: Option<String>,
    /// The times when nobody was watching. Empty if there is a filter.
    pub breaks: Vec<Break>,
    pub watched: Watched,
    pub at: i64,
}

impl History {
    pub fn is_first(&self) -> bool {
        self.asked.scrolled.before.is_empty()
    }

    /// Returns the URL of the stream that keeps the first page up to date.
    pub fn live_link(&self) -> String {
        self.asked.link(&format!("/_{}/live", self.path), &[])
    }

    /// Returns the URL of the first page, with the fields in `other` replaced.
    pub fn link(&self, other: &[(&str, &str)]) -> String {
        self.asked.link(&self.path, other)
    }
}

/// A visit with the text to show for it.
pub struct Row<'a> {
    pub visit: &'a Visit,
    /// Shown below the pilot.
    pub about: Html<'a>,
    // Where they came from and went to, like `from Keepstar`, or when they came. For a jump
    // out it is just the name of the system. `None` if unknown.
    pub came: Option<String>,
    pub went: Option<String>,
}

/// Renders how someone came or went, and where from or to.
#[component]
fn moved(cx: &App, how: How, place: Option<&str>) -> Html {
    let (words, place) = match (how.jumped_to(), place) {
        (Some(jumped_to), Some(to)) => (format!("{jumped_to} {to}"), None),
        _ => (how.words().to_owned(), place),
    };
    let words = if how.is_to_ship() {
        format!("{words} the ship")
    } else {
        words
    };

    if how.is_unseen() {
        return html!(cx, span class="text-ink-muted" { (words) });
    }

    if how == How::Went(Went::Destroyed) {
        return html!(cx, span class="text-loss" { (words) });
    }

    let strong = if how.is_jump() {
        "font-semibold text-accent-strong"
    } else {
        "text-ink-strong"
    };
    html!(cx,
        span class=(strong) { (words) }
        @if let Some(place) = place {
            span class="text-ink-muted" { " " (place) }
        }
    )
}

/// Renders the page below its heading: `there`, the filter form for `source` and the visits.
///
/// `there` is only included on the first page. That page is also kept up to date if `changes`
/// is set.
#[component]
pub fn render(
    cx: &App,
    history: &History,
    there: Html,
    rows: Vec<Row<'_>>,
    source: Source,
    changes: bool,
) -> Html {
    let content = html!(cx,
        @if history.is_first() { (there) }
        @head(history)
        @filter_form(history, source)
        @listed(history, &rows)
    );

    if history.is_first() && changes {
        return html!(cx, @frame::live(&history.live_link()) { (content) });
    }

    content
}

/// Renders the part that shows who is there.
#[component]
pub fn panel(cx: &App, heading: &str, note: Html, actions: Option<Html>, content: Html) -> Html {
    html!(cx,
        div id=<THERE> {
            @components::section_head_with(heading, Some(note.by_ref()), actions.as_ref().map(Html::by_ref))
            (content)
        }
    )
}

/// Returns a text like `3 pilots`, or `3 of 12 pilots` if there is a filter.
///
/// `count` is how many pilots are there in total, or `None` if unknown.
pub fn pilots(history: &History, count: Option<u64>) -> String {
    let shown = history.there.len() as u64;

    match count {
        Some(count) if !history.asked.is_everything() => {
            format!(
                "{} of {} {}",
                fmt::number(shown),
                fmt::number(count),
                plural(count, "pilot")
            )
        }
        _ => format!("{} {}", fmt::number(shown), plural(shown, "pilot")),
    }
}

/// Renders the buttons that report who is there, or `None` if there is nobody to report.
pub fn report_buttons<'a>(cx: &'a App, history: &'a History) -> Option<Html<'a>> {
    if history.there.is_empty() {
        return None;
    }

    Some(html!(cx,
        @reports::buttons(&history.asked.link(&format!("{}/report", history.path), &[]))
    ))
}

/// Renders the partials that keep the first page up to date.
#[component]
pub fn news(cx: &App, history: &History, there: Html, rows: Vec<Row<'_>>) -> Html {
    html!(cx,
        @frame::piece(THERE) { (there) }
        @frame::piece(HEAD) { @head(history) }
        @frame::piece(VISITS) { @listed(history, &rows) }
    )
}

#[component]
fn head(cx: &App, history: &History) -> Html {
    let pager = pager(cx, history);

    html!(cx,
        div id=<HEAD> {
            @components::section_head(
                "visits",
                Some("most recent departure first"),
                pager.as_ref().map(Html::by_ref),
            )
        }
    )
}

/// Renders links to the next page and back to the first.
fn pager<'a>(cx: &'a App, history: &History) -> Option<Html<'a>> {
    paging::scroller(
        cx,
        (!history.is_first()).then(|| history.link(&[])),
        history
            .older
            .as_ref()
            .map(|older| history.link(&[("before", older)])),
    )
}

#[component]
fn filter_form(cx: &App, history: &History, source: Source) -> Html {
    let asked = &history.asked;
    let to = move |since: &str, until: &str| history.link(&[("from", since), ("until", until)]);

    html!(cx,
        form class="flex flex-col gap-2.5 border-b border-line px-4 py-3" action=(history.path) {
            @filter_fields::render(&asked.typed, &asked.mistakes, &[source], false, "visits")
            @paging::period_row(&asked.scrolled.period, &to)
        }
    )
}

#[component]
fn listed(cx: &App, history: &History, rows: &[Row<'_>]) -> Html {
    let nobody = if !history.asked.mistakes.0.is_empty() {
        "The filter has errors, see above."
    } else if history.asked.is_everything() {
        "No visits yet."
    } else {
        "No visits match the filter."
    };
    let pager = pager(cx, history);

    html!(cx,
        div id=<VISITS> {
            @if rows.is_empty() && history.breaks.is_empty() {
                @components::empty(nobody)
            } @else {
                @visit_table(rows, &history.breaks, &history.watched, history.at)
            }
            @paging::foot(pager.as_ref().map(Html::by_ref))
        }
    )
}

/// Renders a table of visits and breaks. On narrow screens each visit is a block instead.
#[component]
pub fn visit_table(
    cx: &App,
    rows: &[Row<'_>],
    breaks: &[Break],
    watched: &Watched,
    now: i64,
) -> Html {
    html!(cx,
        table class="w-full" {
            thead class="max-md:hidden" {
                tr class="border-b border-line" {
                    @for one in HEADINGS {
                        th class={ "px-4 py-1.5 text-left " <LABEL> } { (one) }
                    }
                }
            }
            tbody { @by_day(rows, breaks, watched, now) }
        }
    )
}

enum Timed<'a> {
    Visit(&'a Row<'a>),
    Break(&'a Break),
}

fn day(at: i64) -> i64 {
    at.div_euclid(86_400)
}

/// Renders the visits and breaks by day, newest first.
///
/// Open visits are listed under the day they began.
#[component]
fn by_day(cx: &App, rows: &[Row<'_>], breaks: &[Break], watched: &Watched, now: i64) -> Html {
    let visits = rows.iter().map(|row| {
        let at = row.visit.left_at.unwrap_or(row.visit.arrived_at);
        (at, Timed::Visit(row))
    });
    let breaks = breaks.iter().map(|one| (one.ended_at, Timed::Break(one)));
    let mut timed: Vec<(i64, Timed<'_>)> = visits.chain(breaks).collect();
    timed.sort_by_key(|(at, _)| Reverse(*at));

    html!(cx,
        @for (index, (at, one)) in timed.iter().enumerate() {
            // The day is a heading above its first entry, except for today.
            @if day(*at) != day(now) && (index == 0 || day(timed[index - 1].0) != day(*at)) {
                tr class="border-b border-line-soft bg-surface" {
                    td class={ <listing::CELL> " text-ink-muted max-md:block" } colspan=(HEADINGS.len()) {
                        (fmt::date(*at))
                    }
                }
            }
            @match one {
                Timed::Break(one) => { @pause(one) }
                Timed::Visit(row) => { @visit(row, watched) }
            }
        }
    )
}

const ROW: &str =
    "border-b border-line-soft max-md:grid max-md:grid-cols-[5.5rem_1fr] max-md:py-1.5";
const CELL: &str = "px-4 py-1.5 text-left align-top font-mono text-xs max-md:py-0.5 max-md:pl-0";
const TIME: &str = "whitespace-nowrap text-ink-muted max-md:pl-4";

#[component]
fn pause(cx: &App, one: &Break) -> Html {
    let lasted = one.ended_at - one.started_at;
    let after = if lasted < 60 { "" } else { "after " };

    html!(cx,
        tr class={ <ROW> " bg-surface" } {
            td.<CELL>.<TIME> { (fmt::time_of_day(one.ended_at)) }
            td class={ <CELL> " text-ink-muted" } colspan=(HEADINGS.len() - 1) {
                "watched again " (after) (stay(lasted, true))
            }
        }
    )
}

#[component]
fn visit(cx: &App, row: &Row<'_>, watched: &Watched) -> Html {
    let visit = row.visit;

    html!(cx,
        tr class=<ROW> {
            td.<CELL>.<TIME> { (fmt::time_of_day(visit.left_at.unwrap_or(visit.arrived_at))) }
            td class={ <CELL> " md:w-3/10" } {
                @pilot(&visit.pilot)
                div class="text-ink-muted" { (row.about) }
            }
            td class={ <CELL> " md:w-3/10 max-md:col-start-2" } {
                @moved(How::Came(visit.came), row.came.as_deref())
            }
            td class={ <CELL> " whitespace-nowrap text-ink-muted max-md:hidden" } {
                (watched.stay(visit))
            }
            td class={ <CELL> " md:w-3/10 max-md:col-start-2" } {
                @match visit.went {
                    None => span class="text-kill" { "still there" }
                    Some(went) => { @moved(How::Went(went), row.went.as_deref()) }
                }
            }
        }
    )
}

/// Returns the alliance of a pilot, or their corporation if they aren't in one.
///
/// Returns `None` if neither is known.
pub fn group(who: &Pilot) -> Option<&Named> {
    who.alliance.as_ref().or(who.corporation.as_ref())
}

#[component]
pub fn pilot(cx: &App, who: &Pilot) -> Html {
    html!(cx,
        @components::entity_link(components::Link::to("/character/", who.character.id), &who.character.name)
        @if let Some(ticker) = &who.corporation_ticker {
            span class="text-ink-muted" { " [" (ticker) "]" }
        }
    )
}

/// Formats a key for use as `before` in the link to the next page.
pub fn cursor(at: i64, id: u64) -> String {
    format!("{}T{}+00:00~{id}", fmt::date(at), fmt::time_of_day(at))
}

const STRUCTURES: &[&str] = &[
    "Fort Knocks",
    "The Quiet <Harbor>",
    "Mothership Bellicose",
    "Trade & Tether",
    "Ashgrove \"Home\" Citadel",
    "Dunmere Refinery",
    "Gate Watch 7",
];

const CELESTIALS: &[&str] = &[
    "VII - Moon 3",
    "IV",
    "II - Asteroid Belt 1",
    "IX - Moon 12 - Kindred Foundry Assembly Plant",
    "V - Moon 1",
    "Sun",
];

/// What the generator puts on a page of visits.
pub struct Make {
    /// Whether the place is a grid, where pilots are in ships. Otherwise it's a system.
    pub grid: bool,
    /// How many pilots are there now.
    pub there: usize,
    pub visits: usize,
    /// Whether there is a next page.
    pub more: bool,
    pub breaks: usize,
    /// Whether the place is being watched now.
    pub watched: bool,
}

impl History {
    /// Makes up a page of visits at `path` for the query `asked`.
    pub fn generate(
        universe: &Universe,
        rng: &mut Rng,
        path: String,
        asked: Asked,
        make: Make,
    ) -> Self {
        // A later page starts where the one before it ended.
        let first = asked.scrolled.before.is_empty();
        let until = if make.watched {
            NOW
        } else {
            NOW - rng.range(200, 4000) as i64
        };
        let mut at = if first { until } else { NOW - 93_000 };
        let mut id = rng.range(400_000, 900_000);

        let there = (0..make.there)
            .map(|_| {
                at -= rng.range(1, 900) as i64;
                id -= 1;
                made(universe, rng, make.grid, id, at, None)
            })
            .collect();

        let mut at = if first { until } else { NOW - 93_000 };
        let visits: Vec<Visit> = (0..make.visits)
            .map(|_| {
                // Most pilots leave soon after each other, with a quiet hour now and then.
                at -= if rng.chance(8) {
                    rng.range(3000, 20_000)
                } else {
                    rng.range(1, 700)
                } as i64;
                id -= rng.range(1, 4);
                let stayed = (rng.unit() * rng.unit() * 9000.0) as i64 + rng.range(3, 90) as i64;
                made(universe, rng, make.grid, id, at - stayed, Some(at))
            })
            .collect();

        let oldest = visits.last().and_then(|visit| visit.left_at).unwrap_or(at);
        let breaks = (0..make.breaks)
            .map(|_| {
                let ended_at = rng.range(oldest as u64, until as u64) as i64;
                Break {
                    started_at: ended_at - rng.range(20, 7200) as i64,
                    ended_at,
                }
            })
            .collect();

        History {
            path,
            asked,
            there,
            older: visits
                .last()
                .filter(|_| make.more)
                .map(|last| cursor(oldest, last.id)),
            visits,
            breaks,
            watched: Watched {
                until,
                now: make.watched,
            },
            at: NOW,
        }
    }
}

fn gate(universe: &Universe, rng: &mut Rng) -> String {
    format!("Stargate ({})", universe.system(rng).name)
}

/// Makes up the name of something a ship can warp from or to.
fn place(universe: &Universe, rng: &mut Rng) -> String {
    match rng.range(0, 10) {
        0..5 => gate(universe, rng),
        5..8 => (*rng.pick(STRUCTURES)).to_owned(),
        _ => (*rng.pick(CELESTIALS)).to_owned(),
    }
}

/// Makes up a visit. It is still open if `left_at` is `None`.
fn made(
    universe: &Universe,
    rng: &mut Rng,
    grid: bool,
    id: u64,
    arrived_at: i64,
    left_at: Option<i64>,
) -> Visit {
    let flown = universe.pilot(rng);
    let corporation = &universe.corporations[flown.corporation];
    let mut character = flown.character.clone();
    if rng.chance(4) {
        character.name = format!("#{}", character.id);
    }
    let known = !rng.chance(5);
    let pilot = Pilot {
        character,
        corporation: known.then(|| corporation.named.clone()),
        corporation_ticker: (known && !rng.chance(5)).then(|| corporation.ticker.clone()),
        alliance: universe.alliance_of(corporation).filter(|_| known),
    };

    let came = match grid {
        true => *rng.pick(&[
            Came::Undocked,
            Came::Undocked,
            Came::Warped,
            Came::Warped,
            Came::Warped,
            Came::Jumped,
            Came::JumpedCovertly,
            Came::Boarded,
            Came::Decloaked,
            Came::Appeared,
            Came::WasThere,
        ]),
        false if rng.chance(12) => Came::WasThere,
        false => Came::Entered,
    };
    let came_from = match came {
        Came::Undocked => Some((*rng.pick(STRUCTURES)).to_owned()),
        Came::Warped if rng.chance(70) => Some(place(universe, rng)),
        _ => None,
    };

    let went = left_at.map(|_| match grid {
        true => *rng.pick(&[
            Went::Docked,
            Went::Docked,
            Went::Warped,
            Went::Warped,
            Went::Warped,
            Went::Jumped,
            Went::JumpedCovertly,
            Went::TookGate,
            Went::Cloaked,
            Went::Destroyed,
            Went::LeftShip,
            Went::Disappeared,
            Went::WasGone,
            Went::Unwatched,
        ]),
        false if rng.chance(8) => Went::WasGone,
        false if rng.chance(8) => Went::Unwatched,
        false => Went::Left,
    });
    let went_to = match went {
        Some(Went::Docked) if rng.chance(85) => Some((*rng.pick(STRUCTURES)).to_owned()),
        Some(Went::TookGate) => Some(gate(universe, rng)),
        Some(Went::Warped) if rng.chance(50) => Some(place(universe, rng)),
        Some(Went::Jumped | Went::JumpedCovertly) if rng.chance(70) => {
            Some(universe.system(rng).name)
        }
        _ => None,
    };
    let last_near = (went == Some(Went::Warped) && rng.chance(80))
        .then(|| (rng.unit() * 8e8, (*rng.pick(CELESTIALS)).to_owned()));

    Visit {
        id,
        pilot,
        militia: (!grid && rng.chance(15)).then(|| rng.pick(&universe.factions).name.clone()),
        ship: grid.then(|| universe.ship(rng).named.clone()),
        arrived_at,
        came,
        came_from,
        left_at,
        went,
        went_to,
        last_near,
    }
}
