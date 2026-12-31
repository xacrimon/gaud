//! The history page of the map, which lists the changes that match a filter, newest first.
//!
//! The filter comes from the form above the list and is stored in the query string, so the
//! history of a place can be linked to by putting that place in the URL.

use super::filter_fields::{self, Asked};
use super::filters::{self, Mistakes, Source};
use super::frame::{self, Frame};
use super::listing::{self, CELL};
use super::marks::{self, Band};
use super::{addresses, paging};
use crate::data::{NOW, Rng, System, Universe};
use crate::{App, Page, Who, components, fmt};
use gaud::{Html, component, html};

/// Changes per page.
const LIMIT: usize = 100;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    CynoField,
    CynoGenerator,
    Interference,
}

struct Change {
    kind: Kind,
    system: System,
    // The levels before and after the change.
    was: u32,
    now: u32,
    /// The highest level it has had.
    most: u32,
    since: i64,
    since_known: bool,
    /// When we noticed the change.
    at: i64,
    /// False if it happened while nobody was watching.
    seen: bool,
}

struct History {
    frame: Frame,
    asked: Asked,
    changes: Vec<Change>,
    /// The key of the last change, if there are more pages.
    older: Option<String>,
}

fn history_page<'a>(cx: &'a App, found: &'a History) -> Html<'a> {
    html!(cx,
        @frame::page(&found.frame) {
            @render(&found.asked, &found.changes, found.older.as_deref())
        }
    )
}

/// Renders a page of changes. `older` is the key of the last one, if there are more pages.
#[component]
fn render(cx: &App, asked: &Asked, changes: &[Change], older: Option<&str>) -> Html {
    let scroller = paging::scroller(
        cx,
        (!asked.scrolled.before.is_empty()).then(|| asked.link(addresses::HISTORY, &[])),
        older.map(|older| asked.link(addresses::HISTORY, &[("before", older)])),
    );
    let nothing = if !asked.mistakes.0.is_empty() {
        "The filter has errors, see above."
    } else if asked.is_everything() {
        "Nothing has changed since skynet started watching."
    } else {
        "No changes match the filter."
    };

    html!(cx,
        @components::section_head("history", Some("newest first"), scroller.as_ref().map(Html::by_ref))
        form class="flex flex-col gap-3 border-b border-line px-4 py-3" action=<addresses::HISTORY> {
            @filter_fields::render(&asked.typed, &asked.mistakes, &[Source::Map], true, "history")
            @paging::period_row(&asked.scrolled.period, &|since, until| {
                asked.link(addresses::HISTORY, &[("from", since), ("until", until)])
            })
        }
        @if changes.is_empty() {
            @components::empty(nothing)
        } @else {
            @listing::table_of(&["time", "system", "change"]) {
                @for change in changes {
                    @row(change, asked)
                }
            }
        }
        @paging::foot(scroller.as_ref().map(Html::by_ref))
    )
}

#[component]
fn row(cx: &App, change: &Change, asked: &Asked) -> Html {
    let aside = aside(
        change.seen,
        change.now,
        change.at - change.since,
        change.since_known,
    );

    html!(cx,
        tr class="border-b border-line-soft" {
            td class={ <CELL> " text-ink-muted md:whitespace-nowrap" } { (fmt::timestamp(change.at)) }
            td class={ <CELL> " md:whitespace-nowrap" } { @system(&change.system, asked) }
            // `w-full` makes this cell take the remaining width.
            td class={ <CELL> " w-full" } {
                div class="flex items-center gap-2.5" {
                    // If the level dropped to 0, we show a faded mark of the previous level.
                    span."flex size-4 shrink-0 items-center justify-center".opacity-35[change.now == 0] {
                        @mark(change.kind, if change.now > 0 { change.now } else { change.was })
                    }
                    span class="text-ink-muted" {
                        span class="text-ink-strong" {
                            (changed(change.kind, change.was, change.now, change.most))
                        }
                        @if let Some(aside) = &aside {
                            " " (aside)
                        }
                    }
                }
            }
        }
    )
}

/// Renders a system and its region, which both link to the same history for that place.
#[component]
fn system(cx: &App, system: &System, asked: &Asked) -> Html {
    let there = |place: &str| asked.link(addresses::HISTORY, &[("places", place), ("exclude", "")]);
    let here = there(&format!("#{}", system.id));
    let region = system
        .region
        .as_ref()
        .map(|region| there(&format!("region #{}", region.id)));

    html!(cx, @frame::system(system, Some(&here), region.as_deref()))
}

#[component]
fn mark(cx: &App, kind: Kind, level: u32) -> Html {
    html!(cx,
        @match kind {
            Kind::CynoField => @marks::cyno_field(),
            Kind::CynoGenerator => @marks::cyno_generator(),
            Kind::Interference => @marks::interference(band(level)),
        }
    )
}

fn band(level: u32) -> Band {
    match level {
        1 => Band::Low,
        2 => Band::Medium,
        _ => Band::High,
    }
}

/// Describes a change of level on the map, such as `2 cynos lit`.
///
/// `most` is the highest level it has had.
fn changed(kind: Kind, was: u32, now: u32, most: u32) -> String {
    match kind {
        Kind::CynoField if now > was && now == 1 => "cyno lit".to_owned(),
        Kind::CynoField if now > was => format!("{now} cynos lit"),
        Kind::CynoField if now > 0 => format!("cyno gone, {now} still lit"),
        Kind::CynoField if most == 1 => "cyno gone".to_owned(),
        Kind::CynoField => format!("{most} cynos gone"),
        Kind::CynoGenerator if now > 0 => "new cyno generator".to_owned(),
        Kind::CynoGenerator => "cyno generator gone".to_owned(),
        Kind::Interference if now > was => format!("{} interference", band(now).text()),
        Kind::Interference if now > 0 => format!("interference down to {}", band(now).text()),
        Kind::Interference => "interference gone".to_owned(),
    }
}

