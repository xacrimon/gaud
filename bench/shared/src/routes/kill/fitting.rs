use super::inventory::{Item, Slots};
use crate::components::Icon;
use std::ops::Range;

/// The width and height of the drawing, in SVG units.
pub const SIZE: u32 = 420;
pub const CENTER: u32 = SIZE / 2;
pub const HULL_RADIUS: u32 = 122;
/// The radius of the disc behind the ring.
pub const RIM: u32 = 208;

/// A module, rig, subsystem or loaded charge.
pub struct Fitted<'a> {
    pub flag: u32,
    pub name: &'a str,
    pub icon: Icon,
    pub dropped: bool,
    /// Whether this is a loaded charge, which has the same flag as its module.
    pub charge: bool,
}

/// The dimensions of the slots in a rack.
pub struct Band {
    pub inner: f64,
    pub outer: f64,
    // The angle between two slots and how much of it is a gap, in degrees.
    pub step: f64,
    pub gap: f64,
    pub icon: u32,
    pub over_hull: bool,
}

// With a step of 14, a rack of eight slots fits in a third of the ring.
pub const ON_RING: Band = Band {
    inner: 156.0,
    outer: 204.0,
    step: 14.0,
    gap: 1.1,
    icon: 38,
    over_hull: false,
};
pub const OVER_HULL: Band = Band {
    inner: HULL_RADIUS as f64 - 44.0,
    outer: HULL_RADIUS as f64 - 4.0,
    step: 21.0,
    gap: 1.6,
    icon: 34,
    over_hull: true,
};

pub struct Rack {
    pub flags: Range<u32>,
    /// The number of slots that the hull has in this rack.
    pub capacity: fn(&Slots) -> u32,
    /// The angle of the centre of the rack, in degrees clockwise from the top.
    pub middle: f64,
    pub band: &'static Band,
}

pub const RACKS: [Rack; 5] = [
    Rack {
        flags: 27..35,
        capacity: |slots| slots.high,
        middle: 0.0,
        band: &ON_RING,
    },
    Rack {
        flags: 19..27,
        capacity: |slots| slots.medium,
        middle: 120.0,
        band: &ON_RING,
    },
    Rack {
        flags: 11..19,
        capacity: |slots| slots.low,
        middle: 240.0,
        band: &ON_RING,
    },
    // Subsystems. They have no capacity since a hull always has all of them fitted.
    Rack {
        flags: 125..133,
        capacity: |_| 0,
        middle: 0.0,
        band: &OVER_HULL,
    },
    Rack {
        flags: 92..100,
        capacity: |slots| slots.rig,
        middle: 180.0,
        band: &OVER_HULL,
    },
];

// How far a charge is from the inner edge of its slot, and its size.
pub const CHARGE_INSET: f64 = 17.0;
pub const CHARGE_ICON: u32 = 26;

/// Returns the flag and angle of the first `count` slots of a rack.
pub fn places(rack: &Rack, count: u32) -> impl Iterator<Item = (u32, f64)> {
    let (start, middle, step) = (rack.flags.start, rack.middle, rack.band.step);
    (0..count).map(move |index| {
        let from_middle = f64::from(index) - f64::from(count - 1) / 2.0;
        (start + index, middle + from_middle * step)
    })
}

pub fn point(radius: f64, angle: f64) -> (f64, f64) {
    let radians = angle.to_radians();
    let center = f64::from(CENTER);
    (
        center + radius * radians.sin(),
        center - radius * radians.cos(),
    )
}

/// Returns the SVG path for the part of a ring between two angles.
pub fn sector(inner: f64, outer: f64, start: f64, end: f64) -> String {
    let at = |radius, angle| {
        let (x, y) = point(radius, angle);
        format!("{x:.2} {y:.2}")
    };
    format!(
        "M {} A {outer} {outer} 0 0 1 {} L {} A {inner} {inner} 0 0 0 {} Z",
        at(outer, start),
        at(outer, end),
        at(inner, end),
        at(inner, start),
    )
}

/// Returns the items to show on the fitting wheel, including loaded charges.
pub fn on_wheel(items: &[Item]) -> Vec<Fitted<'_>> {
    items
        .iter()
        .filter(|item| item.slot.on_rack())
        .map(|item| Fitted {
            flag: item.flag,
            name: &item.name,
            icon: Icon::art(item.type_id, item.art),
            dropped: item.dropped,
            charge: item.loaded,
        })
        .collect()
}

impl Rack {
    /// Returns how many slots to draw. If `slots` isn't known, that's up to the last used one.
    pub fn drawn(&self, fitted: &[Fitted<'_>], slots: Option<Slots>) -> u32 {
        let on_rack = fitted.iter().filter(|item| self.flags.contains(&item.flag));
        let used = on_rack
            .map(|item| item.flag - self.flags.start + 1)
            .max()
            .unwrap_or(0);
        let known = slots.map_or(0, |slots| (self.capacity)(&slots));
        used.max(known).min(self.flags.len() as u32)
    }
}
