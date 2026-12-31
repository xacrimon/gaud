//! The history of visits, which is shared by the pages of grids (`grid_view`) and systems
//! (`local_view`). It has the filter, the paging, the table and the partials that keep the
//! first page up to date.

use super::filter_fields::FilterFields;
use super::filters::Source;
use super::frame::{Live, Piece};
use super::listing;
use super::paging::{Foot, PeriodRow, Scroller};
use super::reports::ReportButtons;
use crate::components::{Actions, Empty, EntityLink, LABEL, Note, SectionHead};
use crate::fmt;
use crate::prelude::*;
pub use shared::routes::wabbit::visit_view::*;
use std::cmp::Reverse;

/// Writes how long a visit lasted.
pub fn stay(watched: &Watched, visit: &Visit) -> impl Renderable {
    let (length, known) = watched.stay(visit);
    fmt::stay(length, known)
}

/// A visit with the text to show for it.
pub struct Row<'a, A> {
    pub visit: &'a Visit,
    /// Shown below the pilot.
    pub about: A,
    // Where they came from and went to, like `from Keepstar`, or when they came. For a jump
    // out it is just the name of the system. `None` if unknown.
    pub came: Option<String>,
    pub went: Option<String>,
}

/// Renders how someone came or went, and where from or to.
#[component]
fn moved<'a>(how: How, place: Option<&'a str>) -> impl Renderable {
    let destroyed = how == How::Went(Went::Destroyed);
    let jumped_to = how.jumped_to().zip(place);
    // The place is left out if it's unsure or already part of the words.
    let place = place.filter(|_| !how.is_unseen() && !destroyed && jumped_to.is_none());
    let colour = if how.is_unseen() {
        "text-ink-muted"
    } else if destroyed {
        "text-loss"
    } else if how.is_jump() {
        "font-semibold text-accent-strong"
    } else {
        "text-ink-strong"
    };

    maud! {
        span class=(colour) {
            @if let Some((words, to)) = jumped_to {
                (words) " " (to)
            } @else {
                (how.words())
            }
            @if how.is_to_ship() { " the ship" }
        }
        @if let Some(place) = place {
            span class="text-ink-muted" { " " (place) }
        }
    }
}

/// Renders the page below its heading: who is there, the filter form for `source` and the
/// visits.
///
/// The children are who is there, which is only included on the first page. That page is also
/// kept up to date if `changes` is set.
#[component]
pub fn visits_page<'a, A: Renderable, R: Renderable>(
    history: &'a History,
    rows: &'a [Row<'a, A>],
    source: Source,
    changes: bool,
    children: &R,
) -> impl Renderable {
    let content = maud! {
        @if history.is_first() { (children) }
        Head history=history;
        FilterForm history=history source=source;
        VisitList history=history rows=rows;
    };

    maud! {
        @if history.is_first() && changes {
            Live link=(history.live_link()) { (content) }
        } @else {
            (content)
        }
    }
}

/// Renders the part that shows who is there, with buttons to report everyone in `reported`.
#[component]
pub fn there_panel<'a, N: Renderable, R: Renderable>(
    heading: &'a str,
    note: &N,
    reported: Option<&'a History>,
    children: &R,
) -> impl Renderable {
    // There is nobody to report if nobody is there.
    let reported = reported.filter(|history| !history.there.is_empty());

    maud! {
        div id=(THERE) {
            SectionHead heading=heading {
                Note { (note) }
                @if let Some(history) = reported {
                    Actions {
                        ReportButtons action=(history.asked.link(&format!("{}/report", history.path), &[]));
                    }
                }
            }
            (children)
        }
    }
}

/// Renders the partials that keep the first page up to date. The children are who is there.
#[component]
pub fn news<'a, A: Renderable, R: Renderable>(
    history: &'a History,
    rows: &'a [Row<'a, A>],
    children: &R,
) -> impl Renderable {
    maud! {
        Piece id=THERE { (children) }
        Piece id=HEAD { Head history=history; }
        Piece id=VISITS { VisitList history=history rows=rows; }
    }
}

#[component]
fn head<'a>(history: &'a History) -> impl Renderable {
    let pager = pager(history);

    maud! {
        div id=(HEAD) {
            SectionHead heading="visits" {
                Note { "most recent departure first" }
                @if let Some(pager) = &pager {
                    Actions { (pager) }
                }
            }
        }
    }
}

/// Returns the links to the next page and back to the first.
fn pager(history: &History) -> Option<Scroller> {
    Scroller::new(
        (!history.is_first()).then(|| history.link(&[])),
        history
            .older
            .as_ref()
            .map(|older| history.link(&[("before", older)])),
    )
}

#[component]
fn filter_form<'a>(history: &'a History, source: Source) -> impl Renderable {
    let asked = &history.asked;

    maud! {
        form class="flex flex-col gap-2.5 border-b border-line px-4 py-3" action=(history.path) {
            FilterFields typed=(&asked.typed)
                mistakes=(&asked.mistakes)
                sources=(&[source])
                places=false
                id="visits";
            PeriodRow now=(history.at) asked=(&asked.scrolled.period) to=(|since: &str, until: &str| {
                history.link(&[("from", since), ("until", until)])
            });
        }
    }
}

