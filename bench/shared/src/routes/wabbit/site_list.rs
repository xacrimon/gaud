use super::addresses;
use super::filter_fields::Asked;
use super::filters::{Kind, Mistakes, Typed};
use super::frame::Frame;
use crate::data::{NOW, Named, Rng, System, Universe};
use crate::{Page, View, Who, fmt};

/// Changes per page.
pub const LIMIT: usize = 100;

// The ids of the elements that are kept up to date. The forms aren't among them, since that
// could interrupt someone filling them in.
pub const UP: &str = "sites-up";
pub const HEAD: &str = "sites-head";
pub const CHANGES: &str = "sites-changes";
pub const PRESENT: &str = "sites-present";
// This has the form that sends characters and the list of those that are present.
pub const CHARACTERS: &str = "sites-characters";

/// Where a character is docked. An NPC station has no name of its own.
pub struct Docked {
    pub name: Option<String>,
}

pub struct Location {
    pub system: System,
    pub docked: Option<Docked>,
}

/// The system a character is flying to and the jumps left.
pub struct Heading {
    pub end: String,
    pub left: u32,
    /// Whether it's going to Jita, where it buys a filament.
    pub to_jita: bool,
}

/// One of our characters that is in Pochven, or was ordered to go there.
pub struct Present {
    pub id: u64,
    pub name: String,
    /// `None` if it's offline.
    pub location: Option<Location>,
    pub has_order: bool,
    pub why_stuck: Option<String>,
    /// Only set if it has an order.
    pub heading: Option<Heading>,
}

pub struct Ours {
    pub present: Vec<Present>,
    /// The online characters that can be sent to a station in Pochven.
    pub idle: Vec<Named>,
}

/// A site that is up.
pub struct Up {
    pub system: System,
    pub site: String,
    /// When it was first seen, and whether we saw it appear.
    pub since: i64,
    pub since_known: bool,
}

pub struct SiteChange {
    pub system: System,
    pub site: String,
    /// Whether it appeared or disappeared.
    pub appeared: bool,
    pub at: i64,
    /// False if it happened while nobody was watching.
    pub seen: bool,
    /// How long the site was there, or `None` if it has only just appeared. This is a lower
    /// bound if `lasted_known` is false.
    pub lasted: Option<i64>,
    pub lasted_known: bool,
}

pub struct Shown {
    pub asked: Asked,
    /// The sites that are up. Only set on the first page, and if the period doesn't have an end.
    pub up: Option<Vec<Up>>,
    pub changes: Vec<SiteChange>,
    /// The value of `before` for the next page, or `None` if this is the last one.
    pub older: Option<String>,
    /// When we last got the sites from EVE, and whether that is recent.
    pub heard: Option<i64>,
    pub is_watched: bool,
    pub ours: Ours,
}

pub struct Sites {
    pub frame: Frame,
    pub shown: Shown,
}

/// Our characters after one of them couldn't be sent.
pub struct Refused {
    pub ours: Ours,
    pub problem: String,
}

pub fn place(location: &Location) -> &str {
    match &location.docked {
        None => "in space",
        Some(Docked { name: Some(name) }) => name,
        Some(Docked { name: None }) => "docked",
    }
}

pub const SITES: [&str; 9] = [
    "World Ark Assault Flashpoint",
    "Stellar Observation Post",
    "Observatory Flashpoint",
    "Torpid Sleeper Hive",
    "Stellar Fleet Deployment Site",
    "Incipient Drone Swarm",
    "Bioadaptive <Cladeship> Nursery",
    "Werpost Assembly & Staging",
    "Cladistic Cache",
];

/// Makes up our characters, of which `idle` can be sent.
pub fn ours(universe: &Universe, rng: &mut Rng, pochven: &[System], idle: usize) -> Ours {
    let mut present: Vec<Present> = (0..9)
        .map(|at| {
            let character = &universe.pilots[200 + at * 3].character;
            let has_order = at % 3 != 0;
            let system = if has_order && rng.chance(60) {
                universe.system(rng)
            } else {
                rng.pick(pochven).clone()
            };
            let docked = rng.chance(65).then(|| Docked {
                name: rng.chance(70).then(|| {
                    format!(
                        "{} VII - Moon {} - Veles Clade <Bioadaptive> Lab",
                        system.name,
                        rng.range(1, 9)
                    )
                }),
            });
            let stuck = has_order && rng.chance(25);
            Present {
                id: character.id,
                name: character.name.clone(),
                location: (at != 4).then_some(Location { system, docked }),
                has_order,
                why_stuck: stuck
                    .then(|| "can't afford a filament, which costs 2.4m ISK".to_owned()),
                heading: (has_order && !stuck && at != 7).then(|| {
                    let to_jita = rng.chance(50);
                    Heading {
                        end: if to_jita {
                            "Jita".to_owned()
                        } else {
                            rng.pick(pochven).name.clone()
                        },
                        left: rng.range(0, 3) as u32 * rng.range(1, 14) as u32,
                        to_jita,
                    }
                }),
            }
        })
        .collect();
    present.sort_by(|one, other| one.name.cmp(&other.name));

    Ours {
        present,
        idle: (0..idle)
            .map(|at| universe.pilots[300 + at * 5].character.clone())
            .collect(),
    }
}

