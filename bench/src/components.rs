//! Building blocks shared by the pages.

use crate::App;
use crate::data::{Faction, Named, System};
use crate::fmt;
use gaud::{Escaped, Fixed, Html, LazyText, Node, Text, component, escaped, html, text};
pub use shared::components::*;

// The text field and the submit button of a small form.
pub const FIELD: Escaped = escaped!(
    "h-[30px] min-w-0 flex-1 border border-line-strong bg-bg px-2 font-mono text-xs \
     text-ink-strong placeholder:text-ink-muted focus:border-accent focus:outline-none"
);
pub const SUBMIT: Escaped = escaped!(
    "h-[30px] border border-accent px-3 font-mono text-xs font-medium text-accent \
     hover:bg-accent hover:text-bg"
);

// Links in filters and pagers. CHIP is combined with CHIP_CHOSEN for the
// current choice, and with CHIP_CHOICE for the others.
pub const CHIP: Escaped = escaped!("border px-2 py-0.5 font-mono text-xs font-medium");
pub const CHIP_CHOSEN: Escaped = escaped!("border-accent bg-accent text-bg");
pub const CHIP_CHOICE: Escaped =
    escaped!("border-line-strong text-ink hover:border-accent hover:text-accent");

// Section headings and column labels.
pub const LABEL: Escaped =
    escaped!("font-mono text-[11px] font-medium uppercase tracking-[.06em] text-ink-muted");
pub const HEADING: Escaped =
    escaped!("font-mono text-xs font-semibold uppercase tracking-[.08em] text-ink-strong");
// Small mono tags such as SOLO or FINAL BLOW.
pub const TAG: Escaped = escaped!("font-mono text-[10px] font-semibold uppercase tracking-[.06em]");

/// Renders the bar at the top of a section. What follows the heading is a
/// `note`, then `actions`, or neither.
#[component]
pub fn section_head(cx: &App, heading: &str, rest: &Html) -> Html {
    html!(cx,
        header class="flex flex-wrap items-center gap-x-4 gap-y-2 border-b border-line px-4 py-2" {
            h2 class=<HEADING> { (heading) }
            (rest)
        }
    )
}

/// Renders the muted text next to the heading of a `section_head`.
#[component]
pub fn note(cx: &App, note: &Html) -> Html {
    html!(cx, span class="font-mono text-xs text-ink-muted" { (note) })
}

/// Renders what's on the right of a `section_head`, if there is anything.
#[component]
pub fn actions(cx: &App, actions: Option<&Html>) -> Html {
    html!(cx,
        @if let Some(actions) = &actions {
            div class="ml-auto flex flex-wrap items-center gap-x-4 gap-y-1" { (actions) }
        }
    )
}

#[component]
pub fn panel(cx: &App, heading: &str, note: Option<Node>, body: &Html) -> Html {
    html!(cx,
        section {
            @section_head(heading) {
                @if let Some(note) = note { @self::note { (note) } }
            }
            (body)
        }
    )
}

/// Renders the message of a section that has nothing to list.
#[component]
pub fn empty(cx: &App, message: &str) -> Html {
    html!(cx, div class="px-4 py-3 text-ink-muted" { (message) })
}

#[component]
pub fn detail(cx: &App, label: &str, value: &Html) -> Html {
    html!(cx,
        div class="flex gap-4 border-b border-line-soft px-4 py-1.5 last:border-0" {
            dt class="w-24 shrink-0 text-ink-muted" { (label) }
            dd class="min-w-0 text-ink-strong" { (value) }
        }
    )
}

#[component]
pub fn entity_link(cx: &App, href: LazyText, name: LazyText) -> Html {
    html!(cx, a class="text-ink-strong hover:text-accent" href=(href) { (name) })
}

/// Returns the URL of the image to show at `px` CSS pixels.
pub fn src(icon: Icon, px: u32) -> impl Text {
    let src = icon.src(px);
    text!(move "/assets/" (src.kind) "/" (src.id) "?size=" (src.size) (src.variation))
}

