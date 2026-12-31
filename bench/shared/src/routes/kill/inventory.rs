//! The items that were on a ship.

use crate::components::TypeArt;

/// Where an item was, in the order of the fitting window.
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
pub enum Slot {
    /// The hull itself. Killmails don't list it as an item, so we add it.
    Hull,
    High,
    Medium,
    Low,
    Rig,
    Subsystem,
    DroneBay,
    Implant,
    Cargo,
    FleetHangar,
}

impl Slot {
    /// Returns the heading of the group.
    pub fn heading(self) -> &'static str {
        match self {
            Slot::Hull => "Ship",
            Slot::High => "High slots",
            Slot::Medium => "Medium slots",
            Slot::Low => "Low slots",
            Slot::Rig => "Rigs",
            Slot::Subsystem => "Subsystems",
            Slot::DroneBay => "Drone bay",
            Slot::Implant => "Implants",
            Slot::Cargo => "Cargo",
            Slot::FleetHangar => "Fleet hangar",
        }
    }

    /// Whether the slot is on the fitting wheel.
    pub fn on_rack(self) -> bool {
        matches!(
            self,
            Slot::High | Slot::Medium | Slot::Low | Slot::Rig | Slot::Subsystem
        )
    }
}

/// The number of slots a hull has in each rack.
#[derive(Clone, Copy)]
pub struct Slots {
    pub high: u32,
    pub medium: u32,
    pub low: u32,
    pub rig: u32,
}

pub struct Item {
    pub slot: Slot,
    /// The inventory flag, which identifies the exact slot.
    pub flag: u32,
    pub type_id: u64,
    pub name: String,
    pub art: TypeArt,
    /// This is 0 for a charge loaded in a module.
    pub quantity: u64,
    pub dropped: bool,
    /// Whether this is a charge loaded in a module, in which case it has the module's flag.
    pub loaded: bool,
    /// The value of the stack without its contents. `None` if the kill is older than our prices.
    pub value: Option<f64>,
    /// What was inside, if this is an assembled container.
    pub contents: Vec<Item>,
}

/// Returns the value of the items with what is inside of them.
pub fn worth(items: &[&Item]) -> f64 {
    items
        .iter()
        .map(|item| {
            let inside: Vec<&Item> = item.contents.iter().collect();
            item.value.unwrap_or(0.0) + worth(&inside)
        })
        .sum()
}

/// Returns how many items dropped and how many were destroyed.
pub fn tally(items: &[Item]) -> (u64, u64) {
    let (mut dropped, mut destroyed) = (0, 0);
    for item in items {
        let count = item.quantity.max(1);
        if item.dropped {
            dropped += count;
        } else {
            destroyed += count;
        }
        let inside = tally(&item.contents);
        dropped += inside.0;
        destroyed += inside.1;
    }
    (dropped, destroyed)
}
