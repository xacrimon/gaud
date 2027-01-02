//! The page of a system's local, with who is there now and past visits.

use super::filters::Source;
use super::visit_view::{self, Came, Row, Visit};
use super::{addresses, frame};
use crate::components;
use crate::{App, fmt};
use gaud::{Html, component, html};
pub use shared::routes::wabbit::local_view::*;

pub fn show<'a>(cx: &'a App, shown: &'a Local) -> Html<'a> {
    html!(cx, @frame::page(&shown.frame) { @render(shown) })
}

/// Renders the partials of the stream that keeps the first page of a system up to date.
pub fn news<'a>(cx: &'a App, shown: &'a Local) -> Html<'a> {
    let rows = rows(cx, shown);
    html!(cx, @visit_view::news(&shown.history, &rows) { @there(shown) })
}

#[component]
fn render(cx: &App, shown: &Local) -> Html {
    let system = &shown.system;
    let grids: Vec<(&str, String)> = shown
        .watches
        .iter()
        .map(|watch| (watch.name.as_str(), addresses::grid(watch.structure_id)))
        .collect();
    let rows = rows(cx, shown);

    html!(cx,
        @components::section_head("local") {
            @components::note {
                @frame::system(system, None, None)
                @frame::elsewhere(system.id, &grids)
            }
        }
        @visit_view::render(&shown.history, &rows, Source::Local, true) { @there(shown) }
    )
}

#[component]
fn there(cx: &App, shown: &Local) -> Html {
    let (history, by) = (&shown.history, shown.by.join(", "));

    let Some(live) = &shown.live else {
        if !shown.by.is_empty() {
            let are = if shown.by.len() == 1 { "is" } else { "are" };
            let note = html!(cx, (by) " " (are) " there");
            return html!(cx,
                @visit_view::panel("in system", &note, None) {
                    @components::empty("EVE doesn't show who is in this system.")
                }
            );
        }

        let report = visit_view::report_buttons(cx, history);
        let note = html!(cx,
            span.text-loss { "not watched right now" }
            // These visits are ended if the system stays unwatched for too long.
            @if !history.there.is_empty() {
                ", " (visit_view::pilots(history, None)) " when last watched, at "
                (fmt::timestamp(history.watched.until))
            }
        );
        return html!(cx,
            @visit_view::panel("in system", &note, report.as_ref()) {
                @if history.there.is_empty() {
                    @components::empty("We can't see who is there without a character in the system.")
                } @else {
                    @groups(shown)
                }
            }
        );
    };

    let nobody = if history.asked.is_everything() {
        "Nobody else."
    } else {
        "Nobody matches the filter."
    };
    let report = visit_view::report_buttons(cx, history);
    let note = html!(cx,
        "besides " (by) ", "
        span.text-kill { "watched" }
        " since " (fmt::timestamp(live.since))
    );
    html!(cx,
        @visit_view::panel(
            &format!("in system: {}", visit_view::pilots(history, Some(live.count))),
            &note,
            report.as_ref(),
        ) {
            @if history.there.is_empty() {
                @components::empty(nobody)
            } @else {
                @groups(shown)
            }
        }
    )
}

/// Renders the pilots by group, with the largest group first.
///
/// Pilots who are the only one of their group are put together at the end. The latest
/// arrivals come first within each group.
#[component]
fn groups(cx: &App, shown: &Local) -> Html {
    let (several, alone) = by_group(&shown.history.there);

    html!(cx,
        div.border-b.border-line.font-mono.text-xs {
            @for (group, visits) in &several {
                @members(shown, visits) {
                    @if let Some(href) = &group.href {
                        a.text-ink."hover:text-accent" href=(href) { (group.name) }
                    } @else {
                        span.text-ink-muted { (group.name) }
                    }
                    @if let Some(militia) = group.militia {
                        p.text-ink-muted { (militia) }
                    }
                }
            }
            @if !alone.is_empty() {
                @members(shown, &alone) {
                    span.text-ink-muted { "one per group" }
                }
            }
        }
    )
}

/// Renders the pilots of a group after its size and `name`.
#[component]
fn members(cx: &App, shown: &Local, visits: &[&Visit], name: &Html) -> Html {
    let watched = &shown.history.watched;

    html!(cx,
        div.grid.gap-x-4.gap-y-0.5.border-b.border-line-soft.px-4.py-1.5."last:border-0"
            ."md:grid-cols-[16rem_1fr]" {
            div.flex.items-baseline.gap-2 {
                span.w-6.shrink-0.text-right.text-ink-strong { (visits.len()) }
                div { (name) }
            }
            div.flex.flex-wrap.gap-x-4.gap-y-0.5."max-md:pl-8" {
                @for visit in visits {
                    // This is the only place that shows the group of a pilot who is alone in it.
                    span title=[visit_view::group(&visit.pilot).map(|group| &group.name)] {
                        @visit_view::pilot(&visit.pilot)
                        span.text-ink-muted { " " (visit_view::stay(watched, visit)) }
                    }
                }
            }
        }
    )
}

fn rows<'a>(cx: &'a App, shown: &'a Local) -> Vec<Row<'a>> {
    shown
        .history
        .visits
        .iter()
        .map(|visit| row(cx, visit))
        .collect()
}

fn row<'a>(cx: &'a App, visit: &'a Visit) -> Row<'a> {
    let group = visit_view::group(&visit.pilot).map(|group| group.name.as_str());
    let about: Vec<&str> = group.into_iter().chain(visit.militia.as_deref()).collect();
    let about = about.join(", ");

    Row {
        visit,
        about: html!(cx, (about)),
        came: (visit.came != Came::WasThere).then(|| format!("at {}", time(visit))),
        went: None,
    }
}
