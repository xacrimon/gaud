//! The history of visits, which is shared by the pages of grids (`grid_view`) and systems
//! (`local_view`). It has the filter, the paging, the table and the partials that keep the
//! first page up to date.

use super::filters::Source;
use super::{filter_fields, frame, listing, paging, reports};
use crate::components::{self, LABEL};
use crate::fmt::{self, Date, TimeOfDay};
use maud::{Html, html};
pub use shared::routes::wabbit::visit_view::*;
use std::cmp::Reverse;
use std::fmt::Display;

/// Writes how long a visit lasted.
pub fn stay(watched: &Watched, visit: &Visit) -> impl Display {
    let (length, known) = watched.stay(visit);
    fmt::stay(length, known)
}

/// A visit with the text to show for it.
pub struct Row<'a> {
    pub visit: &'a Visit,
    /// Shown below the pilot.
    pub about: Html,
    // Where they came from and went to, like `from Keepstar`, or when they came. For a jump
    // out it is just the name of the system. `None` if unknown.
    pub came: Option<String>,
    pub went: Option<String>,
}

/// Renders how someone came or went, and where from or to.
fn moved(how: How, place: Option<&str>) -> Html {
    let object = if how.is_to_ship() { " the ship" } else { "" };

    if how.is_unseen() {
        return html! { span class="text-ink-muted" { (how.words()) } };
    }
    if how == How::Went(Went::Destroyed) {
        return html! { span class="text-loss" { (how.words()) } };
    }

    let strong = if how.is_jump() {
        "font-semibold text-accent-strong"
    } else {
        "text-ink-strong"
    };
    html! {
        @match (how.jumped_to(), place) {
            (Some(jumped_to), Some(to)) => span class=(strong) { (jumped_to) " " (to) }
            (_, place) => {
                span class=(strong) { (how.words()) (object) }
                @if let Some(place) = place {
                    span class="text-ink-muted" { " " (place) }
                }
            }
        }
    }
}

/// Renders the page below its heading: `there`, the filter form for `source` and the visits.
///
/// `there` is only included on the first page. That page is also kept up to date if `changes`
/// is set.
pub fn render(
    now: i64,
    history: &History,
    there: Html,
    rows: &[Row],
    source: Source,
    changes: bool,
) -> Html {
    let content = html! {
        @if history.is_first() { (there) }
        (head(history))
        (filter_form(now, history, source))
        (listed(history, rows))
    };

    if history.is_first() && changes {
        return frame::live(&history.live_link(), content);
    }
    content
}

/// Renders the part that shows who is there.
pub fn panel(heading: &str, note: Html, actions: Option<&Html>, content: Html) -> Html {
    html! {
        div id=(THERE) {
            (components::section_head(heading, Some(note), actions))
            (content)
        }
    }
}

/// Renders the buttons that report who is there, or `None` if there is nobody to report.
pub fn report_buttons(history: &History) -> Option<Html> {
    if history.there.is_empty() {
        return None;
    }
    let action = history.asked.link(&format!("{}/report", history.path), &[]);
    Some(reports::buttons(&action))
}

/// Renders the partials that keep the first page up to date.
pub fn news(history: &History, there: Html, rows: &[Row]) -> Html {
    html! {
        (frame::piece(THERE, there))
        (frame::piece(HEAD, head(history)))
        (frame::piece(VISITS, listed(history, rows)))
    }
}

fn head(history: &History) -> Html {
    let note = html! { "most recent departure first" };
    html! {
        div id=(HEAD) {
            (components::section_head("visits", Some(note), pager(history).as_ref()))
        }
    }
}

/// Renders links to the next page and back to the first.
fn pager(history: &History) -> Option<Html> {
    paging::scroller(
        (!history.is_first()).then(|| history.link(&[])),
        history
            .older
            .as_ref()
            .map(|older| history.link(&[("before", older)])),
    )
}

fn filter_form(now: i64, history: &History, source: Source) -> Html {
    let asked = &history.asked;
    html! {
        form class="flex flex-col gap-2.5 border-b border-line px-4 py-3" action=(history.path) {
            (filter_fields::render(&asked.typed, &asked.mistakes, &[source], false, "visits"))
            (paging::period_row(now, &asked.scrolled.period, |since, until| {
                history.link(&[("from", since), ("until", until)])
            }))
        }
    }
}

fn listed(history: &History, rows: &[Row]) -> Html {
    let nobody = if !history.asked.mistakes.0.is_empty() {
        "The filter has errors, see above."
    } else if history.asked.is_everything() {
        "No visits yet."
    } else {
        "No visits match the filter."
    };

    html! {
        div id=(VISITS) {
            @if rows.is_empty() && history.breaks.is_empty() {
                (components::empty(nobody))
            } @else {
                (visit_table(rows, &history.breaks, &history.watched, history.at))
            }
            (paging::foot(pager(history).as_ref()))
        }
    }
}

/// Renders a table of visits and breaks. On narrow screens each visit is a block instead.
pub fn visit_table(rows: &[Row], breaks: &[Break], watched: &Watched, now: i64) -> Html {
    html! {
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

enum Timed<'a> {
    Visit(&'a Row<'a>),
    Break(&'a Break),
}

/// Renders the visits and breaks by day, newest first.
///
/// Open visits are listed under the day they began.
fn by_day(rows: &[Row], breaks: &[Break], watched: &Watched, now: i64) -> Html {
    let visits = rows.iter().map(|row| {
        let at = row.visit.left_at.unwrap_or(row.visit.arrived_at);
        (at, Timed::Visit(row))
    });
    let breaks = breaks.iter().map(|one| (one.ended_at, Timed::Break(one)));
    let mut timed: Vec<(i64, Timed<'_>)> = visits.chain(breaks).collect();
    timed.sort_by_key(|(at, _)| Reverse(*at));

    html! {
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

fn pause(one: &Break) -> Html {
    let lasted = one.ended_at - one.started_at;
    html! {
        tr.(ROW).bg-surface {
            td.(CELL).(TIME) { (TimeOfDay(one.ended_at)) }
            td.(CELL).text-ink-muted colspan=(HEADINGS.len() - 1) {
                "watched again " @if lasted >= 60 { "after " } (fmt::stay(lasted, true))
            }
        }
    }
}

fn visit(row: &Row, watched: &Watched) -> Html {
    let visit = row.visit;

    html! {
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

pub fn pilot(who: &Pilot) -> Html {
    let character = &who.character;
    html! {
        (components::entity_link(format_args!("/character/{}", character.id), &character.name))
        @if let Some(ticker) = &who.corporation_ticker {
            span class="text-ink-muted" { " [" (ticker) "]" }
        }
    }
}
