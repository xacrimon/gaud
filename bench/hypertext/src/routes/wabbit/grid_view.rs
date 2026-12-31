//! The page of a structure's grid, with who is on it now and past visits.

use super::addresses;
use super::filters::Source;
use super::frame::{Elsewhere, Framed, SystemName};
use super::visit_view::{self, News, Row, TherePanel, Visit, VisitTable, VisitsPage};
use crate::components::{Empty, Note, SectionHead};
use crate::fmt;
use crate::prelude::*;
use shared::App;
pub use shared::routes::wabbit::grid_view::*;

pub fn show(cx: &App, shown: &Grid) -> impl Renderable {
    maud! { Framed cx=cx frame=(&shown.frame) { GridPage shown=shown; } }
}

/// Renders the partials of the stream that keeps the first page of a grid up to date.
pub fn news(shown: &Grid) -> impl Renderable {
    let rows = rows(shown, &shown.history.visits);
    maud! {
        News history=(&shown.history) rows=(&rows) { OnGrid shown=shown; }
    }
}

/// Describes visits to the grid.
fn rows<'a>(shown: &'a Grid, visits: &'a [Visit]) -> Vec<Row<'a, impl Renderable>> {
    visits
        .iter()
        .map(|visit| Row {
            visit,
            about: about(visit),
            came: came_from(shown, visit),
            went: went_to(shown, visit),
        })
        .collect()
}

fn about(visit: &Visit) -> impl Renderable {
    let group = visit_view::group(&visit.pilot);
    // Visits to a grid always have a ship, so this is only `None` in theory.
    let ship = visit.ship.as_ref();
    maud! {
        @if let Some(ship) = ship {
            span class="text-ink" { (ship.name) }
        }
        @if ship.is_some() && group.is_some() { ", " }
        @if let Some(group) = group { (group.name) }
    }
}

#[component]
fn grid_page<'a>(shown: &'a Grid) -> impl Renderable {
    let (watch, system) = (&shown.watch, &shown.system);
    let rows = rows(shown, &shown.history.visits);

    maud! {
        SectionHead heading=(&watch.name) {
            Note {
                SystemName system=system href=(None) region_href=(None);
                Elsewhere system_id=(system.id) more=(&[("local", addresses::local(system.id))]);
            }
        }
        // Nothing changes on a grid once its order has ended.
        VisitsPage history=(&shown.history)
            rows=(&rows)
            source=(Source::Grid)
            changes=(watch.ended_at.is_none()) {
            OnGrid shown=shown;
        }
    }
}

/// Renders the ships on the grid, or `nobody` if there are none.
#[component]
fn ships<'a>(shown: &'a Grid, nobody: &'a str) -> impl Renderable {
    let history = &shown.history;
    let rows = rows(shown, &history.there);

    maud! {
        @if rows.is_empty() {
            Empty message=nobody;
        } @else {
            VisitTable rows=(&rows) breaks=(&[]) watched=(&history.watched) now=(history.at);
        }
    }
}

#[component]
fn on_grid<'a>(shown: &'a Grid) -> impl Renderable {
    let (watch, history) = (&shown.watch, &shown.history);

    maud! {
        @if let Some(ended_at) = watch.ended_at {
            TherePanel heading="on grid"
                note=(maud! { "watched until " (fmt::timestamp(ended_at)) })
                reported=(None) {
                Empty message=UNWATCHED;
            }
        } @else if let Some(live) = &shown.live {
            @let heading = format!("on grid: {}", visit_view::pilots(history, Some(live.count)));
            TherePanel heading=(&heading)
                note=(maud! {
                    @if let Some(docked) = live.docked {
                        (fmt::number(docked)) " docked, "
                    }
                    span class="text-kill" { "watched" }
                    " by " (watch.character_name) " since " (fmt::timestamp(live.since))
                })
                reported=(Some(history)) {
                Ships shown=shown
                    nobody=(if history.asked.is_everything() {
                        "Nobody."
                    } else {
                        "Nobody matches the filter."
                    });
            }
        } @else {
            TherePanel heading="on grid"
                note=(maud! {
                    span class="text-loss" { "not watched right now" }
                    ", by " (watch.character_name)
                    @if let Some(problem) = &shown.problem {
                        ": " (problem)
                    }
                    // These visits are ended if the grid stays unwatched for too long.
                    @if !history.there.is_empty() {
                        ", " (visit_view::pilots(history, None)) " when last watched, at "
                        (fmt::timestamp(history.watched.until))
                    }
                })
                reported=(Some(history)) {
                Ships shown=shown nobody=UNWATCHED;
            }
        }
    }
}

pub fn report_failed(cx: &App, failed: &Failed) -> impl Renderable {
    maud! {
        Framed cx=cx frame=(&failed.frame) {
            SectionHead heading=(failed.site) {}
            Empty message=(&failed.why);
        }
    }
}
