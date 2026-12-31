//! The fitting wheel on the kill page.
//!
//! High, medium and low slots are on a ring around the hull. Each rack is centred in its own
//! third of the ring, with high slots at the top followed by medium and low slots clockwise.
//! Subsystems and rigs are drawn over the hull, at the top and the bottom. A loaded charge is
//! drawn just inside its module.

use crate::components::{Icon, Image, TIP_BOX};
use maud::{ToHtml, html_lazy};
pub use shared::routes::kill::fitting::*;
use shared::routes::kill::inventory::Slots;

/// Renders the wheel. If `slots` isn't known, racks are drawn up to their last used slot.
pub fn wheel(hull: Icon, hull_name: &str, fitted: &[Fitted], slots: Option<Slots>) -> impl ToHtml {
    let find = move |flag, charge| {
        fitted
            .iter()
            .find(|item| item.flag == flag && item.charge == charge)
    };
    let edge = CENTER - HULL_RADIUS;

    html_lazy! {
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
                    href=(Image(hull, HULL_RADIUS * 2))
                    x=(edge)
                    y=(edge)
                    width=(HULL_RADIUS * 2)
                    height=(HULL_RADIUS * 2) {}
                @for radius in [HULL_RADIUS, RIM] {
                    circle class="fill-none stroke-line-strong"
                        cx=(CENTER)
                        cy=(CENTER)
                        r=(radius)
                        stroke-width="2" {}
                }
                @for rack in &RACKS {
                    @for (flag, at) in places(rack, rack.drawn(fitted, slots)) {
                        (well(find(flag, false), rack.band, at))
                        @if let Some(charge) = find(flag, true) {
                            (icon(charge, rack.band.inner - CHARGE_INSET, at, CHARGE_ICON))
                        }
                    }
                }
            }
            (TIP_BOX)
        }
    }
}

/// Renders a slot and the icon of the item in it.
fn well(item: Option<&Fitted>, band: &Band, angle: f64) -> impl ToHtml {
    let colours = match item {
        None if band.over_hull => "fill-bg/60 stroke-line",
        None => "fill-bg stroke-line",
        Some(item) if item.dropped => "fill-kill-surface stroke-kill",
        Some(_) if band.over_hull => "fill-bg/70 stroke-ink-muted/60",
        Some(_) => "fill-surface-alt stroke-line-strong",
    };
    let half = (band.step - band.gap) / 2.0;

    html_lazy! {
        path class=(colours) d=(sector(band.inner, band.outer, angle - half, angle + half)) {}
        @if let Some(item) = item {
            (icon(item, (band.inner + band.outer) / 2.0, angle, band.icon))
        }
    }
}

fn icon(item: &Fitted, radius: f64, angle: f64, size: u32) -> impl ToHtml {
    let (x, y) = point(radius, angle);
    let half = f64::from(size) / 2.0;
    let state = if item.dropped { "dropped" } else { "destroyed" };

    html_lazy! {
        image href=(Image(item.icon, size))
            x=(format_args!("{:.1}", x - half))
            y=(format_args!("{:.1}", y - half))
            width=(size)
            height=(size)
            aria-label={ (item.name) " (" (state) ")" }
            data-tip=(item.name) {}
    }
}
