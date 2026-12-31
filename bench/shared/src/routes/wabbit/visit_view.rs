use super::filter_fields::Asked;
use crate::data::{NOW, Named, Rng, Universe};
use crate::fmt;

/// Visits per page.
pub const LIMIT: usize = 50;

// The ids of the elements that are kept up to date. The filter form isn't one of them, since
// that could interrupt someone typing in it.
pub const THERE: &str = "there";
pub const HEAD: &str = "visits-head";
pub const VISITS: &str = "visits";
pub const HEADINGS: [&str; 5] = ["time", "pilot", "came", "stayed", "went"];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Came {
    Undocked,
    Warped,
    Jumped,
    JumpedCovertly,
    /// A pilot got into a ship that was already there.
    Boarded,
    Decloaked,
    Appeared,
    /// Entered a system.
    Entered,
    /// Already there when watching started.
    WasThere,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Went {
    Docked,
    Warped,
    Jumped,
    JumpedCovertly,
    TookGate,
    Cloaked,
    Destroyed,
    /// The pilot got out and left the ship behind.
    LeftShip,
    Disappeared,
    /// Left a system.
    Left,
    /// Gone when watching resumed.
    WasGone,
    /// Still there when watching stopped.
    Unwatched,
}

/// How a pilot came or went.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum How {
    Came(Came),
    Went(Went),
}

impl How {
    /// Describes it, such as `warped in`.
    pub fn words(self) -> &'static str {
        match self {
            How::Came(Came::Undocked) => "undocked",
            How::Came(Came::Warped) => "warped in",
            How::Came(Came::Jumped) => "jumped in",
            How::Came(Came::JumpedCovertly) => "jumped in covertly",
            How::Came(Came::Boarded) => "boarded",
            How::Came(Came::Decloaked) => "decloaked",
            How::Came(Came::Appeared) => "appeared",
            How::Came(Came::Entered) => "entered",
            How::Came(Came::WasThere) => "was there",
            How::Went(Went::Docked) => "docked",
            How::Went(Went::Warped) => "warped off",
            How::Went(Went::Jumped) => "jumped out",
            How::Went(Went::JumpedCovertly) => "jumped out covertly",
            How::Went(Went::TookGate) => "took a gate",
            How::Went(Went::Cloaked) => "cloaked",
            How::Went(Went::Destroyed) => "was destroyed",
            How::Went(Went::LeftShip) => "got out of",
            How::Went(Went::Disappeared) => "disappeared",
            How::Went(Went::Left) => "left",
            How::Went(Went::WasGone) => "was gone",
            How::Went(Went::Unwatched) => "was no longer watched",
        }
    }

    /// Returns the words that are followed by the system a ship jumped to.
    pub fn jumped_to(self) -> Option<&'static str> {
        match self {
            How::Went(Went::Jumped) => Some("jumped to"),
            How::Went(Went::JumpedCovertly) => Some("jumped covertly to"),
            _ => None,
        }
    }

    /// Checks whether the ship is the object of the verb, as in `boarded the ship`.
    pub fn is_to_ship(self) -> bool {
        matches!(self, How::Came(Came::Boarded) | How::Went(Went::LeftShip))
    }

    /// Checks whether nobody saw it happen.
    pub fn is_unseen(self) -> bool {
        matches!(
            self,
            How::Came(Came::WasThere) | How::Went(Went::WasGone | Went::Unwatched)
        )
    }

    /// Checks whether it's shown in the accent colour.
    pub fn is_jump(self) -> bool {
        matches!(
            self,
            How::Came(Came::Jumped | Came::JumpedCovertly)
                | How::Went(Went::Jumped | Went::JumpedCovertly)
        )
    }
}

pub struct Pilot {
    /// The name is `#id` until it has been fetched.
    pub character: Named,
    /// `None` if EVE didn't say.
    pub corporation: Option<Named>,
    pub corporation_ticker: Option<String>,
    pub alliance: Option<Named>,
}

pub struct Visit {
    pub id: u64,
    pub pilot: Pilot,
    /// The name of the faction the pilot fights for. Only known from local chat.
    pub militia: Option<String>,
    /// `None` if the place is a system.
    pub ship: Option<Named>,
    pub arrived_at: i64,
    pub came: Came,
    /// The name of where they came from.
    pub came_from: Option<String>,
    // These are `None` while the visit is open.
    pub left_at: Option<i64>,
    pub went: Option<Went>,
    /// The name of where they went to.
    pub went_to: Option<String>,
    /// The celestial nearest to where the ship was last seen, and the distance to it in metres.
    pub last_near: Option<(f64, String)>,
}

