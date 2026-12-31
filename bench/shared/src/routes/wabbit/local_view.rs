use super::addresses;
use super::filter_fields::Asked;
use super::filters::{Kind, Typed};
use super::frame::Frame;
use super::grid_list::{self, Watch};
use super::visit_view::{self, History, LIMIT, Make, Visit};
use crate::data::{NOW, Rng, System, Universe};
use crate::{Page, View, Who, fmt};
use std::cmp::Reverse;

/// A system where we currently know who is there.
pub struct Live {
    pub since: i64,
    pub count: u64,
}

pub struct Local {
    pub frame: Frame,
    pub system: System,
    /// `None` if the system isn't being watched.
    pub live: Option<Live>,
    /// The names of our characters in the system.
    pub by: Vec<String>,
    pub history: History,
    /// The grids being watched in the system.
    pub watches: Vec<Watch>,
}

/// The alliance of a pilot, or their corporation if it isn't in one.
///
/// Pilots whose corporation is unknown also share a group.
#[derive(PartialEq)]
pub struct Group<'a> {
    /// `None` if the corporation is unknown.
    pub href: Option<String>,
    pub name: &'a str,
    pub militia: Option<&'a str>,
}

impl<'a> Group<'a> {
    pub fn of(visit: &'a Visit) -> Self {
        let militia = visit.militia.as_deref();

        let Some(group) = visit_view::group(&visit.pilot) else {
            return Group {
                href: None,
                name: "unknown corporation",
                militia,
            };
        };

        let kind = if visit.pilot.alliance.is_none() {
            "corporation"
        } else {
            "alliance"
        };
        Group {
            href: Some(format!("/{kind}/{}", group.id)),
            name: &group.name,
            militia,
        }
    }
}

/// Formats when a pilot arrived, including the date unless they left on the same day.
pub fn time(visit: &Visit) -> String {
    let day = |at: i64| at.div_euclid(86_400);

    match visit.left_at {
        Some(left_at) if day(left_at) == day(visit.arrived_at) => {
            fmt::time_of_day(visit.arrived_at).to_string()
        }
        _ => fmt::timestamp(visit.arrived_at).to_string(),
    }
}

/// What the generator puts on the page of a system.
pub struct Wanted {
    pub asked: Asked,
    /// How many of our characters are in the system.
    pub by: usize,
    /// Whether EVE lists the pilots in the system.
    pub listed: bool,
    pub there: usize,
    pub visits: usize,
    pub more: bool,
    pub breaks: usize,
}

pub fn generate(universe: &Universe, rng: &mut Rng, wanted: Wanted) -> Local {
    let system = universe.system(rng);
    let path = addresses::local(system.id);
    let watched = wanted.by > 0 && wanted.listed;
    let everything = wanted.asked.is_everything();
    let by: Vec<String> = (0..wanted.by)
        .map(|_| {
            universe.pilots[rng.index(universe.pilots.len())]
                .character
                .name
                .clone()
        })
        .collect();
    let watches = (0..rng.range(0, 3).min(wanted.by as u64))
        .map(|at| Watch {
            character_name: by[at as usize].clone(),
            structure_id: grid_list::structure_id(rng),
            name: grid_list::structure_name(rng, &system.name),
            ended_at: None,
        })
        .collect();
    let make = Make {
        grid: false,
        there: wanted.there,
        visits: wanted.visits,
        more: wanted.more,
        breaks: wanted.breaks,
        watched,
    };

    Local {
        frame: Frame::new(format!("Local, {}", system.name), path.clone()),
        live: watched.then(|| Live {
            since: NOW - rng.range(600, 2 * 86_400) as i64,
            // With a filter, only some of the pilots are listed.
            count: wanted.there as u64 + if everything { 0 } else { rng.range(5, 80) },
        }),
        by,
        history: History::generate(universe, rng, path, wanted.asked, make),
        watches,
        system,
    }
}

/// Makes up a filter like one a user would type on the page of a system.
pub fn filtered() -> Asked {
    Asked {
        typed: Typed {
            kinds: vec![Kind::EnteredSystem],
            alliances: "Cobalt Federation, Jade <Pact>".to_owned(),
            corporations: "Quiet Mining & Salvage".to_owned(),
            ..Typed::default()
        },
        ..Asked::default()
    }
}

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let rng = &mut Rng::new(330);
    let route = "/wabbit/local/{id}";
    let mut local = |wanted| generate(universe, rng, wanted);

    pages.push(Page::new(
        "wabbit_local_system",
        route,
        Who::User,
        local(Wanted {
            asked: Asked::default(),
            by: 2,
            listed: true,
            there: 46,
            visits: LIMIT,
            more: true,
            breaks: 2,
        }),
        View::Local,
    ));

    let mut asked = filtered();
    asked.scrolled.period.until = fmt::local_input(NOW - 3600);
    asked.scrolled.before = fmt::cursor(NOW - 93_000, 498_112);
    pages.push(Page::new(
        "wabbit_local_system_filtered_page_2",
        route,
        Who::User,
        local(Wanted {
            asked,
            by: 1,
            listed: true,
            there: 0,
            visits: LIMIT,
            more: false,
            breaks: 0,
        }),
        View::Local,
    ));

    pages.push(Page::new(
        "wabbit_local_system_filtered",
        route,
        Who::User,
        local(Wanted {
            asked: filtered(),
            by: 1,
            listed: true,
            there: 0,
            visits: 0,
            more: false,
            breaks: 0,
        }),
        View::Local,
    ));

    pages.push(Page::new(
        "wabbit_local_system_hidden",
        route,
        Who::User,
        local(Wanted {
            asked: Asked::default(),
            by: 3,
            listed: false,
            there: 0,
            visits: 22,
            more: false,
            breaks: 1,
        }),
        View::Local,
    ));

    pages.push(Page::new(
        "wabbit_local_system_unwatched",
        route,
        Who::User,
        local(Wanted {
            asked: Asked::default(),
            by: 0,
            listed: true,
            there: 13,
            visits: 34,
            more: false,
            breaks: 3,
        }),
        View::Local,
    ));

    pages.push(Page::new(
        "wabbit_local_system_live",
        "/_/wabbit/local/{id}/live",
        Who::User,
        local(Wanted {
            asked: Asked::default(),
            by: 1,
            listed: true,
            there: 21,
            visits: LIMIT,
            more: true,
            breaks: 0,
        }),
        View::LocalLive,
    ));
}

/// The pilots of a group.
pub type Members<'a> = (Group<'a>, Vec<&'a Visit>);

/// Sorts pilots into groups with the largest one first, and returns those who are the only
/// one of their group apart from the others.
///
/// The latest arrivals come first within each group.
pub fn by_group(there: &[Visit]) -> (Vec<Members<'_>>, Vec<&Visit>) {
    let mut groups: Vec<(Group<'_>, Vec<&Visit>)> = Vec::new();

    for visit in there {
        let group = Group::of(visit);
        match groups.iter_mut().find(|(found, _)| *found == group) {
            Some((_, visits)) => visits.push(visit),
            None => groups.push((group, vec![visit])),
        }
    }

    let (mut several, alone): (Vec<_>, Vec<_>) =
        groups.into_iter().partition(|(_, visits)| visits.len() > 1);
    several.sort_by_key(|(group, visits)| (Reverse(visits.len()), group.name));
    let alone: Vec<&Visit> = alone.into_iter().map(|(_, visits)| visits[0]).collect();

    (several, alone)
}
