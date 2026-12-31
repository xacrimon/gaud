//! The history of visits, which is shared by the pages of grids (`grid_view`) and systems
//! (`local_view`). It has the filter, the paging, the table and the partials that keep the
//! first page up to date.

use super::filters::Source;
use super::{filter_fields, frame, listing, paging, reports};
use crate::components::{self, LABEL};
use crate::fmt::{self, Date, TimeOfDay};
use maud::{ToHtml, html_lazy};
pub use shared::routes::wabbit::visit_view::*;
use std::cmp::Reverse;
use std::fmt::Display;

/// Writes how long a visit lasted.
pub fn stay(watched: &Watched, visit: &Visit) -> impl Display {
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
fn moved(how: How, place: Option<&str>) -> impl ToHtml {
    let object = if how.is_to_ship() { " the ship" } else { "" };
    let strong = if how.is_jump() {
        "font-semibold text-accent-strong"
    } else {
        "text-ink-strong"
    };

    html_lazy! {
        @if how.is_unseen() {
            span class="text-ink-muted" { (how.words()) }
        } @else if how == How::Went(Went::Destroyed) {
            span class="text-loss" { (how.words()) }
        } @else if let (Some(jumped_to), Some(to)) = (how.jumped_to(), place) {
            span class=(strong) { (jumped_to) " " (to) }
        } @else {
            span class=(strong) { (how.words()) (object) }
            @if let Some(place) = place {
                span class="text-ink-muted" { " " (place) }
            }
        }
    }
}

/// Renders the page below its heading: `there`, the filter form for `source` and the visits.
///
/// `there` is only included on the first page. That page is also kept up to date if `changes`
/// is set.
pub fn render<'a>(
    now: i64,
    history: &'a History,
    there: impl ToHtml,
    rows: Vec<Row<'a, impl ToHtml>>,
    source: Source,
    changes: bool,
) -> impl ToHtml {
    let content = html_lazy! {
        @if history.is_first() { (there) }
        (head(history))
        (filter_form(now, history, source))
        (listed(history, &rows))
    };

    html_lazy! {
        @if history.is_first() && changes {
            (frame::live(history.live_link(), &content))
        } @else {
            (content)
        }
    }
}

/// Renders the part that shows who is there. If `report` is given, that's with the buttons to
/// report them to other sites.
pub fn panel(
    heading: impl ToHtml,
    note: impl ToHtml,
    report: Option<&History>,
    content: impl ToHtml,
) -> impl ToHtml {
    html_lazy! {
        div id=(THERE) {
            @let note = &note;
            (components::section_head(&heading, html_lazy! {
                (components::note(note))
                (components::actions(report.and_then(report_buttons)))
            }))
            (content)
        }
    }
}

/// Renders the buttons that report who is there, or `None` if there is nobody to report.
fn report_buttons(history: &History) -> Option<impl ToHtml> {
    if history.there.is_empty() {
        return None;
    }
    let action = history.asked.link(&format!("{}/report", history.path), &[]);
    Some(html_lazy! { (reports::buttons(&action)) })
}

/// Renders the partials that keep the first page up to date.
pub fn news<'a>(
    history: &'a History,
    there: impl ToHtml,
    rows: Vec<Row<'a, impl ToHtml>>,
) -> impl ToHtml {
    html_lazy! {
        (frame::piece(THERE, &there))
        (frame::piece(HEAD, head(history)))
        (frame::piece(VISITS, listed(history, &rows)))
    }
}

fn head(history: &History) -> impl ToHtml {
    html_lazy! {
        div id=(HEAD) {
            (components::section_head("visits", html_lazy! {
                (components::note("most recent departure first"))
                (components::actions(pager(history)))
            }))
        }
    }
}

/// Renders links to the next page and back to the first.
fn pager(history: &History) -> Option<impl ToHtml> {
    paging::scroller(
        (!history.is_first()).then(|| history.link(&[])),
        history
            .older
            .as_ref()
            .map(|older| history.link(&[("before", older)])),
    )
}

fn filter_form(now: i64, history: &History, source: Source) -> impl ToHtml {
    let asked = &history.asked;
    html_lazy! {
        form class="flex flex-col gap-2.5 border-b border-line px-4 py-3" action=(history.path) {
            (filter_fields::render(&asked.typed, &asked.mistakes, &[source], false, "visits"))
            (paging::period_row(now, &asked.scrolled.period, |since, until| {
                history.link(&[("from", since), ("until", until)])
            }))
        }
    }
}

