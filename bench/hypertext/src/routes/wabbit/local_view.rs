//! The page of a system's local, with who is there now and past visits.

use super::addresses;
use super::filters::Source;
use super::frame::{Elsewhere, Framed, SystemName};
use super::visit_view::{self, Came, News, PilotName, Row, TherePanel, Visit, VisitsPage, Watched};
use crate::components::{Empty, Note, SectionHead};
use crate::fmt;
use crate::prelude::*;
use shared::App;
pub use shared::routes::wabbit::local_view::*;

pub fn show(cx: &App, shown: &Local) -> impl Renderable {
    maud! { Framed cx=cx frame=(&shown.frame) { LocalPage shown=shown; } }
}

/// Renders the partials of the stream that keeps the first page of a system up to date.
pub fn news(shown: &Local) -> impl Renderable {
    let rows = rows(shown);
    maud! {
        News history=(&shown.history) rows=(&rows) { InSystem shown=shown; }
    }
}

#[component]
fn local_page<'a>(shown: &'a Local) -> impl Renderable {
    let system = &shown.system;
    let grids: Vec<(&str, String)> = shown
        .watches
        .iter()
        .map(|watch| (watch.name.as_str(), addresses::grid(watch.structure_id)))
        .collect();
    let rows = rows(shown);

    maud! {
        SectionHead heading="local" {
            Note {
                SystemName system=system href=(None) region_href=(None);
                Elsewhere system_id=(system.id) more=(&grids);
            }
        }
        VisitsPage history=(&shown.history) rows=(&rows) source=(Source::Local) changes=true {
            InSystem shown=shown;
        }
    }
}

#[component]
fn in_system<'a>(shown: &'a Local) -> impl Renderable {
    let (history, by) = (&shown.history, shown.by.join(", "));

    maud! {
        @if let Some(live) = &shown.live {
            @let heading = format!("in system: {}", visit_view::pilots(history, Some(live.count)));
            TherePanel heading=(&heading)
                note=(maud_borrow! {
                    "besides " (by) ", "
                    span class="text-kill" { "watched" }
                    " since " (fmt::timestamp(live.since))
                })
                reported=(Some(history)) {
                @if !history.there.is_empty() {
                    Groups shown=shown;
                } @else if history.asked.is_everything() {
                    Empty message="Nobody else.";
                } @else {
                    Empty message="Nobody matches the filter.";
                }
            }
        } @else if !shown.by.is_empty() {
            TherePanel heading="in system"
                note=(maud_borrow! { (by) @if shown.by.len() == 1 { " is" } @else { " are" } " there" })
                reported=(None) {
                Empty message="EVE doesn't show who is in this system.";
            }
        } @else {
            TherePanel heading="in system"
                note=(maud! {
                    span class="text-loss" { "not watched right now" }
                    // These visits are ended if the system stays unwatched for too long.
                    @if !history.there.is_empty() {
                        ", " (visit_view::pilots(history, None)) " when last watched, at "
                        (fmt::timestamp(history.watched.until))
                    }
                })
                reported=(Some(history)) {
                @if history.there.is_empty() {
                    Empty message="We can't see who is there without a character in the system.";
                } @else {
                    Groups shown=shown;
                }
            }
        }
    }
}

/// Renders the pilots by group, with the largest group first.
///
/// Pilots who are the only one of their group are put together at the end. The latest
/// arrivals come first within each group.
#[component]
fn groups<'a>(shown: &'a Local) -> impl Renderable {
    let (several, alone) = by_group(&shown.history.there);
    let watched = &shown.history.watched;

    maud! {
        div class="border-b border-line font-mono text-xs" {
            @for (group, visits) in &several {
                GroupMembers watched=watched visits=visits {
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
            @if !alone.is_empty() {
                GroupMembers watched=watched visits=(&alone) {
                    span class="text-ink-muted" { "one per group" }
                }
            }
        }
    }
}

/// Renders the pilots of a group after its size and name, which is the children.
#[component]
fn group_members<'a, R: Renderable>(
    watched: &'a Watched,
    visits: &'a [&'a Visit],
    children: &R,
) -> impl Renderable {
    maud! {
        div class="grid gap-x-4 gap-y-0.5 border-b border-line-soft px-4 py-1.5 last:border-0 \
                   md:grid-cols-[16rem_1fr]" {
            div class="flex items-baseline gap-2" {
                span class="w-6 shrink-0 text-right text-ink-strong" { (visits.len()) }
                div { (children) }
            }
            div class="flex flex-wrap gap-x-4 gap-y-0.5 max-md:pl-8" {
                @for visit in visits {
                    // This is the only place that shows the group of a pilot who is alone in it.
                    span title=[visit_view::group(&visit.pilot).map(|group| &group.name)] {
                        PilotName pilot=(&visit.pilot);
                        span class="text-ink-muted" { " " (visit_view::stay(watched, visit)) }
                    }
                }
            }
        }
    }
}

fn rows(shown: &Local) -> Vec<Row<'_, impl Renderable>> {
    let visits = shown.history.visits.iter();
    visits
        .map(|visit| Row {
            visit,
            about: about(visit),
            came: (visit.came != Came::WasThere).then(|| format!("at {}", time(visit))),
            went: None,
        })
        .collect()
}

/// Renders the group of a pilot and the militia they are in, where known.
fn about(visit: &Visit) -> impl Renderable {
    let group = visit_view::group(&visit.pilot).map(|group| &group.name);
    let militia = visit.militia.as_ref();
    maud! {
        (group)
        @if group.is_some() && militia.is_some() { ", " }
        (militia)
    }
}
