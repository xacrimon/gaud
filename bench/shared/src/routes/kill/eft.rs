//! Exports a fit in the EFT text format.

use super::inventory::{Item, Slot, Slots};

struct Rack {
    slot: Slot,
    first_flag: u32,
    /// The name EFT uses in `[Empty ... slot]`.
    label: &'static str,
    capacity: fn(&Slots) -> u32,
}

// These are in the order that EFT lists them.
const RACKS: [Rack; 5] = [
    Rack {
        slot: Slot::Low,
        first_flag: 11,
        label: "Low",
        capacity: |slots| slots.low,
    },
    Rack {
        slot: Slot::Medium,
        first_flag: 19,
        label: "Med",
        capacity: |slots| slots.medium,
    },
    Rack {
        slot: Slot::High,
        first_flag: 27,
        label: "High",
        capacity: |slots| slots.high,
    },
    Rack {
        slot: Slot::Rig,
        first_flag: 92,
        label: "Rig",
        capacity: |slots| slots.rig,
    },
    Rack {
        slot: Slot::Subsystem,
        first_flag: 125,
        label: "Subsystem",
        capacity: |_| 0,
    },
];

/// Returns the fit as EFT text, which can be imported in the game and in fitting tools.
///
/// Empty slots are written too, so modules keep their positions. The racks are followed by
/// drones and implants, and then by everything else on the ship as cargo.
pub fn export(hull: &str, name: &str, items: &[Item], slots: Option<Slots>) -> String {
    let mut sections: Vec<Vec<String>> = Vec::new();
    let mut racks: Vec<String> = Vec::new();

    for rack in &RACKS {
        let fitted = || items.iter().filter(|item| item.slot == rack.slot);
        let module = |flag| fitted().find(|item| item.flag == flag && !item.loaded);
        let charge = |flag| fitted().find(|item| item.flag == flag && item.loaded);
        let last = fitted()
            .filter(|item| !item.loaded)
            .map(|item| item.flag)
            .max();
        let used = last.map_or(0, |last| last - rack.first_flag + 1);
        let known = slots.map_or(0, |slots| (rack.capacity)(&slots));
        let mut lines = Vec::new();

        for flag in rack.first_flag..rack.first_flag + used.max(known) {
            match (module(flag), charge(flag)) {
                // A hull always has all of its subsystems fitted, so a gap there isn't a slot.
                (None, _) if rack.slot == Slot::Subsystem => {}
                (None, _) => lines.push(format!("[Empty {} slot]", rack.label)),
                (Some(module), None) => lines.push(module.name.clone()),
                (Some(module), Some(charge)) => {
                    lines.push(format!("{}, {}", module.name, charge.name))
                }
            }
        }

        if !lines.is_empty() {
            racks.push(lines.join("\n"));
        }
    }

    if !racks.is_empty() {
        sections.push(vec![racks.join("\n\n")]);
    }

    let of = |slot| items.iter().filter(move |item| item.slot == slot);
    sections.push(stacks(of(Slot::DroneBay)));
    sections.push(of(Slot::Implant).map(|item| item.name.clone()).collect());
    sections.push(stacks(items.iter().filter(|item| {
        !item.slot.on_rack() && !matches!(item.slot, Slot::DroneBay | Slot::Implant)
    })));

    let body: Vec<String> = sections
        .iter()
        .filter(|lines| !lines.is_empty())
        .map(|lines| lines.join("\n"))
        .collect();
    format!("[{hull}, {name}]\n{}\n", body.join("\n\n\n"))
}

/// Returns a `Name xN` line for each type, including the contents of containers.
fn stacks<'a>(items: impl Iterator<Item = &'a Item>) -> Vec<String> {
    fn count<'a>(items: impl Iterator<Item = &'a Item>, quantities: &mut Vec<(&'a str, u64)>) {
        for item in items {
            // Loaded charges have no quantity on the killmail.
            let quantity = item.quantity.max(1);
            match quantities.iter_mut().find(|(name, _)| *name == item.name) {
                Some(seen) => seen.1 += quantity,
                None => quantities.push((&item.name, quantity)),
            }
            count(item.contents.iter(), quantities);
        }
    }

    let mut quantities = Vec::new();
    count(items, &mut quantities);
    quantities
        .iter()
        .map(|(name, quantity)| format!("{name} x{quantity}"))
        .collect()
}
