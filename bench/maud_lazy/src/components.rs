//! Building blocks shared by the pages.

use crate::fmt::{self, Isk, Number};
use maud::{Html, Output, ToHtml, html, html_lazy};
pub use shared::components::*;
use shared::data::{Faction, Named, System};
use std::fmt::Arguments;

/// Renders the bar at the top of a section. What follows the heading is a
/// `note`, then `actions`, or neither.
pub fn section_head(heading: impl ToHtml, rest: impl ToHtml) -> impl ToHtml {
    html_lazy! {
        header class="flex flex-wrap items-center gap-x-4 gap-y-2 border-b border-line px-4 py-2" {
            h2 class=(HEADING) { (heading) }
            (rest)
        }
    }
}

/// Renders the muted text next to the heading of a `section_head`.
pub fn note(note: impl ToHtml) -> impl ToHtml {
    html_lazy! {
        span class="font-mono text-xs text-ink-muted" { (note) }
    }
}

/// Renders what's on the right of a `section_head`, if there is anything.
pub fn actions(actions: Option<impl ToHtml>) -> impl ToHtml {
    html_lazy! {
        @if let Some(actions) = &actions {
            div class="ml-auto flex flex-wrap items-center gap-x-4 gap-y-1" { (actions) }
        }
    }
}

pub fn panel(heading: &str, about: impl ToHtml, body: impl ToHtml) -> impl ToHtml {
    html_lazy! {
        section {
            (section_head(heading, note(&about)))
            (body)
        }
    }
}

/// Renders the message of a section that has nothing to list.
pub fn empty(message: &str) -> impl ToHtml {
    html_lazy! {
        div class="px-4 py-3 text-ink-muted" { (message) }
    }
}

pub fn detail(label: &str, value: impl ToHtml) -> impl ToHtml {
    html_lazy! {
        div class="flex gap-4 border-b border-line-soft px-4 py-1.5 last:border-0" {
            dt class="w-24 shrink-0 text-ink-muted" { (label) }
            dd class="min-w-0 text-ink-strong" { (value) }
        }
    }
}

pub fn entity_link(href: Arguments<'_>, name: impl ToHtml) -> impl ToHtml {
    html_lazy! {
        a class="text-ink-strong hover:text-accent" href=(href) { (name) }
    }
}

/// The URL of the image to show for an icon at some number of CSS pixels.
pub struct Image(pub Icon, pub u32);

impl ToHtml for Image {
    fn append_html_to(&self, output: &mut Output) {
        let src = self.0.src(self.1);
        output.push(format_args!(
            "/assets/{}/{}?size={}{}",
            src.kind, src.id, src.size, src.variation
        ));
    }
}

/// Renders the artwork of an entity at `px` CSS pixels.
pub fn icon(icon: Icon, px: u32) -> impl ToHtml {
    html_lazy! {
        img class="block shrink-0 bg-surface"
            style={ "width:" (px) "px;height:" (px) "px" }
            src=(Image(icon, px))
            width=(px)
            height=(px)
            alt=""
            loading="lazy"
            decoding="async";
    }
}

/// Renders a link with the small logo and name of a corporation, alliance or faction.
pub fn affiliation(logo: Icon, href: Arguments<'_>, name: &str) -> impl ToHtml {
    html_lazy! {
        a class="flex min-w-0 items-center gap-1.5 text-xs text-ink-muted hover:text-accent" href=(href) {
            (icon(logo, ICON_INLINE))
            span class="truncate" { (name) }
        }
    }
}

pub fn corporation(corporation: &Named) -> impl ToHtml {
    let Named { id, name } = corporation;
    html_lazy! {
        (affiliation(Icon::corporation(*id), format_args!("/corporation/{id}"), name))
    }
}

pub fn alliance(alliance: &Named) -> impl ToHtml {
    let Named { id, name } = alliance;
    html_lazy! {
        (affiliation(Icon::alliance(*id), format_args!("/alliance/{id}"), name))
    }
}

/// Renders the faction of an NPC, or the militia of a pilot, if it has a name.
pub fn faction(faction: &Faction) -> impl ToHtml {
    let id = faction.id;
    html_lazy! {
        @if let Some(name) = &faction.name {
            // Faction logos are served from the corporation image route.
            (affiliation(Icon::corporation(id), format_args!("/faction/{id}"), name))
        }
    }
}

pub fn security(status: f64) -> impl ToHtml {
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
    html_lazy! {
        span.font-mono.font-medium.(colour) { (format_args!("{shown:.1}")) }
    }
}

