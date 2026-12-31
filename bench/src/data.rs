//! The records that pages show, and the generator that fills them.
//!
//! Everything is made up, and comes out the same on every run.

use std::fmt::Write;

/// The moment that every page is rendered at, in seconds since the epoch.
pub const NOW: i64 = 1_782_907_260;

/// A xorshift generator, so that the data needs no dependency.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1)
    }

    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    /// Returns a number in `low..high`.
    pub fn range(&mut self, low: u64, high: u64) -> u64 {
        low + (self.next() >> 11) % (high - low)
    }

    pub fn index(&mut self, len: usize) -> usize {
        self.range(0, len as u64) as usize
    }

    /// Returns true `percent` times out of a hundred.
    pub fn chance(&mut self, percent: u64) -> bool {
        self.range(0, 100) < percent
    }

    pub fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }

    pub fn pick<'a, T>(&mut self, from: &'a [T]) -> &'a T {
        &from[self.index(from.len())]
    }

    /// Returns an amount of ISK between a thousand and `10^magnitude`,
    /// with small amounts being the most common.
    pub fn isk(&mut self, magnitude: f64) -> f64 {
        (10f64.powf(3.0 + self.unit() * self.unit() * (magnitude - 3.0)) * 100.0).round() / 100.0
    }

    pub fn hex(&mut self, len: usize) -> String {
        let mut out = String::new();
        while out.len() < len {
            write!(out, "{:016x}", self.next()).unwrap();
        }
        out.truncate(len);
        out
    }
}

#[derive(Clone, Debug)]
pub struct Named {
    pub id: u64,
    pub name: String,
}