/// Makes up the changes of a page whose newest one happened at `newest`.
pub fn site_changes(
    rng: &mut Rng,
    pochven: &[System],
    newest: i64,
    limit: usize,
) -> Vec<SiteChange> {
    let mut at = newest;

    (0..limit)
        .map(|_| {
            at -= rng.range(1, 900) as i64;
            let appeared = rng.chance(50);
            let seen = !rng.chance(10);
            SiteChange {
                system: rng.pick(pochven).clone(),
                site: (*rng.pick(&SITES)).to_owned(),
                appeared,
                at,
                seen,
                lasted: (!appeared && !rng.chance(5)).then(|| rng.range(30, 40_000) as i64),
                lasted_known: seen && rng.chance(80),
            }
        })
        .collect()
}

pub fn sites_up(rng: &mut Rng, pochven: &[System], count: usize) -> Vec<Up> {
    (0..count)
        .map(|_| Up {
            system: rng.pick(pochven).clone(),
            site: (*rng.pick(&SITES)).to_owned(),
            since: NOW - rng.range(20, 30_000) as i64,
            since_known: rng.chance(85),
        })
        .collect()
}

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let rng = &mut Rng::new(203);
    let pochven = &universe.systems[40..67];
    let route = "/wabbit/sites";
    let frame = || Frame::new("Sites", addresses::SITES);

    let changes = site_changes(rng, pochven, NOW - 200, LIMIT);
    let first = Shown {
        asked: Asked::default(),
        up: Some(sites_up(rng, pochven, 42)),
        older: changes
            .last()
            .map(|last| fmt::cursor(last.at, rng.range(1, 400_000))),
        changes,
        heard: Some(NOW - 140),
        is_watched: true,
        ours: ours(universe, rng, pochven, 14),
    };
    pages.push(Page::new(
        "wabbit_sites",
        route,
        Who::User,
        Sites {
            frame: frame(),
            shown: first,
        },
        View::Sites,
    ));

    let mut asked = Asked {
        typed: Typed {
            kinds: vec![Kind::SiteAppeared],
            sites: "World Ark Assault Flashpoint, Stellar Observation Post".to_owned(),
            ..Typed::default()
        },
        ..Asked::default()
    };
    asked.scrolled.period.since = fmt::local_input(NOW - 14 * 86_400);
    asked.scrolled.before = fmt::cursor(NOW - 200_000, rng.range(1, 400_000));
    let later = Shown {
        asked,
        up: None,
        changes: site_changes(rng, pochven, NOW - 200_000, 58),
        older: None,
        heard: Some(NOW - 95),
        is_watched: true,
        ours: ours(universe, rng, pochven, 0),
    };
    let later = Sites {
        frame: frame(),
        shown: later,
    };
    pages.push(Page::new(
        "wabbit_sites_filtered_page_2",
        route,
        Who::User,
        later,
        View::Sites,
    ));

    let mut asked = Asked {
        mistakes: Mistakes(vec![(
            "places",
            "No system or region is named \"Kino <3\".".to_owned(),
        )]),
        ..Asked::default()
    };
    asked.typed.places = "Kino <3".to_owned();
    let mistaken = Shown {
        asked,
        up: None,
        changes: Vec::new(),
        older: None,
        heard: Some(NOW - 310),
        is_watched: true,
        ours: ours(universe, rng, pochven, 3),
    };
    let mistaken = Sites {
        frame: frame(),
        shown: mistaken,
    };
    pages.push(Page::new(
        "wabbit_sites_with_mistakes",
        route,
        Who::User,
        mistaken,
        View::Sites,
    ));

    // Nobody is watching here, which is said above the sites that are up.
    let changes = site_changes(rng, pochven, NOW - 5400, LIMIT);
    let unwatched = Shown {
        asked: Asked::default(),
        up: Some(sites_up(rng, pochven, 37)),
        older: changes
            .last()
            .map(|last| fmt::cursor(last.at, rng.range(1, 400_000))),
        changes,
        heard: Some(NOW - 5400),
        is_watched: false,
        ours: ours(universe, rng, pochven, 9),
    };
    let unwatched = Sites {
        frame: frame(),
        shown: unwatched,
    };
    pages.push(Page::new(
        "wabbit_sites_live",
        "/_/wabbit/sites/live",
        Who::User,
        unwatched,
        View::SitesLive,
    ));

    let refused = Refused {
        ours: ours(universe, rng, pochven, 11),
        problem: "Orla D'Amari isn't online anymore.".to_owned(),
    };
    pages.push(Page::new(
        "wabbit_sites_travel_refused",
        "POST /wabbit/sites/travel",
        Who::User,
        refused,
        View::SitesTravel,
    ));
}
