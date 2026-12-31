//! The page of a system's local, with who is there now and past visits.

use super::filters::Source;
use super::visit_view::{self, Came, Row, Visit};
use super::{addresses, frame};
use crate::components;
use crate::fmt::Timestamp;
use maud::{Html, html};
use shared::App;
pub use shared::routes::wabbit::local_view::*;

pub fn show(app: &App, shown: &Local) -> Html {
    let system = &shown.system;
    let grids: Vec<(&str, String)> = shown
        .watches
        .iter()
        .map(|watch| (watch.name.as_str(), addresses::grid(watch.structure_id)))
        .collect();
    let note = html! {
        (frame::system(system, None, None))
        (frame::elsewhere(system.id, &grids))
    };

    frame::page(
        app,
        &shown.frame,
        html! {
            (components::section_head("local", Some(note), None))
            (visit_view::render(
                app.now,
                &shown.history,
                there(shown),
                &rows(shown),
                Source::Local,
                true,
            ))
        },
    )
}

/// Renders the partials of the stream that keeps the first page of a system up to date.
pub fn news(shown: &Local) -> Html {
    visit_view::news(&shown.history, there(shown), &rows(shown))
}

fn there(shown: &Local) -> Html {
    let (history, by) = (&shown.history, shown.by.join(", "));

    let Some(live) = &shown.live else {
        if !shown.by.is_empty() {
            let are = if shown.by.len() == 1 { "is" } else { "are" };
            return visit_view::panel(
                "in system",
                html! { (by) " " (are) " there" },
                None,
                components::empty("EVE doesn't show who is in this system."),
            );
        }

        let note = html! {
            span class="text-loss" { "not watched right now" }
            // These visits are ended if the system stays unwatched for too long.
            @if !history.there.is_empty() {
                ", " (visit_view::pilots(history, None)) " when last watched, at "
                (Timestamp(history.watched.until))
            }
        };
        return visit_view::panel(
            "in system",
            note,
            visit_view::report_buttons(history).as_ref(),
            listed(
                shown,
                "We can't see who is there without a character in the system.",
            ),
        );
    };

    let nobody = if history.asked.is_everything() {
        "Nobody else."
    } else {
        "Nobody matches the filter."
    };
    let heading = format!(
        "in system: {}",
        visit_view::pilots(history, Some(live.count))
    );
    let note = html! {
        "besides " (by) ", "
        span class="text-kill" { "watched" }
        " since " (Timestamp(live.since))
    };
    let report = visit_view::report_buttons(history);
    visit_view::panel(&heading, note, report.as_ref(), listed(shown, nobody))
}

/// Renders the pilots by group, or `nobody` if there are none.
fn listed(shown: &Local, nobody: &str) -> Html {
    if shown.history.there.is_empty() {
        return components::empty(nobody);
    }
    let (several, alone) = by_group(&shown.history.there);

    html! {
        div class="border-b border-line font-mono text-xs" {
            @for (group, visits) in &several {
                (members(shown, visits, name(group)))
            }
            @if !alone.is_empty() {
                (members(shown, &alone, html! {
                    span class="text-ink-muted" { "one per group" }
                }))
            }
        }
    }
}

fn name(group: &Group) -> Html {
    html! {
        @if let Some(href) = &group.href {
            a class="text-ink hover:text-accent" href=(href) { (group.name) }
        } @else {
            span class="text-ink-muted" { (group.name) }
        }
        @if let Some(militia) = group.militia {
            p class="text-ink-muted" { (militia) }
        }
    }
}

/// Renders the pilots of a group after its size and `name`.
fn members(shown: &Local, visits: &[&Visit], name: Html) -> Html {
    let watched = &shown.history.watched;

    html! {
        div class="grid gap-x-4 gap-y-0.5 border-b border-line-soft px-4 py-1.5 last:border-0 \
                   md:grid-cols-[16rem_1fr]" {
            div class="flex items-baseline gap-2" {
                span class="w-6 shrink-0 text-right text-ink-strong" { (visits.len()) }
                div { (name) }
            }
            div class="flex flex-wrap gap-x-4 gap-y-0.5 max-md:pl-8" {
                @for visit in visits {
                    // This is the only place that shows the group of a pilot who is alone in it.
                    span title=[visit_view::group(&visit.pilot).map(|group| &group.name)] {
                        (visit_view::pilot(&visit.pilot))
                        span class="text-ink-muted" { " " (visit_view::stay(watched, visit)) }
                    }
                }
            }
        }
    }
}

fn rows(shown: &Local) -> Vec<Row<'_>> {
    shown.history.visits.iter().map(row).collect()
}

fn row(visit: &Visit) -> Row<'_> {
    let group = visit_view::group(&visit.pilot).map(|group| &group.name);
    let militia = visit.militia.as_ref();

    Row {
        visit,
        about: html! {
            @if let Some(group) = group { (group) }
            @if group.is_some() && militia.is_some() { ", " }
            @if let Some(militia) = militia { (militia) }
        },
        came: (visit.came != Came::WasThere).then(|| format!("at {}", time(visit))),
        went: None,
    }
}