/// A time when nobody was watching a place.
pub struct Break {
    pub started_at: i64,
    pub ended_at: i64,
}

/// When a place was last watched, which tells us how long open visits have lasted.
pub struct Watched {
    /// The current time if it is being watched now.
    pub until: i64,
    /// Whether it is being watched now.
    pub now: bool,
}

impl Watched {
    /// Returns how long a visit lasted, and whether that's known. If we didn't see it start
    /// or end, it lasted for at least that long.
    pub fn stay(&self, visit: &Visit) -> (i64, bool) {
        let length = visit.left_at.unwrap_or(self.until) - visit.arrived_at;
        // We must have seen the arrival, and either the departure or that they are still there.
        let known = visit.came != Came::WasThere
            && match visit.went {
                None => self.now,
                Some(went) => !How::Went(went).is_unseen(),
            };
        (length, known)
    }
}

/// A page of past visits to a place, and who is there now.
pub struct History {
    /// The path of the page.
    pub path: String,
    pub asked: Asked,
    /// The open visits that match the filter. Only set on the first page.
    pub there: Vec<Visit>,
    pub visits: Vec<Visit>,
    /// The value of `before` for the next page, or `None` if this is the last one.
    pub older: Option<String>,
    /// The times when nobody was watching. Empty if there is a filter.
    pub breaks: Vec<Break>,
    pub watched: Watched,
    pub at: i64,
}

impl History {
    pub fn is_first(&self) -> bool {
        self.asked.scrolled.before.is_empty()
    }

    /// Returns the URL of the stream that keeps the first page up to date.
    pub fn live_link(&self) -> String {
        self.asked.link(&format!("/_{}/live", self.path), &[])
    }

    /// Returns the URL of the first page, with the fields in `other` replaced.
    pub fn link(&self, other: &[(&str, &str)]) -> String {
        self.asked.link(&self.path, other)
    }
}

/// Returns a text like `3 pilots`, or `3 of 12 pilots` if there is a filter.
///
/// `count` is how many pilots are there in total, or `None` if unknown.
pub fn pilots(history: &History, count: Option<u64>) -> String {
    let shown = history.there.len() as u64;
    let plural = |number| if number == 1 { "" } else { "s" };

    match count {
        Some(count) if !history.asked.is_everything() => {
            format!(
                "{} of {} pilot{}",
                fmt::number(shown),
                fmt::number(count),
                plural(count)
            )
        }
        _ => format!("{} pilot{}", fmt::number(shown), plural(shown)),
    }
}

pub fn day(at: i64) -> i64 {
    at.div_euclid(86_400)
}

/// Returns the alliance of a pilot, or their corporation if they aren't in one.
///
/// Returns `None` if neither is known.
pub fn group(who: &Pilot) -> Option<&Named> {
    who.alliance.as_ref().or(who.corporation.as_ref())
}

pub const STRUCTURES: &[&str] = &[
    "Fort Knocks",
    "The Quiet <Harbor>",
    "Mothership Bellicose",
    "Trade & Tether",
    "Ashgrove \"Home\" Citadel",
    "Dunmere Refinery",
    "Gate Watch 7",
];

pub const CELESTIALS: &[&str] = &[
    "VII - Moon 3",
    "IV",
    "II - Asteroid Belt 1",
    "IX - Moon 12 - Kindred Foundry Assembly Plant",
    "V - Moon 1",
    "Sun",
];

/// What the generator puts on a page of visits.
pub struct Make {
    /// Whether the place is a grid, where pilots are in ships. Otherwise it's a system.
    pub grid: bool,
    /// How many pilots are there now.
    pub there: usize,
    pub visits: usize,
    /// Whether there is a next page.
    pub more: bool,
    pub breaks: usize,
    /// Whether the place is being watched now.
    pub watched: bool,
}