/// Renders the artwork of an entity at `px` CSS pixels.
#[component]
pub fn icon(cx: &App, icon: Icon, px: u32) -> Html {
    html!(cx,
        img class="block shrink-0 bg-surface"
            style={ "width:" (px) "px;height:" (px) "px" }
            src=(src(icon, px))
            width=(px)
            height=(px)
            alt=""
            loading="lazy"
            decoding="async";
    )
}

/// Renders a link with the small logo and name of a corporation, alliance or faction.
#[component]
pub fn affiliation(cx: &App, logo: Icon, href: LazyText, name: LazyText) -> Html {
    html!(cx,
        a class="flex min-w-0 items-center gap-1.5 text-xs text-ink-muted hover:text-accent" href=(href) {
            @icon(logo, ICON_INLINE)
            span class="truncate" { (name) }
        }
    )
}

#[component]
pub fn corporation(cx: &App, corporation: &Named) -> Html {
    html!(cx,
        @affiliation(
            Icon::corporation(corporation.id),
            text!("/corporation/" (corporation.id)),
            &corporation.name,
        )
    )
}

#[component]
pub fn alliance(cx: &App, alliance: &Named) -> Html {
    html!(cx,
        @affiliation(Icon::alliance(alliance.id), text!("/alliance/" (alliance.id)), &alliance.name)
    )
}

/// Renders the faction of an NPC, or the militia of a pilot, if it has a name.
#[component]
pub fn faction(cx: &App, faction: &Faction) -> Html {
    html!(cx,
        @if let Some(name) = &faction.name {
            // Faction logos are served from the corporation image route.
            @affiliation(Icon::corporation(faction.id), text!("/faction/" (faction.id)), name)
        }
    )
}

#[component]
pub fn security(cx: &App, status: f64) -> Html {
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
    html!(cx, span.font-mono.font-medium.(colour) { (Fixed(shown, 1)) })
}

/// Renders the security status, name and region of a system for use inside a line.
#[component]
pub fn system(cx: &App, system: &System) -> Html {
    html!(cx,
        @if let Some(status) = system.security {
            @security(status) " "
        }
        @if system.known {
            a class="text-ink hover:text-accent" href={ "/system/" (system.id) } { (system.name) }
        } @else {
            span class="text-ink" { (system.name) }
        }
        @if let Some(region) = &system.region {
            " "
            a class="text-ink-muted hover:text-accent" href={ "/region/" (region.id) } {
                (region.name)
            }
        }
    )
}

/// Renders the portrait of a pilot, or an image of the ship for NPCs and structures.
#[component]
pub fn party_icon(cx: &App, character: Option<&Named>, ship: Option<&Named>, px: u32) -> Html {
    html!(cx,
        @if let Some(character) = character {
            @icon(Icon::character(character.id), px)
        } @else if let Some(ship) = ship {
            @icon(Icon::of_type(ship.id), px)
        } @else {
            @blank(px)
        }
    )
}

/// Renders the name of the pilot, or of the ship, NPC or structure if there is no pilot.
///
/// A pilot's name links to their page, and the others link to `ship_href` if it's set.
#[component]
pub fn party_name(
    cx: &App,
    character: Option<&Named>,
    ship: Option<&Named>,
    unknown: &str,
    ship_href: Option<&str>,
) -> Html {
    html!(cx,
        @if let Some(character) = character {
            @entity_link(text!("/character/" (character.id)), &character.name)
        } @else if let (Some(ship), Some(href)) = (ship, ship_href) {
            @entity_link(text!((href)), &ship.name)
        } @else {
            span class="text-ink-strong" {
                @match ship {
                    Some(ship) => (ship.name),
                    None => (unknown),
                }
            }
        }
    )
}

/// Renders the box where the name of the icon under the mouse is shown.
#[component]
pub fn tip_box(cx: &App) -> Html {
    html!(cx,
        div class="pointer-events-none absolute z-10 -translate-x-1/2 -translate-y-full \
                   border border-line-strong bg-surface px-2 py-1 font-mono text-xs \
                   whitespace-nowrap text-ink-strong"
            hidden
            data-tip-box {}
    )
}

/// Renders an empty box in place of a missing icon, to keep rows aligned.
#[component]
pub fn blank(cx: &App, px: u32) -> Html {
    html!(cx,
        div class="shrink-0 bg-surface"
            style={ "width:" (px) "px;height:" (px) "px" }
            aria-hidden="true" {}
    )
}