fn listed(history: &History, rows: &[Row<'_, impl ToHtml>]) -> impl ToHtml {
    let nobody = if !history.asked.mistakes.0.is_empty() {
        "The filter has errors, see above."
    } else if history.asked.is_everything() {
        "No visits yet."
    } else {
        "No visits match the filter."
    };

    html_lazy! {
        div id=(VISITS) {
            @if rows.is_empty() && history.breaks.is_empty() {
                (components::empty(nobody))
            } @else {
                (visit_table(rows, &history.breaks, &history.watched, history.at))
            }
            (paging::foot(pager(history)))
        }
    }
}

/// Renders a table of visits and breaks. On narrow screens each visit is a block instead.
pub fn visit_table(
    rows: &[Row<'_, impl ToHtml>],
    breaks: &[Break],
    watched: &Watched,
    now: i64,
) -> impl ToHtml {
    html_lazy! {
        table class="w-full" {
            thead class="max-md:hidden" {
                tr class="border-b border-line" {
                    @for one in HEADINGS {
                        th class={ "px-4 py-1.5 text-left " (LABEL) } { (one) }
                    }
                }
            }
            tbody { (by_day(rows, breaks, watched, now)) }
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
fn by_day<'a, A: ToHtml>(
    rows: &'a [Row<'a, A>],
    breaks: &'a [Break],
    watched: &Watched,
    now: i64,
) -> impl ToHtml {
    let visits = rows.iter().map(|row| {
        let at = row.visit.left_at.unwrap_or(row.visit.arrived_at);
        (at, Timed::Visit(row))
    });
    let breaks = breaks.iter().map(|one| (one.ended_at, Timed::Break(one)));
    let mut timed: Vec<(i64, Timed<'a, A>)> = visits.chain(breaks).collect();
    timed.sort_by_key(|(at, _)| Reverse(*at));

    html_lazy! {
        @for (index, (at, one)) in timed.iter().enumerate() {
            // The day is a heading above its first entry, except for today.
            @if day(*at) != day(now) && (index == 0 || day(timed[index - 1].0) != day(*at)) {
                tr class="border-b border-line-soft bg-surface" {
                    td class={ (listing::CELL) " text-ink-muted max-md:block" } colspan=(HEADINGS.len()) {
                        (Date(*at))
                    }
                }
            }
            @match one {
                Timed::Break(one) => (pause(one)),
                Timed::Visit(row) => (visit(row, watched)),
            }
        }
    }
}

const ROW: &str =
    "border-b border-line-soft max-md:grid max-md:grid-cols-[5.5rem_1fr] max-md:py-1.5";
const CELL: &str = "px-4 py-1.5 text-left align-top font-mono text-xs max-md:py-0.5 max-md:pl-0";
const TIME: &str = "whitespace-nowrap text-ink-muted max-md:pl-4";

fn pause(one: &Break) -> impl ToHtml {
    let lasted = one.ended_at - one.started_at;
    html_lazy! {
        tr.(ROW).bg-surface {
            td.(CELL).(TIME) { (TimeOfDay(one.ended_at)) }
            td.(CELL).text-ink-muted colspan=(HEADINGS.len() - 1) {
                "watched again " @if lasted >= 60 { "after " } (fmt::stay(lasted, true))
            }
        }
    }
}

fn visit(row: &Row<'_, impl ToHtml>, watched: &Watched) -> impl ToHtml {
    let visit = row.visit;

    html_lazy! {
        tr class=(ROW) {
            td.(CELL).(TIME) { (TimeOfDay(visit.left_at.unwrap_or(visit.arrived_at))) }
            td class={ (CELL) " md:w-3/10" } {
                (pilot(&visit.pilot))
                div class="text-ink-muted" { (row.about) }
            }
            td class={ (CELL) " md:w-3/10 max-md:col-start-2" } {
                (moved(How::Came(visit.came), row.came.as_deref()))
            }
            td class={ (CELL) " whitespace-nowrap text-ink-muted max-md:hidden" } {
                (stay(watched, visit))
            }
            td class={ (CELL) " md:w-3/10 max-md:col-start-2" } {
                @if let Some(went) = visit.went {
                    (moved(How::Went(went), row.went.as_deref()))
                } @else {
                    span class="text-kill" { "still there" }
                }
            }
        }
    }
}

pub fn pilot(who: &Pilot) -> impl ToHtml {
    let character = &who.character;
    html_lazy! {
        (components::entity_link(format_args!("/character/{}", character.id), &character.name))
        @if let Some(ticker) = &who.corporation_ticker {
            span class="text-ink-muted" { " [" (ticker) "]" }
        }
    }
}
