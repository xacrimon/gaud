//! A killmail as the page shows it.

use super::inventory::{Item, Slot, Slots};
use crate::components::{Icon, TypeArt};
use crate::data::{Faction, Named, Rng, System, Universe};

/// The number of attackers on the page before the rest are asked for.
pub const ATTACKERS_SHOWN: usize = 10;

pub struct Party {
    pub character: Option<Named>,
    pub corporation: Option<Named>,
    pub alliance: Option<Named>,
    pub faction: Option<Faction>,
}

pub struct Attacker {
    pub party: Party,
    pub damage_done: u64,
    pub final_blow: bool,
    pub ship: Option<Named>,
    /// The page of the ship, if its type has one.
    pub ship_href: Option<String>,
    pub weapon: Option<Named>,
}

/// The value of a kill. The hull counts as destroyed.
pub struct Worth {
    pub dropped: f64,
    pub destroyed: f64,
}

/// The nearest celestial, and how far from it the kill was in metres.
pub struct Location {
    pub name: String,
    pub distance: f64,
}

pub struct Killmail {
    pub id: u64,
    /// Hex encoded.
    pub hash: String,
    pub time: i64,
    pub system: System,
    /// `None` if the killmail has no position.
    pub location: Option<Location>,
    pub war_id: Option<u64>,
    pub victim: Party,
    pub ship: Named,
    // The links are `None` if the ship or its group has no page.
    pub ship_href: Option<String>,
    pub ship_group: Option<String>,
    pub ship_group_href: Option<String>,
    /// The image in the middle of the fitting wheel.
    pub hull: Icon,
    /// `None` if the hull isn't in the static data.
    pub slots: Option<Slots>,
    pub damage_taken: u64,
    /// Ordered by damage. These are only the first `ATTACKERS_SHOWN`, unless all were asked for.
    pub attackers: Vec<Attacker>,
    pub attacker_count: usize,
    pub items: Vec<Item>,
    /// The hull as an item, for the item list.
    pub hull_row: Item,
    pub worth: Option<Worth>,
}

/// What was killed, which decides what the generated killmail has on it.
#[derive(Clone, Copy, PartialEq)]
pub enum Victim {
    Pilot,
    /// A structure has no pilot, and nothing fitted that we know the slots of.
    Structure,
    /// A capsule has nothing but implants.
    Capsule,
}

fn item(rng: &mut Rng, modules: &[Named], slot: Slot, flag: u32, quantity: u64) -> Item {
    let named = rng.pick(modules);
    Item {
        slot,
        flag,
        type_id: named.id,
        name: named.name.clone(),
        art: TypeArt::Icon,
        quantity,
        dropped: rng.chance(45),
        loaded: false,
        value: (!rng.chance(8)).then(|| rng.isk(8.5) * quantity.max(1) as f64),
        contents: Vec::new(),
    }
}

fn party(universe: &Universe, rng: &mut Rng) -> Party {
    let pilot = universe.pilot(rng);
    let corporation = &universe.corporations[pilot.corporation];
    Party {
        character: Some(pilot.character.clone()),
        corporation: Some(corporation.named.clone()),
        alliance: universe.alliance_of(corporation),
        faction: rng.chance(12).then(|| universe.faction(rng)),
    }
}

