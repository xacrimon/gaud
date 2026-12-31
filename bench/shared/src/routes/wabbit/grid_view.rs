use super::filter_fields::Asked;
use super::filters::{Kind, Mistakes, Typed};
use super::frame::Frame;
use super::grid_list::{self, Watch};
use super::visit_view::{History, LIMIT, Make, Visit, Went};
use super::{addresses, reports};
use crate::data::{NOW, Rng, System, Universe};
use crate::{Page, View, Who, fmt};

/// A grid that is being watched right now.
pub struct Live {
    pub since: i64,
    /// The number of ships with a pilot.
    pub count: u64,
    /// The number of pilots docked in the structure. `None` if EVE doesn't tell us.
    pub docked: Option<u64>,
}

pub struct Grid {
    pub frame: Frame,
    pub watch: Watch,
    pub system: System,
    /// `None` if the grid isn't being watched right now.
    pub live: Option<Live>,
    /// Why it isn't being watched, if the character reported a reason.
    pub problem: Option<String>,
    pub history: History,
}

pub fn came_from(shown: &Grid, visit: &Visit) -> Option<String> {
    let name = here(shown, visit.came_from.as_deref()?);
    Some(format!("from {name}"))
}

pub fn went_to(shown: &Grid, visit: &Visit) -> Option<String> {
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
pub fn spot(shown: &Grid, visit: &Visit) -> Option<String> {
    let (distance, nearest) = visit.last_near.as_ref()?;
    Some(format!(
        "a spot {} from {}",
        fmt::distance(*distance),
        here(shown, nearest)
    ))
}

/// Strips the name of this system from the start of a name.
pub fn here<'a>(shown: &Grid, name: &'a str) -> &'a str {
    match name.strip_prefix(shown.system.name.as_str()) {
        Some(rest) => rest
            .strip_prefix(" - ")
            .or(rest.strip_prefix(' '))
            .unwrap_or(name),
        None => name,
    }
}

pub const UNWATCHED: &str = "We can't see who is there while the grid isn't being watched.";

/// What a report that couldn't be made shows instead.
pub struct Failed {
    pub frame: Frame,
    pub site: &'static str,
    pub why: String,
}

/// What the generator puts on the page of a grid.
pub struct Wanted {
    pub asked: Asked,
    /// Whether the order has ended.
    pub ended: bool,
    pub there: usize,
    pub visits: usize,
    pub more: bool,
    pub breaks: usize,
    pub watched: bool,
}

pub fn generate(universe: &Universe, rng: &mut Rng, wanted: Wanted) -> Grid {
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
pub fn filtered() -> Asked {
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
        View::Grid,
    ));

    let mut asked = filtered();
    asked.scrolled.period.since = fmt::local_input(NOW - 5 * 86_400);
    asked.scrolled.before = fmt::cursor(NOW - 93_000, 512_345);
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
        View::Grid,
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
        View::Grid,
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
        View::Grid,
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
        View::Grid,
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
        View::GridLive,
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
        View::ReportFailed,
    ));
}
