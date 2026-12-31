//! The page of a structure's grid, with who is on it now and past visits.

use super::filters::Source;
use super::visit_view::{self, Row, Visit};
use super::{addresses, frame};
use crate::components;
use crate::{App, fmt};
use gaud::{Html, component, html};
pub use shared::routes::wabbit::grid_view::*;

pub fn show<'a>(cx: &'a App, shown: &'a Grid) -> Html<'a> {
    html!(cx, @frame::page(&shown.frame) { @render(shown) })
}

/// Renders the partials of the stream that keeps the first page of a grid up to date.
pub fn news<'a>(cx: &'a App, shown: &'a Grid) -> Html<'a> {
    let history = &shown.history;
    visit_view::news(
        cx,
        history,
        on_grid(cx, shown),
        rows(cx, shown, &history.visits),
    )
}

/// Describes a visit to the grid.
fn row<'a>(cx: &'a App, shown: &'a Grid, visit: &'a Visit) -> Row<'a> {
    let group = visit_view::group(&visit.pilot);
    // Visits to a grid always have a ship, so this is only `None` in theory.
    let ship = visit.ship.as_ref();
    let about = html!(cx,
        @if let Some(ship) = ship {
            span class="text-ink" { (ship.name) }
        }
        @if ship.is_some() && group.is_some() { ", " }
        @if let Some(group) = group { (group.name) }
    );

    Row {
        visit,
        about,
        came: came_from(shown, visit),
        went: went_to(shown, visit),
    }
}

#[component]
fn render(cx: &App, shown: &Grid) -> Html {
    let (watch, system, history) = (&shown.watch, &shown.system, &shown.history);
    let visits = visit_view::render(
        cx,
        history,
        on_grid(cx, shown),
        rows(cx, shown, &history.visits),
        Source::Grid,
        // Nothing changes on a grid once its order has ended.
        watch.ended_at.is_none(),
    );

    html!(cx,
        @components::section_head(&watch.name) {
            @components::note {
                @frame::system(system, None, None)
                @frame::elsewhere(system.id, &[("local", addresses::local(system.id))])
            }
        }
        (visits)
    )
}

fn rows<'a>(cx: &'a App, shown: &'a Grid, visits: &'a [Visit]) -> Vec<Row<'a>> {
    visits.iter().map(|visit| row(cx, shown, visit)).collect()
}

/// Renders the ships on the grid, or `nobody` if there are none.
#[component]
fn listed(cx: &App, shown: &Grid, nobody: &str) -> Html {
    let history = &shown.history;
    let rows = rows(cx, shown, &history.there);

    html!(cx,
        @if rows.is_empty() {
            @components::empty(nobody)
        } @else {
            @visit_view::visit_table(&rows, &[], &history.watched, history.at)
        }
    )
}

#[component]
fn on_grid(cx: &App, shown: &Grid) -> Html {
    let (watch, history) = (&shown.watch, &shown.history);

    if let Some(ended_at) = watch.ended_at {
        return html!(cx,
            @visit_view::panel("on grid", &html!(cx, "watched until " (fmt::timestamp(ended_at))), None) {
                @components::empty(UNWATCHED)
            }
        );
    }

    let report = visit_view::report_buttons(cx, history);

    let Some(live) = &shown.live else {
        let note = html!(cx,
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
        );
        return html!(cx,
            @visit_view::panel("on grid", &note, report.as_ref()) {
                @listed(shown, UNWATCHED)
            }
        );
    };

    let nobody = if history.asked.is_everything() {
        "Nobody."
    } else {
        "Nobody matches the filter."
    };
    let note = html!(cx,
        @if let Some(docked) = live.docked {
            (fmt::number(docked)) " docked, "
        }
        span class="text-kill" { "watched" }
        " by " (watch.character_name) " since " (fmt::timestamp(live.since))
    );
    html!(cx,
        @visit_view::panel(
            &format!("on grid: {}", visit_view::pilots(history, Some(live.count))),
            &note,
            report.as_ref(),
        ) {
            @listed(shown, nobody)
        }
    )
}

pub fn report_failed<'a>(cx: &'a App, failed: &'a Failed) -> Html<'a> {
    html!(cx,
        @frame::page(&failed.frame) {
            @components::section_head(failed.site) {}
            @components::empty(&failed.why)
        }
    )
}
