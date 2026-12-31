//! The page of a structure's grid, with who is on it now and past visits.

use super::filters::Source;
use super::visit_view::{self, Row, Visit};
use super::{addresses, frame};
use crate::components;
use crate::fmt::{Number, Timestamp};
use maud::{Html, html};
use shared::App;
pub use shared::routes::wabbit::grid_view::*;

pub fn show(app: &App, shown: &Grid) -> Html {
    let (watch, system, history) = (&shown.watch, &shown.system, &shown.history);
    let note = html! {
        (frame::system(system, None, None))
        (frame::elsewhere(system.id, &[("local", addresses::local(system.id))]))
    };
    // Nothing changes on a grid once its order has ended.
    let changes = watch.ended_at.is_none();

    frame::page(
        app,
        &shown.frame,
        html! {
            (components::section_head(&watch.name, Some(note), None))
            (visit_view::render(
                app.now,
                history,
                on_grid(shown),
                &rows(shown, &history.visits),
                Source::Grid,
                changes,
            ))
        },
    )
}

/// Renders the partials of the stream that keeps the first page of a grid up to date.
pub fn news(shown: &Grid) -> Html {
    let history = &shown.history;
    visit_view::news(history, on_grid(shown), &rows(shown, &history.visits))
}

fn rows<'a>(shown: &Grid, visits: &'a [Visit]) -> Vec<Row<'a>> {
    visits.iter().map(|visit| row(shown, visit)).collect()
}

/// Describes a visit to the grid.
fn row<'a>(shown: &Grid, visit: &'a Visit) -> Row<'a> {
    let group = visit_view::group(&visit.pilot);
    // Visits to a grid always have a ship, so this is only `None` in theory.
    let ship = visit.ship.as_ref();
    let about = html! {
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
fn listed(shown: &Grid, nobody: &str) -> Html {
    let history = &shown.history;
    if history.there.is_empty() {
        return components::empty(nobody);
    }
    let rows = rows(shown, &history.there);
    visit_view::visit_table(&rows, &[], &history.watched, history.at)
}

fn on_grid(shown: &Grid) -> Html {
    let (watch, history) = (&shown.watch, &shown.history);

    if let Some(ended_at) = watch.ended_at {
        let note = html! { "watched until " (Timestamp(ended_at)) };
        return visit_view::panel("on grid", note, None, components::empty(UNWATCHED));
    }

    let report = visit_view::report_buttons(history);

    let Some(live) = &shown.live else {
        let note = html! {
            span class="text-loss" { "not watched right now" }
            ", by " (watch.character_name)
            @if let Some(problem) = &shown.problem {
                ": " (problem)
            }
            // These visits are ended if the grid stays unwatched for too long.
            @if !history.there.is_empty() {
                ", " (visit_view::pilots(history, None)) " when last watched, at "
                (Timestamp(history.watched.until))
            }
        };
        return visit_view::panel("on grid", note, report.as_ref(), listed(shown, UNWATCHED));
    };

    let nobody = if history.asked.is_everything() {
        "Nobody."
    } else {
        "Nobody matches the filter."
    };
    let heading = format!("on grid: {}", visit_view::pilots(history, Some(live.count)));
    let note = html! {
        @if let Some(docked) = live.docked {
            (Number(docked)) " docked, "
        }
        span class="text-kill" { "watched" }
        " by " (watch.character_name) " since " (Timestamp(live.since))
    };
    visit_view::panel(&heading, note, report.as_ref(), listed(shown, nobody))
}

pub fn report_failed(app: &App, failed: &Failed) -> Html {
    frame::page(
        app,
        &failed.frame,
        html! {
            (components::section_head(failed.site, None, None))
            (components::empty(&failed.why))
        },
    )
}
