//! Building blocks shared by the pages.

use crate::data::{Faction, Named, System};
use crate::fmt::{self, Fixed};
use crate::prelude::*;
pub use shared::components::*;

/// Renders the bar at the top of a section. What follows the heading is a
/// `Note`, then `Actions`, or neither.
#[component]
pub fn section_head<'a, R: Renderable>(heading: &'a str, children: &R) -> impl Renderable {
    maud! {
        header.flex.flex-wrap.items-center.gap-x-4.gap-y-2.border-b.border-line.px-4.py-2 {
            h2.(HEADING) { (heading) }
            (children)
        }
    }
}

/// Renders the muted text next to the heading of a `SectionHead`.
#[component]
pub fn note<R: Renderable>(children: &R) -> impl Renderable {
    maud! { span.font-mono.text-xs.text-ink-muted { (children) } }
}

/// Renders what's on the right of a `SectionHead`.
#[component]
pub fn actions<R: Renderable>(children: &R) -> impl Renderable {
    maud! { div.ml-auto.flex.flex-wrap.items-center.gap-x-4.gap-y-1 { (children) } }
}

#[component]
pub fn panel<'a, N: Renderable, R: Renderable>(
    heading: &'a str,
    note: &N,
    children: &R,
) -> impl Renderable {
    maud! {
        section {
            SectionHead heading=heading { Note { (note) } }
            (children)
        }
    }
}

/// Renders the message of a section that has nothing to list.
#[component]
pub fn empty<'a>(message: &'a str) -> impl Renderable {
    maud! { div.px-4.py-3.text-ink-muted { (message) } }
}

#[component]
pub fn detail<'a, R: Renderable>(label: &'a str, children: &R) -> impl Renderable {
    maud! {
        div.flex.gap-4.border-b.border-line-soft.px-4 ."py-1.5".last:border-0 {
            dt.w-24.shrink-0.text-ink-muted { (label) }
            dd.min-w-0.text-ink-strong { (children) }
        }
    }
}

#[component]
pub fn entity_link<H: Renderable<AttributeValue>, R: Renderable>(
    href: &H,
    children: &R,
) -> impl Renderable {
    maud! { a.text-ink-strong.hover:text-accent href=(href) { (children) } }
}

/// Returns the URL of the image to show at `px` CSS pixels.
pub fn src(icon: Icon, px: u32) -> impl Renderable<AttributeValue> {
    let src = icon.src(px);
    attribute! { "/assets/" (src.kind) "/" (src.id) "?size=" (src.size) (src.variation) }
}

/// Renders the artwork of an entity at `px` CSS pixels.
#[component]
pub fn icon_image(icon: Icon, px: u32) -> impl Renderable {
    maud! {
        img.block.shrink-0.bg-surface
            style={ "width:" (px) "px;height:" (px) "px" }
            src=(src(icon, px))
            width=(px)
            height=(px)
            alt=""
            loading="lazy"
            decoding="async";
    }
}

/// Renders a link with the small logo and name of a corporation, alliance or faction.
#[component]
pub fn affiliation<'a, H: Renderable<AttributeValue>>(
    logo: Icon,
    href: &H,
    name: &'a str,
) -> impl Renderable {
    maud! {
        a.flex.min-w-0.items-center."gap-1.5".text-xs.text-ink-muted.hover:text-accent href=(href) {
            IconImage icon=logo px=ICON_INLINE;
            span.truncate { (name) }
        }
    }
}

#[component]
pub fn corporation_link<'a>(corporation: &'a Named) -> impl Renderable {
    maud! {
        Affiliation logo=(Icon::corporation(corporation.id))
            href=(attribute! { "/corporation/" (corporation.id) })
            name=(&corporation.name);
    }
}

#[component]
pub fn alliance_link<'a>(alliance: &'a Named) -> impl Renderable {
    maud! {
        Affiliation logo=(Icon::alliance(alliance.id))
            href=(attribute! { "/alliance/" (alliance.id) })
            name=(&alliance.name);
    }
}