/// Renders a label and its value, for the `facts` of `hero`.
#[component]
pub fn fact(cx: &App, label: &str, value: &Html) -> Html {
    html!(cx,
        span {
            span class="text-ink-muted" { (label) " " }
            span class="text-ink-strong" { (value) }
        }
    )
}

/// Renders the row of `fact`s at the bottom of a `hero`.
#[component]
pub fn facts(cx: &App, facts: &Html) -> Html {
    html!(cx, div class="flex flex-wrap gap-x-4 gap-y-1 text-xs" { (facts) })
}

/// Renders the top of an entity page. `kind` is what the entity is and its
/// ID, and `about` is what goes below the name, which ends with `facts`.
#[component]
pub fn hero(
    cx: &App,
    picture: Option<Icon>,
    kind: LazyText,
    name: &str,
    stats: &EntityStats,
    sides: Sides,
    about: &Html,
) -> Html {
    html!(cx,
        section class="flex flex-wrap border-b border-line" {
            div class="flex min-w-0 flex-[1_1_24rem] items-center gap-4 p-4" {
                @if let Some(picture) = picture {
                    @icon(picture, ICON_HERO)
                }
                div class="flex min-w-0 flex-col gap-1.5" {
                    div class="font-mono text-xs text-ink-muted" { (kind) }
                    h1 class="text-2xl font-semibold text-ink-strong" { (name) }
                    (about)
                }
            }
            @entity_stats(stats, sides)
        }
    )
}

/// Renders the stats table of `hero`, with one row for each period.
#[component]
fn entity_stats(cx: &App, stats: &EntityStats, sides: Sides) -> Html {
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
        ("All time", stats.all_time),
        ("90 days", stats.days_90),
        ("7 days", stats.days_7),
    ];

    // The table goes below the name on screens that are too narrow for it to fit beside it.
    html!(cx,
        div class="min-w-0 flex-[1_1_100%] overflow-x-auto border-l border-line mid:flex-none" {
            table class="h-full w-full" {
                thead {
                    tr {
                        td {}
                        @for column in columns {
                            th class={ <LABEL> " border-l border-line-soft px-4 py-1.5 text-right" }
                                scope="col" { (column) }
                        }
                    }
                }
                tbody {
                    @for (label, totals) in &periods {
                        @stats_row(label, totals, sided)
                    }
                }
            }
        }
    )
}

const STATS_CELL: Escaped =
    escaped!("border-l border-line-soft px-4 py-1.5 text-right font-mono font-semibold");

#[component]
fn stats_row(cx: &App, label: &str, totals: &Totals, sided: bool) -> Html {
    html!(cx,
        tr class="border-t border-line-soft" {
            th class={ <LABEL> " px-4 py-1.5 text-left" } scope="row" { (label) }
            td.<STATS_CELL>.text-kill { (fmt::number(totals.ships_destroyed)) }
            @if sided {
                td.<STATS_CELL>.text-loss { (fmt::number(totals.ships_lost)) }
            }
            td.<STATS_CELL>.text-kill { (fmt::isk(totals.isk_destroyed)) }
            @if sided {
                td.<STATS_CELL>.text-loss { (fmt::isk(totals.isk_lost)) }
                td.<STATS_CELL>.text-ink-strong {
                    @match totals.efficiency() {
                        Some(efficiency) => { (Fixed(efficiency * 100.0, 1)) "%" }
                        None => "-",
                    }
                }
            }
        }
    )
}

/// Renders the tag for an entity that no longer exists, which says
/// `closed` for an alliance or corporation and `deleted` for a character.
#[component]
pub fn gone_tag(cx: &App, how: &str) -> Html {
    html!(cx, span class={ <TAG> " border border-line-strong px-1 text-ink-muted" } { (how) })
}

/// Renders a link with the logo and name of a corporation or alliance, for `hero`.
#[component]
pub fn logo_link(cx: &App, logo: Icon, href: LazyText, name: LazyText) -> Html {
    html!(cx,
        a class="flex items-center gap-2 text-ink-strong hover:text-accent" href=(href) {
            @icon(logo, ICON_LOGO)
            span class="truncate" { (name) }
        }
    )
}
