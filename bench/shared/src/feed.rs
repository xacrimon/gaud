//! A page of a feed and the lists beside it.

use crate::data::{Faction, Named, Rng, System, Universe};

/// The number of rows on a page of a feed.
pub const FEED_LIMIT: usize = 50;
pub const MAX_PAGE: u32 = 100;
/// The number of days that the lists beside a feed cover.
pub const LIST_DAYS: u32 = 7;
pub const HOUR_DAYS: u32 = 30;

#[derive(Clone, Copy, PartialEq)]
pub enum KillEntity {
    Character,
    Corporation,
    Alliance,
    Faction,
    Ship,
    Group,
    System,
    Region,
}

impl KillEntity {
    pub fn path(self) -> &'static str {
        match self {
            KillEntity::Character => "character",
            KillEntity::Corporation => "corporation",
            KillEntity::Alliance => "alliance",
            KillEntity::Faction => "faction",
            KillEntity::Ship => "ship",
            KillEntity::Group => "group",
            KillEntity::System => "system",
            KillEntity::Region => "region",
        }
    }

    pub fn heading(self) -> &'static str {
        match self {
            KillEntity::Character | KillEntity::Ship => "Recent activity",
            KillEntity::Corporation => "Corporation activity",
            KillEntity::Alliance => "Alliance activity",
            KillEntity::Faction => "Faction activity",
            KillEntity::Group => "Group activity",
            KillEntity::System => "System activity",
            KillEntity::Region => "Region activity",
        }
    }

    /// Whether the feed tells kills from losses, which it can't for a place.
    pub fn sided(self) -> bool {
        !matches!(self, KillEntity::System | KillEntity::Region)
    }
}

/// What to list in a feed.
#[derive(Clone, Copy, PartialEq)]
pub enum Show {
    All,
    Kills,
    Losses,
}

impl Show {
    pub const EVERY: [Show; 3] = [Show::All, Show::Kills, Show::Losses];