/// Renders the security status, name and region of a system for use inside a line.
pub fn system(system: &System) -> impl ToHtml {
    html_lazy! {
        @if let Some(status) = system.security {
            (security(status)) " "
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
    }
}

/// Renders the portrait of a pilot, or an image of the ship for NPCs and structures.
pub fn party_icon(character: Option<&Named>, ship: Option<&Named>, px: u32) -> impl ToHtml {
    html_lazy! {
        @match (character, ship) {
            (Some(character), _) => (icon(Icon::character(character.id), px)),
            (None, Some(ship)) => (icon(Icon::of_type(ship.id), px)),
            (None, None) => (blank(px)),
        }
    }
}

/// Renders the name of the pilot, or of the ship, NPC or structure if there is no pilot.
///
/// A pilot's name links to their page, and the others link to `ship_href` if it's set.
pub fn party_name(
    character: Option<&Named>,
    ship: Option<&Named>,
    unknown: &str,
    ship_href: Option<&str>,
) -> impl ToHtml {
    html_lazy! {
        @if let Some(character) = character {
            (entity_link(format_args!("/character/{}", character.id), &character.name))
        } @else if let (Some(ship), Some(href)) = (ship, ship_href) {
            (entity_link(format_args!("{href}"), &ship.name))
        } @else {
            span class="text-ink-strong" { (ship.map_or(unknown, |ship| &ship.name)) }
        }
    }
}

/// The box where the name of the icon under the mouse is shown.
pub const TIP_BOX: Html = html! {
    div class="pointer-events-none absolute z-10 -translate-x-1/2 -translate-y-full \
               border border-line-strong bg-surface px-2 py-1 font-mono text-xs \
               whitespace-nowrap text-ink-strong"
        hidden
        data-tip-box {}
};

/// Renders an empty box in place of a missing icon, to keep rows aligned.
pub fn blank(px: u32) -> impl ToHtml {
    html_lazy! {
        div class="shrink-0 bg-surface"
            style={ "width:" (px) "px;height:" (px) "px" }
            aria-hidden="true" {}
    }
}

/// Renders a label and its value, for the `facts` of `hero`.
pub fn fact(label: &str, value: impl ToHtml) -> impl ToHtml {
    html_lazy! {
        span {
            span class="text-ink-muted" { (label) " " }
            span class="text-ink-strong" { (value) }
        }
    }
}

/// Renders the row of `fact`s at the bottom of a `hero`.
pub fn facts(facts: impl ToHtml) -> impl ToHtml {
    html_lazy! {
        div class="flex flex-wrap gap-x-4 gap-y-1 text-xs" { (facts) }
    }
}

/// Renders the top of an entity page. `kind` is what the entity is and its
/// ID, and `about` is what goes below the name, which ends with `facts`.
pub fn hero(
    picture: Option<Icon>,
    kind: Arguments<'_>,
    name: &str,
    stats: &EntityStats,
    sides: Sides,
    about: impl ToHtml,
) -> impl ToHtml {
    html_lazy! {
        section class="flex flex-wrap border-b border-line" {
            div class="flex min-w-0 flex-[1_1_24rem] items-center gap-4 p-4" {
                @if let Some(picture) = picture {
                    (icon(picture, ICON_HERO))
                }
                div class="flex min-w-0 flex-col gap-1.5" {
                    div class="font-mono text-xs text-ink-muted" { (kind) }
                    h1 class="text-2xl font-semibold text-ink-strong" { (name) }
                    (about)
                }
            }
            (entity_stats(stats, sides))
        }
    }
}

/// Renders the stats table of `hero`, with one row for each period.
fn entity_stats(stats: &EntityStats, sides: Sides) -> impl ToHtml {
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

    // The table goes below the name on screens that are too narrow for it to fit beside it.
    html_lazy! {
        div class="min-w-0 flex-[1_1_100%] overflow-x-auto border-l border-line mid:flex-none" {
            table class="h-full w-full" {
                thead {
                    tr {
                        td {}
                        @for column in columns {
                            th class={ (LABEL) " border-l border-line-soft px-4 py-1.5 text-right" }
                                scope="col" { (column) }
                        }
                    }
                }
                tbody {
                    (stats_row("All time", &stats.all_time, sided))
                    (stats_row("90 days", &stats.days_90, sided))
                    (stats_row("7 days", &stats.days_7, sided))
                }
            }
        }
    }
}

const STATS_CELL: &str = "border-l border-line-soft px-4 py-1.5 text-right font-mono font-semibold";

fn stats_row(label: &str, totals: &Totals, sided: bool) -> impl ToHtml {
    html_lazy! {
        tr class="border-t border-line-soft" {
            th class={ (LABEL) " px-4 py-1.5 text-left" } scope="row" { (label) }
            td.(STATS_CELL).text-kill { (Number(totals.ships_destroyed)) }
            @if sided {
                td.(STATS_CELL).text-loss { (Number(totals.ships_lost)) }
            }
            td.(STATS_CELL).text-kill { (Isk(totals.isk_destroyed)) }
            @if sided {
                td.(STATS_CELL).text-loss { (Isk(totals.isk_lost)) }
                td.(STATS_CELL).text-ink-strong {
                    @match totals.efficiency() {
                        Some(efficiency) => (format_args!("{:.1}%", efficiency * 100.0)),
                        None => "-",
                    }
                }
            }
        }
    }
}

/// Renders the tag for an entity that no longer exists, which says
/// `closed` for an alliance or corporation and `deleted` for a character.
pub fn gone_tag(how: &str) -> impl ToHtml {
    html_lazy! {
        span class={ (TAG) " border border-line-strong px-1 text-ink-muted" } { (how) }
    }
}

/// Renders a link with the logo and name of a corporation or alliance, for `hero`.
pub fn logo_link(logo: Icon, href: Arguments<'_>, name: impl ToHtml) -> impl ToHtml {
    html_lazy! {
        a class="flex items-center gap-2 text-ink-strong hover:text-accent" href=(href) {
            (icon(logo, ICON_LOGO))
            span class="truncate" { (name) }
        }
    }
}

/// Writes the name of an entity, or its ID if it hasn't been fetched yet.
pub fn name_or_id(name: Option<&str>, id: u64) -> impl ToHtml {
    html_lazy! {
        @match name {
            Some(name) => (name),
            None => { "#" (id) }
        }
    }
}
