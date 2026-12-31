//! The fitting wheel on the kill page.
//!
//! High, medium and low slots are on a ring around the hull. Each rack is centred in its own
//! third of the ring, with high slots at the top followed by medium and low slots clockwise.
//! Subsystems and rigs are drawn over the hull, at the top and the bottom. A loaded charge is
//! drawn just inside its module.

use super::inventory::Slots;
use crate::App;
use crate::components::{self, Icon};
use gaud::{Html, component, html};
use std::ops::Range;

/// The width and height of the drawing, in SVG units.
pub const SIZE: u32 = 420;
const CENTER: u32 = SIZE / 2;
const HULL_RADIUS: u32 = 122;
/// The radius of the disc behind the ring.
const RIM: u32 = 208;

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
struct Band {
    inner: f64,
    outer: f64,
    // The angle between two slots and how much of it is a gap, in degrees.
    step: f64,
    gap: f64,
    icon: u32,
    over_hull: bool,
}

// With a step of 14, a rack of eight slots fits in a third of the ring.
const ON_RING: Band = Band {
    inner: 156.0,
    outer: 204.0,
    step: 14.0,
    gap: 1.1,
    icon: 38,
    over_hull: false,
};
const OVER_HULL: Band = Band {
    inner: HULL_RADIUS as f64 - 44.0,
    outer: HULL_RADIUS as f64 - 4.0,
    step: 21.0,
    gap: 1.6,
    icon: 34,
    over_hull: true,
};

struct Rack {
    flags: Range<u32>,
    /// The number of slots that the hull has in this rack.
    capacity: fn(&Slots) -> u32,
    /// The angle of the centre of the rack, in degrees clockwise from the top.
    middle: f64,
    band: &'static Band,
}

const RACKS: [Rack; 5] = [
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
const CHARGE_INSET: f64 = 17.0;
const CHARGE_ICON: u32 = 26;

/// Renders the wheel. If `slots` isn't known, racks are drawn up to their last used slot.
#[component]
pub fn wheel(
    cx: &App,
    hull: Icon,
    hull_name: &str,
    fitted: &[Fitted<'_>],
    slots: Option<Slots>,
) -> Html {
    let module = move |flag| fitted.iter().find(|item| item.flag == flag && !item.charge);
    let charge = move |flag| fitted.iter().find(|item| item.flag == flag && item.charge);
    let count = move |rack: &Rack| {
        let on_rack = fitted.iter().filter(|item| rack.flags.contains(&item.flag));
        let used = on_rack
            .map(|item| item.flag - rack.flags.start + 1)
            .max()
            .unwrap_or(0);
        let known = slots.map_or(0, |slots| (rack.capacity)(&slots));
        used.max(known).min(rack.flags.len() as u32)
    };
    let edge = CENTER - HULL_RADIUS;

    html!(cx,
        div class="relative w-[420px] max-w-full" data-tips {
            svg class="block h-auto w-full"
                viewBox={ "0 0 " (SIZE) " " (SIZE) }
                role="img"
                aria-label={ (hull_name) " fitting" } {
                defs {
                    clipPath id="wheel-hull" { circle cx=(CENTER) cy=(CENTER) r=(HULL_RADIUS) {} }
                }
                circle class="fill-surface" cx=(CENTER) cy=(CENTER) r=(RIM) {}
                image clip-path="url(#wheel-hull)"
                    href=(hull.src(HULL_RADIUS * 2))
                    x=(edge)
                    y=(edge)
                    width=(HULL_RADIUS * 2)
                    height=(HULL_RADIUS * 2) {}
                @for radius in [HULL_RADIUS, RIM] {
                    circle class="fill-none stroke-line-strong"
                        cx=(CENTER)
                        cy=(CENTER)
                        r=(radius)
                        stroke-width=2 {}
                }
                @for rack in &RACKS {
                    @for (flag, at) in places(rack, count(rack)) {
                        @well(module(flag), rack.band, at)
                        @if let Some(charge) = charge(flag) {
                            @icon(charge, rack.band.inner - CHARGE_INSET, at, CHARGE_ICON)
                        }
                    }
                }
            }
            @components::tip_box()
        }
    )
}

/// Returns the flag and angle of the first `count` slots of a rack.
fn places(rack: &Rack, count: u32) -> impl Iterator<Item = (u32, f64)> {
    let (start, middle, step) = (rack.flags.start, rack.middle, rack.band.step);
    (0..count).map(move |index| {
        let from_middle = f64::from(index) - f64::from(count - 1) / 2.0;
        (start + index, middle + from_middle * step)
    })
}

/// Renders a slot and the icon of the item in it.
#[component]
fn well(cx: &App, item: Option<&Fitted<'_>>, band: &Band, angle: f64) -> Html {
    let colours = match item {
        None if band.over_hull => "fill-bg/60 stroke-line",
        None => "fill-bg stroke-line",
        Some(item) if item.dropped => "fill-kill-surface stroke-kill",
        Some(_) if band.over_hull => "fill-bg/70 stroke-ink-muted/60",
        Some(_) => "fill-surface-alt stroke-line-strong",
    };
    let half = (band.step - band.gap) / 2.0;

    html!(cx,
        path class=(colours) d=(sector(band.inner, band.outer, angle - half, angle + half)) {}
        @if let Some(item) = item {
            @icon(item, (band.inner + band.outer) / 2.0, angle, band.icon)
        }
    )
}

#[component]
fn icon(cx: &App, item: &Fitted<'_>, radius: f64, angle: f64, size: u32) -> Html {
    let (x, y) = point(radius, angle);
    let half = f64::from(size) / 2.0;
    let state = if item.dropped { "dropped" } else { "destroyed" };

    html!(cx,
        image href=(item.icon.src(size))
            x=(format_args!("{:.1}", x - half))
            y=(format_args!("{:.1}", y - half))
            width=(size)
            height=(size)
            aria-label={ (item.name) " (" (state) ")" }
            data-tip=(item.name) {}
    )
}

fn point(radius: f64, angle: f64) -> (f64, f64) {
    let radians = angle.to_radians();
    let center = f64::from(CENTER);
    (
        center + radius * radians.sin(),
        center - radius * radians.cos(),
    )
}

/// Returns the SVG path for the part of a ring between two angles.
fn sector(inner: f64, outer: f64, start: f64, end: f64) -> String {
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