    /// Returns the value of the `show` query parameter, which is also the text of the link.
    pub fn value(self) -> &'static str {
        match self {
            Show::All => "all",
            Show::Kills => "kills",
            Show::Losses => "losses",
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Tag {
    Solo,
    Npc,
}

impl Tag {
    pub fn text(self) -> &'static str {
        match self {
            Tag::Solo => "solo",
            Tag::Npc => "npc",
        }
    }
}

pub struct Party {
    pub character: Option<Named>,
    pub corporation: Option<Named>,
    pub faction: Option<Faction>,
    pub ship: Option<Named>,
}

pub struct Entry {
    pub id: u64,
    pub time: i64,
    pub value: Option<f64>,
    pub ship: Named,
    pub system: System,
    pub victim: Party,
    pub final_blow: Party,
    pub attackers: u64,
    pub tag: Option<Tag>,
    /// Whether the entity of the feed is the victim.
    pub loss: bool,
}

pub struct Feed {
    pub entries: Vec<Entry>,
    pub page: u32,
    /// Whether there is a page after this one.
    pub more: bool,
}

pub struct Listed {
    pub id: u64,
    pub name: String,
    pub kills: u64,
    /// Set for the rows of the systems list.
    pub system: Option<System>,
    /// Whether the row links to a page.
    pub has_page: bool,
}

pub struct TopKill {
    pub killmail_id: u64,
    pub value: f64,
    pub ship: Named,
    /// The name of the pilot, or of the corporation for a structure or NPC.
    pub victim: Option<String>,
}

pub struct Lists {
    pub ships: Vec<Listed>,
    pub systems: Vec<Listed>,
    pub alliances: Vec<Listed>,
    pub corporations: Vec<Listed>,
    pub characters: Vec<Listed>,
}

pub struct Recent {
    pub lists: Lists,
    pub top_kills: Vec<TopKill>,
    /// Kills in each hour of the day, from 00:00 UTC.
    pub hours: [u64; 24],
}

fn party(universe: &Universe, rng: &mut Rng, pilot: u64, npc: u64) -> Party {
    let roll = rng.range(0, 100);
    let ship = universe.ship(rng).named.clone();

    if roll < pilot {
        let pilot = universe.pilot(rng);
        Party {
            character: Some(pilot.character.clone()),
            corporation: Some(universe.corporations[pilot.corporation].named.clone()),
            faction: rng.chance(8).then(|| universe.faction(rng)),
            ship: Some(ship),
        }
    } else if roll < pilot + npc {
        Party {
            character: None,
            corporation: None,
            faction: Some(universe.faction(rng)),
            ship: Some(ship),
        }
    } else if roll < 98 {
        // A structure, which has an owner and no pilot.
        Party {
            character: None,
            corporation: Some(universe.corporation(rng).named.clone()),
            faction: None,
            ship: Some(ship),
        }
    } else {
        Party {
            character: None,
            corporation: None,
            faction: None,
            ship: None,
        }
    }
}

impl Feed {
    /// Makes up a page of a feed, where `losses` out of a hundred rows are losses.
    pub fn generate(
        universe: &Universe,
        rng: &mut Rng,
        page: u32,
        rows: usize,
        losses: u64,
    ) -> Self {
        let mut time = crate::data::NOW - i64::from(page - 1) * 7200;
        let mut id = 131_400_000 - u64::from(page - 1) * 900;

        let entries = (0..rows)
            .map(|_| {
                time -= rng.range(5, 400) as i64;
                id -= rng.range(1, 30);
                let tag = match rng.range(0, 100) {
                    ..14 => Some(Tag::Solo),
                    14..20 => Some(Tag::Npc),
                    _ => None,
                };
                let attackers = match tag {
                    Some(_) => 1,
                    None if rng.chance(15) => 1,
                    None => 2 + (rng.unit() * rng.unit() * 1500.0) as u64,
                };
                Entry {
                    id,
                    time,
                    value: (!rng.chance(3)).then(|| rng.isk(11.5)),
                    ship: universe.ship(rng).named.clone(),
                    system: {
                        let mut system = universe.system(rng);
                        if rng.chance(2) {
                            system.known = false;
                            system.security = None;
                            system.region = None;
                            system.name = format!("#{}", system.id);
                        }
                        system
                    },
                    victim: party(universe, rng, 86, 3),
                    final_blow: party(universe, rng, 88, 9),
                    attackers,
                    tag,
                    loss: rng.chance(losses),
                }
            })
            .collect();

        Feed {
            entries,
            page,
            more: rows == FEED_LIMIT,
        }
    }
}

impl Recent {
    pub fn generate(universe: &Universe, rng: &mut Rng) -> Self {
        let kills = |rng: &mut Rng| {
            let mut most = rng.range(40, 4000);
            move |rng: &mut Rng| {
                let now = most;
                most = most * rng.range(40, 95) / 100 + 1;
                now
            }
        };
        let listed = |rng: &mut Rng, named: &Named, next: &mut dyn FnMut(&mut Rng) -> u64| Listed {
            id: named.id,
            name: named.name.clone(),
            kills: next(rng),
            system: None,
            has_page: !rng.chance(5),
        };

        let mut next = kills(rng);
        let ships = (0..4)
            .map(|_| {
                let ship = universe.ship(rng).named.clone();
                listed(rng, &ship, &mut next)
            })
            .collect();
        let mut next = kills(rng);
        let systems = (0..4)
            .map(|_| {
                let system = universe.system(rng);
                Listed {
                    id: system.id,
                    name: system.name.clone(),
                    kills: next(rng),
                    system: Some(system),
                    has_page: true,
                }
            })
            .collect();
        let mut next = kills(rng);
        let alliances = (0..4)
            .map(|_| {
                let alliance = rng.pick(&universe.alliances).clone();
                listed(rng, &alliance, &mut next)
            })
            .collect();
        let mut next = kills(rng);
        let corporations = (0..4)
            .map(|_| {
                let corporation = universe.corporation(rng).named.clone();
                listed(rng, &corporation, &mut next)
            })
            .collect();
        let mut next = kills(rng);
        let characters = (0..4)
            .map(|_| {
                let pilot = universe.pilot(rng).character.clone();
                listed(rng, &pilot, &mut next)
            })
            .collect();

        let mut value = 2e11;
        let top_kills = (0..6)
            .map(|at| {
                value *= 0.4 + rng.unit() * 0.5;
                let pilot = universe.pilot(rng);
                TopKill {
                    killmail_id: 131_300_000 + rng.range(0, 90_000),
                    value,
                    ship: universe.ships[40 + at].named.clone(),
                    victim: match at {
                        4 => Some(universe.corporation(rng).named.name.clone()),
                        5 => None,
                        _ => Some(pilot.character.name.clone()),
                    },
                }
            })
            .collect();

        let mut hours = [0; 24];
        for (hour, kills) in hours.iter_mut().enumerate() {
            let evening = 1.0 + ((hour as f64 - 19.0) / 24.0 * std::f64::consts::TAU).cos();
            *kills = (evening * 180.0) as u64 + rng.range(0, 60);
        }

        Recent {
            lists: Lists {
                ships,
                systems,
                alliances,
                corporations,
                characters,
            },
            top_kills,
            hours,
        }
    }
}

/// Builds the links of a feed, both to the full page and to the partial that htmx loads.
#[derive(Clone)]
pub struct Links {
    /// The page the feed is on, such as `/` or `/alliance/1`.
    pub path: String,
}

impl Links {
    pub fn page(&self, page: u32, show: Show) -> String {
        // The first page has no number in its path.
        let mut path = match page {
            1 => self.path.clone(),
            _ => format!("{}/page/{page}", self.path.trim_end_matches('/')),
        };
        if show != Show::All {
            path.push_str("?show=");
            path.push_str(show.value());
        }
        path
    }

    pub fn part(&self, page: u32, show: Show) -> String {
        let path = if self.path == "/" {
            "/home"
        } else {
            &self.path
        };
        match (show, page) {
            (Show::All, 1) => format!("/_{path}/feed"),
            (Show::All, _) => format!("/_{path}/feed?page={page}"),
            (_, 1) => format!("/_{path}/feed?show={}", show.value()),
            _ => format!("/_{path}/feed?show={}&page={page}", show.value()),
        }
    }
}

/// Returns the page number and the range of rows on the page.
pub fn span(feed: &Feed) -> String {
    if feed.entries.is_empty() {
        return format!("page {}", feed.page);
    }
    let first = (feed.page as usize - 1) * FEED_LIMIT + 1;
    let last = first + feed.entries.len() - 1;
    format!("page {}, {first} to {last}", feed.page)
}

pub fn note(feed: &Feed) -> String {
    if feed.page == 1 {
        "newest first".to_owned()
    } else {
        span(feed)
    }
}