/// Renders the faction of an NPC, or the militia of a pilot, if it has a name.
#[component]
pub fn faction_link<'a>(faction: &'a Faction) -> impl Renderable {
    maud! {
        @if let Some(name) = &faction.name {
            // Faction logos are served from the corporation image route.
            Affiliation logo=(Icon::corporation(faction.id))
                href=(attribute! { "/faction/" (faction.id) })
                name=name;
        }
    }
}

#[component]
pub fn security(status: f64) -> impl Renderable {
    let shown = fmt::security(status);
    let colour = if shown >= 0.9 {
        "text-sec-top"
    } else if shown >= 0.5 {
        "text-sec-high"
    } else if shown > 0.0 {
        "text-sec-low"
    } else {
        "text-sec-null"
    };
    maud! { span.font-mono.font-medium.(colour) { (Fixed(shown, 1)) } }
}

/// Renders the security status, name and region of a system for use inside a line.
#[component]
pub fn system_line<'a>(system: &'a System) -> impl Renderable {
    maud! {
        @if let Some(status) = system.security {
            Security status=status; " "
        }
        @if system.known {
            a.text-ink.hover:text-accent href={ "/system/" (system.id) } { (system.name) }
        } @else {
            span.text-ink { (system.name) }
        }
        @if let Some(region) = &system.region {
            " "
            a.text-ink-muted.hover:text-accent href={ "/region/" (region.id) } {
                (region.name)
            }
        }
    }
}

/// Renders the portrait of a pilot, or an image of the ship for NPCs and structures.
#[component]
pub fn party_icon<'a>(
    character: Option<&'a Named>,
    ship: Option<&'a Named>,
    px: u32,
) -> impl Renderable {
    maud! {
        @if let Some(character) = character {
            IconImage icon=(Icon::character(character.id)) px=px;
        } @else if let Some(ship) = ship {
            IconImage icon=(Icon::of_type(ship.id)) px=px;
        } @else {
            Blank px=px;
        }
    }
}

/// Renders the name of the pilot, or of the ship, NPC or structure if there is no pilot.
///
/// A pilot's name links to their page, and the others link to `ship_href` if it's set.
#[component]
pub fn party_name<'a>(
    character: Option<&'a Named>,
    ship: Option<&'a Named>,
    unknown: &'a str,
    ship_href: Option<&'a str>,
) -> impl Renderable {
    maud! {
        @if let Some(character) = character {
            EntityLink href=(attribute! { "/character/" (character.id) }) { (character.name) }
        } @else if let (Some(ship), Some(href)) = (ship, ship_href) {
            EntityLink href=href { (ship.name) }
        } @else {
            span.text-ink-strong {
                (ship.map_or(unknown, |ship| &ship.name))
            }
        }
    }
}

/// Renders the box where the name of the icon under the mouse is shown.
#[component]
pub fn tip_box() -> impl Renderable {
    maud! {
        div.pointer-events-none.absolute.z-10 ."-translate-x-1/2"."-translate-y-full".border
            .border-line-strong.bg-surface.px-2.py-1.font-mono.text-xs.whitespace-nowrap
            .text-ink-strong hidden data-tip-box {}
    }
}

/// Renders an empty box in place of a missing icon, to keep rows aligned.
#[component]
pub fn blank(px: u32) -> impl Renderable {
    maud! {
        div.shrink-0.bg-surface style={ "width:" (px) "px;height:" (px) "px" } aria-hidden="true" {}
    }
}

/// Renders a label and its value, for the `Facts` of a `Hero`.
#[component]
pub fn fact<'a, R: Renderable>(label: &'a str, children: &R) -> impl Renderable {
    maud! {
        span {
            span.text-ink-muted { (label) " " }
            span.text-ink-strong { (children) }
        }
    }
}

/// Renders the row of `Fact`s at the bottom of a `Hero`.
#[component]
pub fn facts<R: Renderable>(children: &R) -> impl Renderable {
    maud! { div.flex.flex-wrap.gap-x-4.gap-y-1.text-xs { (children) } }
}