#[component]
fn visit_list<'a, A: Renderable>(history: &'a History, rows: &'a [Row<'a, A>]) -> impl Renderable {
    let nobody = if !history.asked.mistakes.0.is_empty() {
        "The filter has errors, see above."
    } else if history.asked.is_everything() {
        "No visits yet."
    } else {
        "No visits match the filter."
    };
    let pager = pager(history);

    maud! {
        div id=(VISITS) {
            @if rows.is_empty() && history.breaks.is_empty() {
                Empty message=nobody;
            } @else {
                VisitTable rows=rows breaks=(&history.breaks) watched=(&history.watched) now=(history.at);
            }
            Foot scroller=(pager.as_ref());
        }
    }
}

/// Renders a table of visits and breaks. On narrow screens each visit is a block instead.
#[component]
pub fn visit_table<'a, A: Renderable>(
    rows: &'a [Row<'a, A>],
    breaks: &'a [Break],
    watched: &'a Watched,
    now: i64,
) -> impl Renderable {
    maud! {
        table class="w-full" {
            thead class="max-md:hidden" {
                tr class="border-b border-line" {
                    @for one in HEADINGS {
                        th class={ "px-4 py-1.5 text-left " (LABEL) } { (one) }
                    }
                }
            }
            tbody { ByDay rows=rows breaks=breaks watched=watched now=now; }
        }
    }
}

enum Timed<'a, A> {
    Visit(&'a Row<'a, A>),
    Break(&'a Break),
}

/// Renders the visits and breaks by day, newest first.
///
/// Open visits are listed under the day they began.
#[component]
fn by_day<'a, A: Renderable>(
    rows: &'a [Row<'a, A>],
    breaks: &'a [Break],
    watched: &'a Watched,
    now: i64,
) -> impl Renderable {
    let visits = rows.iter().map(|row| {
        let at = row.visit.left_at.unwrap_or(row.visit.arrived_at);
        (at, Timed::Visit(row))
    });
    let breaks = breaks.iter().map(|one| (one.ended_at, Timed::Break(one)));
    let mut timed: Vec<(i64, Timed<'a, A>)> = visits.chain(breaks).collect();
    timed.sort_by_key(|(at, _)| Reverse(*at));

    maud! {
        @for (index, (at, one)) in timed.iter().enumerate() {
            // The day is a heading above its first entry, except for today.
            @if day(*at) != day(now) && (index == 0 || day(timed[index - 1].0) != day(*at)) {
                tr class="border-b border-line-soft bg-surface" {
                    td class={ (listing::CELL) " text-ink-muted max-md:block" } colspan=(HEADINGS.len()) {
                        (fmt::date(*at))
                    }
                }
            }
            @match one {
                Timed::Break(one) => BreakRow one=one;
                Timed::Visit(row) => VisitRow row=row watched=watched;
            }
        }
    }
}

const ROW: &str =
    "border-b border-line-soft max-md:grid max-md:grid-cols-[5.5rem_1fr] max-md:py-1.5";
const CELL: &str = "px-4 py-1.5 text-left align-top font-mono text-xs max-md:py-0.5 max-md:pl-0";
const TIME: &str = "whitespace-nowrap text-ink-muted max-md:pl-4";

#[component]
fn break_row<'a>(one: &'a Break) -> impl Renderable {
    let lasted = one.ended_at - one.started_at;
    maud! {
        tr class={ (ROW) " bg-surface" } {
            td.(CELL).(TIME) { (fmt::time_of_day(one.ended_at)) }
            td class={ (CELL) " text-ink-muted" } colspan=(HEADINGS.len() - 1) {
                "watched again " @if lasted >= 60 { "after " } (fmt::stay(lasted, true))
            }
        }
    }
}

#[component]
fn visit_row<'a, A: Renderable>(row: &'a Row<'a, A>, watched: &'a Watched) -> impl Renderable {
    let visit = row.visit;

    maud! {
        tr class=(ROW) {
            td.(CELL).(TIME) { (fmt::time_of_day(visit.left_at.unwrap_or(visit.arrived_at))) }
            td class={ (CELL) " md:w-3/10" } {
                PilotName pilot=(&visit.pilot);
                div class="text-ink-muted" { (row.about) }
            }
            td class={ (CELL) " md:w-3/10 max-md:col-start-2" } {
                Moved how=(How::Came(visit.came)) place=(row.came.as_deref());
            }
            td class={ (CELL) " whitespace-nowrap text-ink-muted max-md:hidden" } {
                (stay(watched, visit))
            }
            td class={ (CELL) " md:w-3/10 max-md:col-start-2" } {
                @if let Some(went) = visit.went {
                    Moved how=(How::Went(went)) place=(row.went.as_deref());
                } @else {
                    span class="text-kill" { "still there" }
                }
            }
        }
    }
}

#[component]
pub fn pilot_name<'a>(pilot: &'a Pilot) -> impl Renderable {
    let character = &pilot.character;
    maud! {
        EntityLink href=(attribute! { "/character/" (character.id) }) { (character.name) }
        @if let Some(ticker) = &pilot.corporation_ticker {
            span class="text-ink-muted" { " [" (ticker) "]" }
        }
    }
}