/// Formats a duration in whole minutes with at most two units: `5m`, `2h 5m`, `3d 4h`.
pub(super) fn duration(seconds: i64) -> String {
    let (days, hours, minutes) = (seconds / 86_400, seconds / 3600 % 24, seconds / 60 % 60);
    match (days, hours, minutes) {
        (0, 0, _) => format!("{minutes}m"),
        (0, _, 0) => format!("{hours}h"),
        (0, _, _) => format!("{hours}h {minutes}m"),
        (_, 0, _) => format!("{days}d"),
        _ => format!("{days}d {hours}h"),
    }
}

/// Describes how long someone or something was there, such as `3m` or `within a minute`.
///
/// If the time isn't `known`, it was there for at least that long.
pub(super) fn stay(lasted: i64, known: bool) -> String {
    match (lasted < 60, known) {
        (true, true) => "within a minute".to_owned(),
        (true, false) => "at least a moment".to_owned(),
        (false, true) => duration(lasted),
        (false, false) => format!("at least {}", duration(lasted)),
    }
}

/// For changes that happened while nobody was watching, where we don't know the exact time.
pub(super) const UNSEEN: &str = "while nobody was watching";

/// Returns what to add after a change, if anything.
///
/// This is either that nobody saw it, or how long it `lasted` if it's now gone.
fn aside(seen: bool, now: u32, lasted: i64, known: bool) -> Option<String> {
    if !seen {
        return Some(UNSEEN.to_owned());
    }
    if now > 0 {
        return None;
    }
    if lasted < 60 {
        return known.then(|| stay(lasted, true));
    }
    Some(format!("after {}", stay(lasted, known)))
}

/// Formats the key of an entry for use as `before` in the link to the next page.
pub(super) fn cursor(at: i64, id: u64) -> String {
    format!("{}T{}+00:00~{id}", fmt::date(at), fmt::time_of_day(at))
}

/// Makes up the changes of a page whose newest one happened at `newest`.
fn changes(universe: &Universe, rng: &mut Rng, newest: i64, limit: usize) -> Vec<Change> {
    let mut at = newest;
    let mut found = Vec::with_capacity(limit);

    for _ in 0..limit {
        at -= rng.range(1, 1500) as i64;
        let kind = match rng.range(0, 100) {
            ..70 => Kind::CynoField,
            70..76 => Kind::CynoGenerator,
            _ => Kind::Interference,
        };
        let (was, now, most) = match kind {
            Kind::CynoField => {
                let most = if rng.chance(75) {
                    1
                } else {
                    rng.range(2, 6) as u32
                };
                match rng.range(0, 10) {
                    ..5 => (most - 1, most, most),
                    5..9 => (most, 0, most),
                    _ => (most + 1, most, most + 1),
                }
            }
            Kind::CynoGenerator => {
                let now = u32::from(rng.chance(60));
                (1 - now, now, 1)
            }
            Kind::Interference => {
                let was = rng.range(0, 4) as u32;
                let now = if was == 0 || was < 3 && rng.chance(50) {
                    was + 1
                } else {
                    was - 1
                };
                (was, now, was.max(now))
            }
        };
        found.push(Change {
            kind,
            system: universe.system(rng),
            was,
            now,
            most,
            since: at - (rng.unit() * rng.unit() * 40_000.0) as i64,
            since_known: !rng.chance(15),
            at,
            seen: !rng.chance(6),
        });
    }

    found
}

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let rng = &mut Rng::new(201);
    let route = "/wabbit/history";

    let found = changes(universe, rng, NOW - 40, LIMIT);
    let everything = History {
        frame: Frame::new("History", addresses::HISTORY),
        asked: Asked::default(),
        older: found
            .last()
            .map(|last| cursor(last.at, rng.range(1, 900_000))),
        changes: found,
    };
    pages.push(Page::new(
        "wabbit_history",
        route,
        Who::User,
        everything,
        history_page,
    ));

    let mut asked = Asked {
        typed: filter_fields::example(&[filters::Kind::CynoLit, filters::Kind::CynoGone]),
        ..Asked::default()
    };
    asked.typed.at_least = "2".to_owned();
    asked.scrolled.period.since = fmt::local_input(NOW - 30 * 86_400);
    asked.scrolled.before = cursor(NOW - 90_000, rng.range(1, 900_000));
    let filtered = History {
        frame: Frame::new("History", addresses::HISTORY),
        asked,
        changes: changes(universe, rng, NOW - 90_000, 63),
        older: None,
    };
    pages.push(Page::new(
        "wabbit_history_filtered_page_2",
        route,
        Who::User,
        filtered,
        history_page,
    ));

    let mut asked = Asked {
        typed: filter_fields::example(&[filters::Kind::InterferenceRose]),
        mistakes: Mistakes(vec![
            (
                "at_least",
                "Not a number of cynos or an interference band.".to_owned(),
            ),
            (
                "places",
                "No system or region is named \"Belcro\".".to_owned(),
            ),
        ]),
        ..Asked::default()
    };
    asked.typed.at_least = "sevn".to_owned();
    asked.typed.places = "Ashen Reach, Belcro 5 jumps".to_owned();
    let mistaken = History {
        frame: Frame::new("History", addresses::HISTORY),
        asked,
        changes: Vec::new(),
        older: None,
    };
    pages.push(Page::new(
        "wabbit_history_with_mistakes",
        route,
        Who::User,
        mistaken,
        history_page,
    ));
}