impl Killmail {
    /// Makes up a killmail with `attacker_count` attackers, of which `shown` are loaded.
    pub fn generate(
        universe: &Universe,
        rng: &mut Rng,
        victim: Victim,
        attacker_count: usize,
        shown: usize,
    ) -> Self {
        let ship = match victim {
            Victim::Pilot => &universe.ships[24],
            Victim::Structure => &universe.ships[12],
            Victim::Capsule => &universe.ships[9],
        };
        let modules = &universe.modules;
        let mut items = Vec::new();

        if victim == Victim::Pilot {
            let racks = [
                (Slot::High, 27, 6),
                (Slot::Medium, 19, 5),
                (Slot::Low, 11, 5),
                (Slot::Rig, 92, 3),
            ];
            for (slot, first, fitted) in racks {
                for at in 0..fitted {
                    // The second medium slot is empty.
                    if slot == Slot::Medium && at == 1 {
                        continue;
                    }
                    items.push(item(rng, modules, slot, first + at, 1));
                    if slot == Slot::High || (slot == Slot::Medium && at == 0) {
                        let mut charge = item(rng, modules, slot, first + at, 0);
                        charge.loaded = true;
                        items.push(charge);
                    }
                }
            }
            for _ in 0..3 {
                let quantity = rng.range(1, 6);
                items.push(item(rng, modules, Slot::DroneBay, 87, quantity));
            }
        }

        if victim != Victim::Structure {
            for at in 0..rng.range(2, 7) {
                items.push(item(rng, modules, Slot::Implant, 89, 1));
                items.last_mut().unwrap().dropped = at > 100;
            }
        }

        if victim != Victim::Capsule {
            let stacks = if victim == Victim::Pilot { 22 } else { 60 };
            for at in 0..stacks {
                let quantity = match rng.range(0, 4) {
                    0 => 1,
                    1 => rng.range(2, 40),
                    _ => rng.range(40, 20_000),
                };
                let mut stack = item(rng, modules, Slot::Cargo, 5, quantity);
                if at == 3 {
                    stack.name = "Medium Secure Container".to_owned();
                    stack.quantity = 1;
                    stack.contents = (0..4)
                        .map(|_| {
                            let quantity = rng.range(1, 900);
                            item(rng, modules, Slot::Cargo, 5, quantity)
                        })
                        .collect();
                }
                if at == 7 {
                    stack.name.push_str(" Blueprint");
                    stack.art = TypeArt::Bpc;
                    stack.value = None;
                }
                items.push(stack);
            }
        }

        let hull_row = Item {
            slot: Slot::Hull,
            flag: 0,
            type_id: ship.named.id,
            name: ship.named.name.clone(),
            art: TypeArt::Icon,
            quantity: 1,
            dropped: false,
            loaded: false,
            value: Some(rng.isk(9.5)),
            contents: Vec::new(),
        };

        let damage_taken = rng.range(4_000, 900_000);
        let mut left = damage_taken;
        let attackers = (0..shown)
            .map(|at| {
                let damage_done = if at + 1 == attacker_count {
                    left
                } else {
                    left / rng.range(2, 5)
                };
                left -= damage_done;
                let flown = universe.ship(rng);
                let weapon = rng.pick(modules).clone();
                let npc = rng.chance(6);
                let mut party = party(universe, rng);
                if npc {
                    party.character = None;
                    party.corporation = None;
                    party.alliance = None;
                    party.faction = Some(universe.faction(rng));
                }
                Attacker {
                    party,
                    damage_done,
                    final_blow: at == 1 % attacker_count,
                    ship: (!rng.chance(4)).then(|| flown.named.clone()),
                    ship_href: (!rng.chance(10)).then(|| format!("/ship/{}", flown.named.id)),
                    // ESI reports the ship as the weapon if it has no weapon to report.
                    weapon: match rng.range(0, 10) {
                        0 => None,
                        1 | 2 => Some(flown.named.clone()),
                        _ => Some(weapon),
                    },
                }
            })
            .collect();

        let mut victim_party = party(universe, rng);
        if victim == Victim::Structure {
            victim_party.character = None;
            victim_party.faction = None;
        }

        let dropped: f64 = items
            .iter()
            .filter(|item| item.dropped)
            .filter_map(|item| item.value)
            .sum();
        let destroyed: f64 = items
            .iter()
            .filter(|item| !item.dropped)
            .filter_map(|item| item.value)
            .sum();

        Killmail {
            id: 131_000_000 + rng.range(0, 400_000),
            hash: rng.hex(40),
            time: crate::data::NOW - rng.range(600, 90_000) as i64,
            system: universe.system(rng),
            location: (victim != Victim::Capsule).then(|| Location {
                name: format!(
                    "{} VII - Moon {}",
                    universe.system(rng).name,
                    rng.range(1, 20)
                ),
                distance: 10f64.powf(4.0 + rng.unit() * 8.0),
            }),
            war_id: (victim == Victim::Structure).then(|| rng.range(700_000, 800_000)),
            victim: victim_party,
            ship: ship.named.clone(),
            ship_href: Some(format!("/ship/{}", ship.named.id)),
            ship_group: Some(ship.group.name.clone()),
            ship_group_href: (victim != Victim::Structure)
                .then(|| format!("/group/{}", ship.group.id)),
            hull: Icon::art(ship.named.id, TypeArt::Render),
            slots: (victim == Victim::Pilot).then_some(Slots {
                high: 7,
                medium: 5,
                low: 5,
                rig: 3,
            }),
            damage_taken,
            attackers,
            attacker_count,
            worth: Some(Worth {
                dropped,
                destroyed: destroyed + hull_row.value.unwrap_or(0.0),
            }),
            items,
            hull_row,
        }
    }
}