/// Renders the top of an entity page. `kind` is what the entity is, and the
/// children are what goes below its name, which ends with `Facts`.
#[component]
pub fn hero<'a, R: Renderable>(
    picture: Option<Icon>,
    kind: &'a str,
    id: u64,
    name: &'a str,
    stats: &'a EntityStats,
    sides: Sides,
    children: &R,
) -> impl Renderable {
    maud! {
        section.flex.flex-wrap.border-b.border-line {
            div.flex.min-w-0 ."flex-[1_1_24rem]".items-center.gap-4.p-4 {
                @if let Some(picture) = picture {
                    IconImage icon=picture px=ICON_HERO;
                }
                div.flex.min-w-0.flex-col."gap-1.5" {
                    div.font-mono.text-xs.text-ink-muted { (kind) " " (id) }
                    h1.text-2xl.font-semibold.text-ink-strong { (name) }
                    (children)
                }
            }
            StatsTable stats=stats sides=sides;
        }
    }
}

/// Renders the stats table of a `Hero`, with one row for each period.
#[component]
fn stats_table<'a>(stats: &'a EntityStats, sides: Sides) -> impl Renderable {
    let sided = sides == Sides::Both;
    let columns: &[&str] = if sided {
        &[
            "Ships destroyed",
            "Ships lost",
            "ISK destroyed",
            "ISK lost",
            "Efficiency",
        ]
    } else {
        &["Ships destroyed", "ISK destroyed"]
    };
    let periods = [
        ("All time", &stats.all_time),
        ("90 days", &stats.days_90),
        ("7 days", &stats.days_7),
    ];

    // The table goes below the name on screens that are too narrow for it to fit beside it.
    maud! {
        div.min-w-0 ."flex-[1_1_100%]".overflow-x-auto.border-l.border-line.mid:flex-none {
            table.h-full.w-full {
                thead {
                    tr {
                        td {}
                        @for column in columns {
                            th.(LABEL).border-l.border-line-soft.px-4 ."py-1.5".text-right
                                scope="col" { (column) }
                        }
                    }
                }
                tbody {
                    @for (label, totals) in periods {
                        StatsRow label=label totals=totals sided=sided;
                    }
                }
            }
        }
    }
}

const STATS_CELL: &str = "border-l border-line-soft px-4 py-1.5 text-right font-mono font-semibold";

#[component]
fn stats_row<'a>(label: &'a str, totals: &'a Totals, sided: bool) -> impl Renderable {
    maud! {
        tr.border-t.border-line-soft {
            th.(LABEL).px-4 ."py-1.5".text-left scope="row" { (label) }
            td.(STATS_CELL).text-kill { (fmt::number(totals.ships_destroyed)) }
            @if sided {
                td.(STATS_CELL).text-loss { (fmt::number(totals.ships_lost)) }
            }
            td.(STATS_CELL).text-kill { (fmt::isk(totals.isk_destroyed)) }
            @if sided {
                td.(STATS_CELL).text-loss { (fmt::isk(totals.isk_lost)) }
                td.(STATS_CELL).text-ink-strong {
                    @match totals.efficiency() {
                        Some(efficiency) => { (Fixed(efficiency * 100.0, 1)) "%" }
                        None => "-",
                    }
                }
            }
        }
    }
}

/// Renders the tag for an entity that no longer exists, which says
/// `closed` for an alliance or corporation and `deleted` for a character.
#[component]
pub fn gone_tag(how: &'static str) -> impl Renderable {
    maud! { span.(TAG).border.border-line-strong.px-1.text-ink-muted { (how) } }
}

/// Renders a link with the logo and name of a corporation or alliance, for a `Hero`.
#[component]
pub fn logo_link<H: Renderable<AttributeValue>, R: Renderable>(
    logo: Icon,
    href: &H,
    children: &R,
) -> impl Renderable {
    maud! {
        a.flex.items-center.gap-2.text-ink-strong.hover:text-accent href=(href) {
            IconImage icon=logo px=ICON_LOGO;
            span.truncate { (children) }
        }
    }
}
