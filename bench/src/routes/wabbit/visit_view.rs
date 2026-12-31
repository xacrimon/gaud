//! The history of visits, which is shared by the pages of grids (`grid_view`) and systems
//! (`local_view`). It has the filter, the paging, the table and the partials that keep the
//! first page up to date.

use super::filter_fields;
use super::filters::Source;
use super::{frame, listing, paging, reports};
use crate::components::{self, LABEL};
use crate::{App, fmt};
use gaud::{Escaped, Html, Text, component, escaped, html, text};
pub use shared::routes::wabbit::visit_view::*;
use std::cmp::Reverse;

/// Writes how long a visit lasted.
pub fn stay(watched: &Watched, visit: &Visit) -> impl Text {
    let (length, known) = watched.stay(visit);
    fmt::stay(length, known)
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
pub fn panel(cx: &App, heading: &str, note: &Html, actions: Option<&Html>, content: &Html) -> Html {
    html!(cx,
        div id=(THERE) {
            @components::section_head(heading) {
                @components::note { (note) }
                @components::actions(actions)
            }
            (content)
        }
    )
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
        div id=(HEAD) {
            @components::section_head("visits") {
                @components::note { "most recent departure first" }
                @components::actions(pager.as_ref())
            }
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
        div id=(VISITS) {
            @if rows.is_empty() && history.breaks.is_empty() {
                @components::empty(nobody)
            } @else {
                @visit_table(rows, &history.breaks, &history.watched, history.at)
            }
            @paging::foot(pager.as_ref())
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

const ROW: Escaped =
    escaped!("border-b border-line-soft max-md:grid max-md:grid-cols-[5.5rem_1fr] max-md:py-1.5");
const CELL: Escaped =
    escaped!("px-4 py-1.5 text-left align-top font-mono text-xs max-md:py-0.5 max-md:pl-0");
const TIME: Escaped = escaped!("whitespace-nowrap text-ink-muted max-md:pl-4");

#[component]
fn pause(cx: &App, one: &Break) -> Html {
    let lasted = one.ended_at - one.started_at;
    html!(cx,
        tr class={ <ROW> " bg-surface" } {
            td.<CELL>.<TIME> { (fmt::time_of_day(one.ended_at)) }
            td class={ <CELL> " text-ink-muted" } colspan=(HEADINGS.len() - 1) {
                "watched again " @if lasted >= 60 { "after " } (fmt::stay(lasted, true))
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
                (stay(watched, visit))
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

#[component]
pub fn pilot(cx: &App, who: &Pilot) -> Html {
    html!(cx,
        @components::entity_link(text!("/character/" (who.character.id)), &who.character.name)
        @if let Some(ticker) = &who.corporation_ticker {
            span class="text-ink-muted" { " [" (ticker) "]" }
        }
    )
}
