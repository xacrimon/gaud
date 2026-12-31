use super::addresses;
use super::frame::Frame;
use crate::data::{NOW, Rng, Universe};
use crate::{Page, View, Who};

pub const MAX_STRUCTURE: u32 = 500;

pub const ID: &str = "wabbit-grids";
// The ids of the elements that are kept up to date.
pub const WATCHED: &str = "wabbit-grids-watched";
pub const IDLE: &str = "wabbit-grids-idle";
pub const BEFORE: &str = "wabbit-grids-before";

/// An order for a character to watch the grid of a structure.
pub struct Watch {
    pub character_name: String,
    pub structure_id: u64,
    /// The name of the structure, or `#id` if it isn't known.
    pub name: String,
    /// `None` while the order is active.
    pub ended_at: Option<i64>,
}

/// The structure a character is docked in.
pub struct Docked {
    pub name: Option<String>,
}

pub struct Location {
    /// The name of the system.
    pub system: String,
    /// `None` if the character is in space.
    pub docked: Option<Docked>,
}

/// One of our characters that is online.
pub struct Character {
    pub id: u64,
    pub name: String,
    /// `None` until EVE has told us.
    pub location: Option<Location>,
}

/// How far a character is with an order that it isn't watching for yet.
pub enum Progress {
    /// Why it gave up.
    Stuck(String),
    /// It is in the structure. This has why it lost the grid, if it reported a reason.
    There(Option<String>),
    NoRoute,
    /// The number of jumps left.
    OnTheWay(u64),
}

/// An active order with what is known about it.
pub struct Ongoing {
    pub watch: Watch,
    /// The number of ships on the grid, or `None` if it isn't being watched right now.
    pub live: Option<u64>,
    /// `None` if the character isn't online.
    pub character: Option<Character>,
    pub progress: Progress,
}

pub struct Grids {
    pub frame: Frame,
    /// The reason an order couldn't be made.
    pub problem: Option<String>,
    pub watched: Vec<Ongoing>,
    /// Online characters without an order.
    pub idle: Vec<Character>,
    pub ended: Vec<Watch>,
}

pub fn place(character: &Character) -> String {
    let Some(location) = &character.location else {
        return "somewhere".to_owned();
    };

    match &location.docked {
        Some(Docked { name: Some(name) }) => format!("in {name}"),
        Some(_) => format!("docked in {}", location.system),
        None => format!("in space in {}", location.system),
    }
}

pub const STRUCTURES: &[&str] = &[
    "Fort Knocks",
    "The Quiet <Harbor>",
    "Mothership Bellicose",
    "Trade & Tether",
    "Ashgrove \"Home\" Citadel",
    "Dunmere Refinery",
    "Gate Watch 7",
    "Halloran's Rest",
    "Deep Reach Forward Base",
    "Pemberton Yards",
];

/// Makes up the id of a structure.
pub fn structure_id(rng: &mut Rng) -> u64 {
    rng.range(1_030_000_000_000, 1_050_000_000_000)
}

/// Makes up the name of a structure in `system`, which starts with the name of the system.
pub fn structure_name(rng: &mut Rng, system: &str) -> String {
    format!("{system} - {}", rng.pick(STRUCTURES))
}

pub fn made_character(universe: &Universe, rng: &mut Rng) -> Character {
    let pilot = &universe.pilots[rng.index(universe.pilots.len())];
    let location = (!rng.chance(10)).then(|| {
        let system = universe.system(rng).name;
        Location {
            docked: (!rng.chance(25)).then(|| Docked {
                name: (!rng.chance(20)).then(|| structure_name(rng, &system)),
            }),
            system,
        }
    });

    Character {
        id: pilot.character.id,
        name: pilot.character.name.clone(),
        location,
    }
}

pub fn made_watch(universe: &Universe, rng: &mut Rng, by: &str, ended: bool) -> Watch {
    let structure_id = structure_id(rng);
    let system = universe.system(rng).name;

    Watch {
        character_name: by.to_owned(),
        structure_id,
        name: match rng.chance(8) {
            true => format!("#{structure_id}"),
            false => structure_name(rng, &system),
        },
        ended_at: ended.then(|| NOW - rng.range(600, 90 * 86_400) as i64),
    }
}

pub fn generate(
    universe: &Universe,
    rng: &mut Rng,
    watched: usize,
    idle: usize,
    ended: usize,
) -> Grids {
    let watched = (0..watched)
        .map(|at| {
            let character = made_character(universe, rng);
            let watch = made_watch(universe, rng, &character.name, false);
            // Most grids are being watched. The others each have a reason why not.
            let live = (at % 3 != 2).then(|| rng.range(0, 40));
            let progress = match rng.range(0, 6) {
                0 => Progress::Stuck("the route goes through a system it was killed in".to_owned()),
                1 => Progress::There(Some("EVE stopped sending the grid".to_owned())),
                2 => Progress::There(None),
                3 => Progress::NoRoute,
                _ => Progress::OnTheWay(rng.range(1, 30)),
            };
            Ongoing {
                watch,
                live,
                character: (live.is_some() || !rng.chance(20)).then_some(character),
                progress,
            }
        })
        .collect();
    let mut ended: Vec<Watch> = (0..ended)
        .map(|_| {
            let by = &universe.pilots[rng.index(universe.pilots.len())]
                .character
                .name;
            made_watch(universe, rng, by, true)
        })
        .collect();
    ended.sort_by(|a, b| a.name.cmp(&b.name));

    Grids {
        frame: Frame::new("Grids", addresses::GRIDS),
        problem: None,
        watched,
        idle: (0..idle).map(|_| made_character(universe, rng)).collect(),
        ended,
    }
}

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let rng = &mut Rng::new(300);

    pages.push(Page::new(
        "wabbit_grids",
        "/wabbit/grids",
        Who::User,
        generate(universe, rng, 9, 6, 24),
        View::Grids,
    ));
    pages.push(Page::new(
        "wabbit_grids_empty",
        "/wabbit/grids",
        Who::User,
        generate(universe, rng, 0, 0, 0),
        View::Grids,
    ));
    pages.push(Page::new(
        "wabbit_grids_live",
        "/_/wabbit/grids/live",
        Who::User,
        generate(universe, rng, 5, 3, 12),
        View::GridsLive,
    ));
    let mut refused = generate(universe, rng, 4, 5, 8);
    refused.problem = Some("No structure id found in that.".to_owned());
    pages.push(Page::new(
        "wabbit_grids_travel_refused",
        "POST /wabbit/grids/travel",
        Who::User,
        refused,
        View::GridsOrdered,
    ));
}
