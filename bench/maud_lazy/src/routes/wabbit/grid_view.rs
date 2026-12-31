//! The page of a structure's grid, with who is on it now and past visits.

use super::filters::Source;
use super::visit_view::{self, Row, Visit};
use super::{addresses, frame};
use crate::components;
use crate::fmt::{Number, Timestamp};
use maud::{ToHtml, html_lazy};
use shared::App;
pub use shared::routes::wabbit::grid_view::*;

pub fn show(app: &App, shown: &Grid) -> impl ToHtml {
    let (watch, system, history) = (&shown.watch, &shown.system, &shown.history);
    // Nothing changes on a grid once its order has ended.
    let changes = watch.ended_at.is_none();

    frame::page(
        app,
        &shown.frame,
        html_lazy! {
            (components::section_head(&watch.name, components::note(html_lazy! {
                (frame::system(system, None, None))
                (frame::elsewhere(system.id, &[("local", addresses::local(system.id))]))
            })))
            (visit_view::render(
                app.now,
                history,
                on_grid(shown),
                rows(shown, &history.visits),
                Source::Grid,
                changes,
            ))
        },
    )
}

/// Renders the partials of the stream that keeps the first page of a grid up to date.
pub fn news(shown: &Grid) -> impl ToHtml {
    let history = &shown.history;
    visit_view::news(history, on_grid(shown), rows(shown, &history.visits))
}

fn rows<'a>(shown: &'a Grid, visits: &'a [Visit]) -> Vec<Row<'a, impl ToHtml>> {
    visits.iter().map(|visit| row(shown, visit)).collect()
}

/// Describes a visit to the grid.
fn row<'a>(shown: &'a Grid, visit: &'a Visit) -> Row<'a, impl ToHtml> {
    let group = visit_view::group(&visit.pilot);
    // Visits to a grid always have a ship, so this is only `None` in theory.
    let ship = visit.ship.as_ref();
    let about = html_lazy! {
        @if let Some(ship) = ship {
            span class="text-ink" { (ship.name) }
        }
        @if ship.is_some() && group.is_some() { ", " }
        @if let Some(group) = group { (group.name) }
    };

    Row {
        visit,
        about,
        came: came_from(shown, visit),
        went: went_to(shown, visit),
    }
}

/// Renders the ships on the grid, or `nobody` if there are none.
fn listed(shown: &Grid, nobody: &str) -> impl ToHtml {
    let history = &shown.history;
    let rows = rows(shown, &history.there);

    html_lazy! {
        @if rows.is_empty() {
            (components::empty(nobody))
        } @else {
            (visit_view::visit_table(&rows, &[], &history.watched, history.at))
        }
    }
}

fn on_grid(shown: &Grid) -> impl ToHtml {
    html_lazy! {
        @if let Some(ended_at) = shown.watch.ended_at {
            (visit_view::panel(
                "on grid",
                html_lazy! { "watched until " (Timestamp(ended_at)) },
                None,
                components::empty(UNWATCHED),
            ))
        } @else if let Some(live) = &shown.live {
            (watched(shown, live))
        } @else {
            (unwatched(shown))
        }
    }
}

fn watched(shown: &Grid, live: &Live) -> impl ToHtml {
    let history = &shown.history;
    let nobody = if history.asked.is_everything() {
        "Nobody."
    } else {
        "Nobody matches the filter."
    };
    let heading = html_lazy! { "on grid: " (visit_view::pilots(history, Some(live.count))) };
    let note = html_lazy! {
        @if let Some(docked) = live.docked {
            (Number(docked)) " docked, "
        }
        span class="text-kill" { "watched" }
        " by " (shown.watch.character_name) " since " (Timestamp(live.since))
    };
    visit_view::panel(heading, note, Some(history), listed(shown, nobody))
}

fn unwatched(shown: &Grid) -> impl ToHtml {
    let history = &shown.history;
    let note = html_lazy! {
        span class="text-loss" { "not watched right now" }
        ", by " (shown.watch.character_name)
        @if let Some(problem) = &shown.problem {
            ": " (problem)
        }
        // These visits are ended if the grid stays unwatched for too long.
        @if !history.there.is_empty() {
            ", " (visit_view::pilots(history, None)) " when last watched, at "
            (Timestamp(history.watched.until))
        }
    };
    visit_view::panel("on grid", note, Some(history), listed(shown, UNWATCHED))
}

pub fn report_failed(app: &App, failed: &Failed) -> impl ToHtml {
    frame::page(
        app,
        &failed.frame,
        html_lazy! {
            (components::section_head(failed.site, ""))
            (components::empty(&failed.why))
        },
    )
}
