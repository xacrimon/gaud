//! The page of a structure's grid, with who is on it now and past visits.

use super::filter_fields::Asked;
use super::filters::{Kind, Mistakes, Source, Typed};
use super::frame::Frame;
use super::grid_list::{self, Watch};
use super::visit_view::{self, History, LIMIT, Make, Row, Visit, Went};
use super::{addresses, frame, reports};
use crate::components;
use crate::data::{NOW, Rng, System, Universe};
use crate::{App, Page, Who, fmt};
use gaud::{Html, component, html};

/// A grid that is being watched right now.
struct Live {
    since: i64,
    /// The number of ships with a pilot.
    count: u64,
    /// The number of pilots docked in the structure. `None` if EVE doesn't tell us.
    docked: Option<u64>,
}

pub struct Grid {
    frame: Frame,
    watch: Watch,
    system: System,
    /// `None` if the grid isn't being watched right now.
    live: Option<Live>,
    /// Why it isn't being watched, if the character reported a reason.
    problem: Option<String>,
    history: History,
}

fn show<'a>(cx: &'a App, shown: &'a Grid) -> Html<'a> {
    html!(cx, @frame::page(&shown.frame) { @render(shown) })
}

/// Renders the partials of the stream that keeps the first page of a grid up to date.
fn news<'a>(cx: &'a App, shown: &'a Grid) -> Html<'a> {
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

fn came_from(shown: &Grid, visit: &Visit) -> Option<String> {
    let name = here(shown, visit.came_from.as_deref()?);
    Some(format!("from {name}"))
}

fn went_to(shown: &Grid, visit: &Visit) -> Option<String> {
    let name = visit.went_to.as_deref().map(|name| here(shown, name));

    match visit.went {
        Some(Went::Docked) => name.map(|name| format!("in {name}")),
        Some(Went::TookGate) => name.map(|name| format!("at {name}")),
        Some(Went::Warped) => {
            let place = name.map(str::to_owned).or_else(|| spot(shown, visit))?;
            Some(format!("to {place}"))
        }
        Some(Went::Jumped | Went::JumpedCovertly) => name.map(str::to_owned),
        _ => name.map(|name| format!("to {name}")),
    }
}

/// Describes a point in empty space by the nearest celestial.
fn spot(shown: &Grid, visit: &Visit) -> Option<String> {
    let (distance, nearest) = visit.last_near.as_ref()?;
    Some(format!(
        "a spot {} from {}",
        fmt::distance(*distance),
        here(shown, nearest)
    ))
}

/// Strips the name of this system from the start of a name.
fn here<'a>(shown: &Grid, name: &'a str) -> &'a str {
    match name.strip_prefix(shown.system.name.as_str()) {
        Some(rest) => rest
            .strip_prefix(" - ")
            .or(rest.strip_prefix(' '))
            .unwrap_or(name),
        None => name,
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
        @components::section_head_with(
            &watch.name,
            Some(html!(cx,
                @frame::system(system, None, None)
                @frame::elsewhere(system.id, &[("local", addresses::local(system.id))])
            )),
            None,
        )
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

const UNWATCHED: &str = "We can't see who is there while the grid isn't being watched.";

#[component]
fn on_grid(cx: &App, shown: &Grid) -> Html {
    let (watch, history) = (&shown.watch, &shown.history);

    if let Some(ended_at) = watch.ended_at {
        return html!(cx,
            @visit_view::panel("on grid", html!(cx, "watched until " (fmt::timestamp(ended_at))), None) {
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
            @visit_view::panel("on grid", note.by_ref(), report.as_ref().map(Html::by_ref)) {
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
            note.by_ref(),
            report.as_ref().map(Html::by_ref),
        ) {
            @listed(shown, nobody)
        }
    )
}

/// What a report that couldn't be made shows instead.
pub struct Failed {
    frame: Frame,
    site: &'static str,
    why: String,
}

fn report_failed<'a>(cx: &'a App, failed: &'a Failed) -> Html<'a> {
    html!(cx,
        @frame::page(&failed.frame) {
            @components::section_head(failed.site, None, None)
            @components::empty(&failed.why)
        }
    )
}

/// What the generator puts on the page of a grid.
struct Wanted {
    asked: Asked,
    /// Whether the order has ended.
    ended: bool,
    there: usize,
    visits: usize,
    more: bool,
    breaks: usize,
    watched: bool,
}

fn generate(universe: &Universe, rng: &mut Rng, wanted: Wanted) -> Grid {
    let system = universe.system(rng);
    let by = universe.pilots[rng.index(universe.pilots.len())]
        .character
        .name
        .clone();
    let structure_id = grid_list::structure_id(rng);
    let name = grid_list::structure_name(rng, &system.name);
    let path = addresses::grid(structure_id);
    let everything = wanted.asked.is_everything();
    let make = Make {
        grid: true,
        there: wanted.there,
        visits: wanted.visits,
        more: wanted.more,
        breaks: wanted.breaks,
        watched: wanted.watched,
    };
    let history = History::generate(universe, rng, path.clone(), wanted.asked, make);

    Grid {
        frame: Frame::new(name.clone(), path),
        watch: Watch {
            character_name: by,
            structure_id,
            name,
            ended_at: wanted
                .ended
                .then(|| NOW - rng.range(3600, 40 * 86_400) as i64),
        },
        live: wanted.watched.then(|| Live {
            since: NOW - rng.range(600, 5 * 86_400) as i64,
            // With a filter, only some of the ships are listed.
            count: wanted.there as u64 + if everything { 0 } else { rng.range(3, 30) },
            docked: (!rng.chance(25)).then(|| rng.range(0, 60)),
        }),
        problem: (!wanted.watched && !wanted.ended)
            .then(|| "EVE stopped sending the grid".to_owned()),
        system,
        history,
    }
}

/// Makes up a filter like one a user would type on the page of a grid.
fn filtered() -> Asked {
    Asked {
        typed: Typed {
            kinds: vec![Kind::JumpedIn, Kind::JumpedOut, Kind::Undocked],
            ships: "capital, black ops, Paragon".to_owned(),
            alliances: "Cobalt Federation, Jade <Pact>".to_owned(),
            ..Typed::default()
        },
        ..Asked::default()
    }
}

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let rng = &mut Rng::new(310);
    let route = "/wabbit/grids/{id}";
    let mut grid = |wanted| generate(universe, rng, wanted);

    pages.push(Page::new(
        "wabbit_grid",
        route,
        Who::User,
        grid(Wanted {
            asked: Asked::default(),
            ended: false,
            there: 17,
            visits: LIMIT,
            more: true,
            breaks: 2,
            watched: true,
        }),
        show,
    ));

    let mut asked = filtered();
    asked.scrolled.period.since = fmt::local_input(NOW - 5 * 86_400);
    asked.scrolled.before = visit_view::cursor(NOW - 93_000, 512_345);
    pages.push(Page::new(
        "wabbit_grid_filtered_page_2",
        route,
        Who::User,
        grid(Wanted {
            asked,
            ended: false,
            there: 0,
            visits: LIMIT,
            more: true,
            breaks: 0,
            watched: true,
        }),
        show,
    ));

    pages.push(Page::new(
        "wabbit_grid_unwatched",
        route,
        Who::User,
        grid(Wanted {
            asked: Asked::default(),
            ended: false,
            there: 6,
            visits: 14,
            more: false,
            breaks: 1,
            watched: false,
        }),
        show,
    ));

    pages.push(Page::new(
        "wabbit_grid_ended",
        route,
        Who::User,
        grid(Wanted {
            asked: Asked::default(),
            ended: true,
            there: 0,
            visits: 31,
            more: false,
            breaks: 0,
            watched: false,
        }),
        show,
    ));

    // Nothing is listed if the filter has mistakes, and the status is 422.
    let mut asked = filtered();
    asked.typed.ships = "captial, black ops".to_owned();
    asked.mistakes = Mistakes(vec![(
        "ships",
        "There is no ship or group named \"captial\".".to_owned(),
    )]);
    pages.push(Page::new(
        "wabbit_grid_filter_mistake",
        route,
        Who::User,
        grid(Wanted {
            asked,
            ended: false,
            there: 0,
            visits: 0,
            more: false,
            breaks: 0,
            watched: true,
        }),
        show,
    ));

    pages.push(Page::new(
        "wabbit_grid_live",
        "/_/wabbit/grids/{id}/live",
        Who::User,
        grid(Wanted {
            asked: Asked::default(),
            ended: false,
            there: 9,
            visits: LIMIT,
            more: true,
            breaks: 1,
            watched: true,
        }),
        news,
    ));

    let site = reports::SITES[1];
    pages.push(Page::new(
        "wabbit_grid_report_failed",
        "POST /wabbit/grids/{id}/report",
        Who::User,
        Failed {
            frame: Frame::new(
                site,
                format!("{}/report", addresses::grid(grid_list::structure_id(rng))),
            ),
            site,
            why: format!("{site} could not create the report. Try again shortly."),
        },
        report_failed,
    ));
}