impl Named {
    pub fn new(id: u64, name: impl Into<String>) -> Self {
        Named {
            id,
            name: name.into(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Faction {
    pub id: u64,
    /// `None` if the faction has no name, in which case it isn't shown.
    pub name: Option<String>,
}

#[derive(Clone, Debug)]
pub struct System {
    pub id: u64,
    pub name: String,
    pub security: Option<f64>,
    pub region: Option<Named>,
    /// A system that isn't known has no page.
    pub known: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Role {
    User,
    Admin,
}

#[derive(Clone, Debug)]
pub struct Viewer {
    pub character_id: u64,
    pub name: String,
    pub corporation: Option<Named>,
    pub alliance: Option<Named>,
    pub wabbit_role: Option<Role>,
}

pub struct Pilot {
    pub character: Named,
    pub corporation: usize,
}

pub struct Corporation {
    pub named: Named,
    pub ticker: String,
    pub alliance: Option<usize>,
}

pub struct Ship {
    pub named: Named,
    pub group: Named,
}

/// The pilots, corporations, ships and systems that the pages draw from, so
/// that the same names come back across rows the way they do on a real board.
pub struct Universe {
    pub pilots: Vec<Pilot>,
    pub corporations: Vec<Corporation>,
    pub alliances: Vec<Named>,
    pub factions: Vec<Named>,
    pub ships: Vec<Ship>,
    pub modules: Vec<Named>,
    pub systems: Vec<System>,
}

const FIRST: &[&str] = &[
    "Aldra",
    "Benno",
    "Corvin",
    "Dagny",
    "Esker",
    "Fenna",
    "Garrik",
    "Hollis",
    "Ivar",
    "Jessa",
    "Kael",
    "Lorne",
    "Mirren",
    "Nyx",
    "Orla",
    "Perrin",
    "Quill",
    "Rasmus",
    "Sable",
    "Tarn",
    "Ulla",
    "Vesper",
    "Wren",
    "Xander",
    "Yara",
    "Zeph",
    "Maximilian",
    "Bartholomew",
    "Li",
    "Oz",
];

const LAST: &[&str] = &[
    "Ashgrove",
    "Blackwater",
    "Corrin",
    "Dunmere",
    "Eastmark",
    "Farrow",
    "Greyfell",
    "Halloran",
    "Ironwood",
    "Juniper",
    "Kestrelle",
    "Larkspur",
    "Morrow",
    "Nightingale",
    "O'Dell",
    "Pemberton",
    "Quarrington",
    "Ravensworth",
    "Stormcrow",
    "Thistledown",
    "Underhill",
    "Vance",
    "Whitlock",
    "Yarrow",
    "Zane",
    "Vex",
    "D'Amari",
    "van der Hoek",
];

const CORP_HEAD: &[&str] = &[
    "Amber",
    "Black Lantern",
    "Cobalt",
    "Deep Reach",
    "Ember",
    "Frostline",
    "Gilded",
    "Hollow",
    "Iron Tide",
    "Jade",
    "Kindred",
    "Lost Meridian",
    "Midnight",
    "Northern",
    "Obsidian",
    "Pale Star",
    "Quiet",
    "Red Harbor",
    "Silent",
    "Tidal",
    "Umbral",
    "Verdant",
    "Wayward",
];

const CORP_TAIL: &[&str] = &[
    "Syndicate",
    "Holdings",
    "Mining & Salvage",
    "Logistics",
    "Expeditionary Force",
    "Collective",
    "Industries",
    "Research & Development",
    "Privateers",
    "Trading Company",
    "Salvage Co.",
    "Brotherhood",
    "Navy",
    "Initiative",
    "Works",
    "Foundry",
    "Rangers",
    "Guns \"R\" Us",
    "<Reserve>",
    "Freight",
];

const ALLIANCE_TAIL: &[&str] = &[
    "Coalition",
    "Federation",
    "Concord",
    "Pact",
    "Alliance",
    "Dominion",
    "Accord",
    "Compact",
    "League",
    "Union & Associates",
    "Imperium",
    "Covenant",
];

const FACTIONS: &[&str] = &[
    "Aurelian Directorate",
    "Free Kesh Republic",
    "Thalassic Union",
    "Order of the Ninth Gate",
    "Crimson Wake",
    "Drifting Court",
];

const HULL_HEAD: &[&str] = &[
    "Harrow", "Vigil", "Osprey", "Lancet", "Bastion", "Wraith", "Mantle", "Tempest", "Cinder",
    "Pilgrim", "Warden", "Javelin", "Halberd", "Mistral", "Nomad", "Paragon", "Revenant",
    "Sentinel", "Thresher", "Zenith",
];

const HULL_TAIL: &[&str] = &[
    "",
    "",
    "",
    " Mk II",
    " Navy Issue",
    " Fleet Issue",
    " Prototype",
];

const GROUPS: &[&str] = &[
    "Frigate",
    "Destroyer",
    "Cruiser",
    "Battlecruiser",
    "Battleship",
    "Interceptor",
    "Heavy Assault Cruiser",
    "Strategic Cruiser",
    "Hauler",
    "Capsule",
    "Carrier",
    "Dreadnought",
    "Control Tower",
    "Mobile Depot",
];

const MODULE_HEAD: &[&str] = &[
    "Small",
    "Medium",
    "Large",
    "Heavy",
    "Light",
    "Dual",
    "Compact",
    "Enduring",
    "Scoped",
    "Restrained",
    "Faction",
    "Experimental",
    "'Arbiter'",
    "'Limos'",
];

const MODULE_TAIL: &[&str] = &[
    "Pulse Laser II",
    "Autocannon II",
    "Shield Extender II",
    "Armor Plate I",
    "Afterburner II",
    "Microwarpdrive",
    "Warp Scrambler II",
    "Stasis Webifier",
    "Damage Control II",
    "Gyrostabilizer II",
    "Heat Sink",
    "Capacitor Booster",
    "Nanite Repair Paste",
    "Missile Launcher",
    "Hybrid Charge S",
    "Fusion Ammo M",
    "Scourge Missile",
    "Core Probe Launcher",
    "Hobgoblin Drone",
    "Salvager I",
    "Trimark Pump",
    "Field Extender Rig",
];

const REGION_HEAD: &[&str] = &[
    "Ashen",
    "Verdant",
    "Outer",
    "Sunless",
    "Gilded",
    "Shattered",
    "Quiet",
    "Farther",
];

const REGION_TAIL: &[&str] = &[
    "Reach", "Expanse", "Drift", "Marches", "Deep", "Veil", "Passage", "Basin",
];

const SYLLABLES: &[&str] = &[
    "ar", "bel", "cor", "dan", "eth", "fal", "gor", "hal", "ix", "jor", "kel", "lun", "mor", "nar",
    "os", "pel", "qua", "rin", "sol", "tar", "ul", "ven", "wyn", "yor", "zar",
];

impl Universe {
    pub fn new() -> Self {
        let mut rng = Rng::new(1);

        let alliances: Vec<Named> = (0..24)
            .map(|at| {
                let name = format!(
                    "{} {}",
                    CORP_HEAD[at % CORP_HEAD.len()],
                    ALLIANCE_TAIL[at % ALLIANCE_TAIL.len()]
                );
                Named::new(99_000_100 + at as u64 * 37, name)
            })
            .collect();

        let corporations: Vec<Corporation> = (0..80)
            .map(|at| {
                let name = format!(
                    "{} {}",
                    rng.pick(CORP_HEAD),
                    CORP_TAIL[at % CORP_TAIL.len()]
                );
                let ticker: String = name
                    .split(' ')
                    .filter_map(|word| word.chars().find(|c| c.is_alphanumeric()))
                    .chain(['X', '7', '-'])
                    .take(rng.range(3, 6) as usize)
                    .collect();
                Corporation {
                    named: Named::new(98_000_300 + at as u64 * 113, name),
                    ticker: ticker.to_uppercase(),
                    alliance: rng.chance(70).then(|| rng.index(alliances.len())),
                }
            })
            .collect();

        let pilots = (0..600)
            .map(|at| {
                let mut name = format!("{} {}", rng.pick(FIRST), rng.pick(LAST));
                if rng.chance(15) {
                    write!(name, " {}", rng.range(2, 99)).unwrap();
                }
                if rng.chance(3) {
                    name = format!("{} <{}>", name, rng.pick(SYLLABLES));
                }
                Pilot {
                    character: Named::new(2_112_000_000 + at * 7919, name),
                    corporation: rng.index(corporations.len()),
                }
            })
            .collect();

        let ships = (0..60)
            .map(|at| {
                let name = format!(
                    "{}{}",
                    HULL_HEAD[at % HULL_HEAD.len()],
                    HULL_TAIL[(at / HULL_HEAD.len() * 3 + at) % HULL_TAIL.len()]
                );
                let group = at % GROUPS.len();
                Ship {
                    named: Named::new(11_000 + at as u64 * 61, name),
                    group: Named::new(25 + group as u64, GROUPS[group]),
                }
            })
            .collect();

        let modules = (0..120)
            .map(|at| {
                let name = format!("{} {}", rng.pick(MODULE_HEAD), rng.pick(MODULE_TAIL));
                Named::new(2_000 + at * 17, name)
            })
            .collect();

        let regions: Vec<Named> = (0..16)
            .map(|at| {
                let name = format!("{} {}", REGION_HEAD[at % 8], REGION_TAIL[(at / 8 + at) % 8]);
                Named::new(10_000_001 + at as u64, name)
            })
            .collect();

        let systems = (0..200)
            .map(|at| {
                let name = if rng.chance(40) {
                    let code = rng.hex(6).to_uppercase();
                    format!("{}-{}", &code[..rng.range(1, 4) as usize], &code[4..])
                } else {
                    let mut name = String::new();
                    for _ in 0..rng.range(2, 4) {
                        name.push_str(rng.pick(SYLLABLES));
                    }
                    let mut name = name[..1].to_uppercase() + &name[1..];
                    if rng.chance(20) {
                        name.push_str(" Prime");
                    }
                    name
                };
                System {
                    id: 30_000_001 + at,
                    name,
                    security: Some(rng.unit() * 1.6 - 0.6),
                    region: Some(rng.pick(&regions).clone()),
                    known: true,
                }
            })
            .collect();

        let factions = FACTIONS
            .iter()
            .enumerate()
            .map(|(at, name)| Named::new(500_001 + at as u64, *name))
            .collect();

        Universe {
            pilots,
            corporations,
            alliances,
            factions,
            ships,
            modules,
            systems,
        }
    }

    pub fn pilot(&self, rng: &mut Rng) -> &Pilot {
        // The square makes some pilots show up far more often than others.
        let at = rng.unit() * rng.unit() * self.pilots.len() as f64;
        &self.pilots[at as usize]
    }

    pub fn corporation(&self, rng: &mut Rng) -> &Corporation {
        rng.pick(&self.corporations)
    }

    pub fn alliance_of(&self, corporation: &Corporation) -> Option<Named> {
        corporation.alliance.map(|at| self.alliances[at].clone())
    }

    pub fn ship(&self, rng: &mut Rng) -> &Ship {
        let at = rng.unit() * rng.unit() * self.ships.len() as f64;
        &self.ships[at as usize]
    }

    pub fn system(&self, rng: &mut Rng) -> System {
        rng.pick(&self.systems).clone()
    }

    pub fn faction(&self, rng: &mut Rng) -> Faction {
        let faction = rng.pick(&self.factions);
        Faction {
            id: faction.id,
            name: (!rng.chance(10)).then(|| faction.name.clone()),
        }
    }

    pub fn viewer(&self, role: Option<Role>) -> Viewer {
        let pilot = &self.pilots[41];
        let corporation = &self.corporations[pilot.corporation];
        Viewer {
            character_id: pilot.character.id,
            name: pilot.character.name.clone(),
            corporation: Some(corporation.named.clone()),
            alliance: self.alliance_of(corporation),
            wabbit_role: role,
        }
    }
}

impl Default for Universe {
    fn default() -> Self {
        Self::new()
    }
}

/// Returns what a value writes, for the generators that need it as a string.
pub fn written(value: impl gaud::Render) -> String {
    let mut buf = gaud::Buffer::new();
    value.render_to(&mut buf);
    buf.into_string()
}