impl History {
    /// Makes up a page of visits at `path` for the query `asked`.
    pub fn generate(
        universe: &Universe,
        rng: &mut Rng,
        path: String,
        asked: Asked,
        make: Make,
    ) -> Self {
        // A later page starts where the one before it ended.
        let first = asked.scrolled.before.is_empty();
        let until = if make.watched {
            NOW
        } else {
            NOW - rng.range(200, 4000) as i64
        };
        let mut at = if first { until } else { NOW - 93_000 };
        let mut id = rng.range(400_000, 900_000);

        let there = (0..make.there)
            .map(|_| {
                at -= rng.range(1, 900) as i64;
                id -= 1;
                made(universe, rng, make.grid, id, at, None)
            })
            .collect();

        let mut at = if first { until } else { NOW - 93_000 };
        let visits: Vec<Visit> = (0..make.visits)
            .map(|_| {
                // Most pilots leave soon after each other, with a quiet hour now and then.
                at -= if rng.chance(8) {
                    rng.range(3000, 20_000)
                } else {
                    rng.range(1, 700)
                } as i64;
                id -= rng.range(1, 4);
                let stayed = (rng.unit() * rng.unit() * 9000.0) as i64 + rng.range(3, 90) as i64;
                made(universe, rng, make.grid, id, at - stayed, Some(at))
            })
            .collect();

        let oldest = visits.last().and_then(|visit| visit.left_at).unwrap_or(at);
        let breaks = (0..make.breaks)
            .map(|_| {
                let ended_at = rng.range(oldest as u64, until as u64) as i64;
                Break {
                    started_at: ended_at - rng.range(20, 7200) as i64,
                    ended_at,
                }
            })
            .collect();

        History {
            path,
            asked,
            there,
            older: visits
                .last()
                .filter(|_| make.more)
                .map(|last| fmt::cursor(oldest, last.id)),
            visits,
            breaks,
            watched: Watched {
                until,
                now: make.watched,
            },
            at: NOW,
        }
    }
}

pub fn gate(universe: &Universe, rng: &mut Rng) -> String {
    format!("Stargate ({})", universe.system(rng).name)
}

/// Makes up the name of something a ship can warp from or to.
pub fn place(universe: &Universe, rng: &mut Rng) -> String {
    match rng.range(0, 10) {
        0..5 => gate(universe, rng),
        5..8 => (*rng.pick(STRUCTURES)).to_owned(),
        _ => (*rng.pick(CELESTIALS)).to_owned(),
    }
}

/// Makes up a visit. It is still open if `left_at` is `None`.
pub fn made(
    universe: &Universe,
    rng: &mut Rng,
    grid: bool,
    id: u64,
    arrived_at: i64,
    left_at: Option<i64>,
) -> Visit {
    let flown = universe.pilot(rng);
    let corporation = &universe.corporations[flown.corporation];
    let mut character = flown.character.clone();
    if rng.chance(4) {
        character.name = format!("#{}", character.id);
    }
    let known = !rng.chance(5);
    let pilot = Pilot {
        character,
        corporation: known.then(|| corporation.named.clone()),
        corporation_ticker: (known && !rng.chance(5)).then(|| corporation.ticker.clone()),
        alliance: universe.alliance_of(corporation).filter(|_| known),
    };

    let came = match grid {
        true => *rng.pick(&[
            Came::Undocked,
            Came::Undocked,
            Came::Warped,
            Came::Warped,
            Came::Warped,
            Came::Jumped,
            Came::JumpedCovertly,
            Came::Boarded,
            Came::Decloaked,
            Came::Appeared,
            Came::WasThere,
        ]),
        false if rng.chance(12) => Came::WasThere,
        false => Came::Entered,
    };
    let came_from = match came {
        Came::Undocked => Some((*rng.pick(STRUCTURES)).to_owned()),
        Came::Warped if rng.chance(70) => Some(place(universe, rng)),
        _ => None,
    };

    let went = left_at.map(|_| match grid {
        true => *rng.pick(&[
            Went::Docked,
            Went::Docked,
            Went::Warped,
            Went::Warped,
            Went::Warped,
            Went::Jumped,
            Went::JumpedCovertly,
            Went::TookGate,
            Went::Cloaked,
            Went::Destroyed,
            Went::LeftShip,
            Went::Disappeared,
            Went::WasGone,
            Went::Unwatched,
        ]),
        false if rng.chance(8) => Went::WasGone,
        false if rng.chance(8) => Went::Unwatched,
        false => Went::Left,
    });
    let went_to = match went {
        Some(Went::Docked) if rng.chance(85) => Some((*rng.pick(STRUCTURES)).to_owned()),
        Some(Went::TookGate) => Some(gate(universe, rng)),
        Some(Went::Warped) if rng.chance(50) => Some(place(universe, rng)),
        Some(Went::Jumped | Went::JumpedCovertly) if rng.chance(70) => {
            Some(universe.system(rng).name)
        }
        _ => None,
    };
    let last_near = (went == Some(Went::Warped) && rng.chance(80))
        .then(|| (rng.unit() * 8e8, (*rng.pick(CELESTIALS)).to_owned()));

    Visit {
        id,
        pilot,
        militia: (!grid && rng.chance(15)).then(|| rng.pick(&universe.factions).name.clone()),
        ship: grid.then(|| universe.ship(rng).named.clone()),
        arrived_at,
        came,
        came_from,
        left_at,
        went,
        went_to,
        last_near,
    }
}
