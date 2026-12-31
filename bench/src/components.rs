//! Building blocks shared by the pages.

use crate::App;
use crate::data::{Faction, Named, System};
use crate::fmt;
use gaud::{Buffer, Html, Render, Text, component, html};

// Icon sizes in CSS pixels.
pub const ICON_HERO: u32 = 96;
pub const ICON_CARD: u32 = 56;
pub const ICON_ROW: u32 = 40;
pub const ICON_LOGO: u32 = 24;
pub const ICON_INLINE: u32 = 16;

// The text field and the submit button of a small form.
pub const FIELD: &str = "h-[30px] min-w-0 flex-1 border border-line-strong bg-bg px-2 font-mono text-xs \
     text-ink-strong placeholder:text-ink-muted focus:border-accent focus:outline-none";
pub const SUBMIT: &str = "h-[30px] border border-accent px-3 font-mono text-xs font-medium text-accent \
     hover:bg-accent hover:text-bg";

// Links in filters and pagers. CHIP is combined with CHIP_CHOSEN for the
// current choice, and with CHIP_CHOICE for the others.
pub const CHIP: &str = "border px-2 py-0.5 font-mono text-xs font-medium";
pub const CHIP_CHOSEN: &str = "border-accent bg-accent text-bg";
pub const CHIP_CHOICE: &str = "border-line-strong text-ink hover:border-accent hover:text-accent";

// Section headings and column labels.
pub const LABEL: &str =
    "font-mono text-[11px] font-medium uppercase tracking-[.06em] text-ink-muted";
pub const HEADING: &str =
    "font-mono text-xs font-semibold uppercase tracking-[.08em] text-ink-strong";
// Small mono tags such as SOLO or FINAL BLOW.
pub const TAG: &str = "font-mono text-[10px] font-semibold uppercase tracking-[.06em]";

/// Renders the bar at the top of a section, with `actions` on the right.
#[component]
pub fn section_head(cx: &App, heading: &str, note: Option<&str>, actions: Option<Html>) -> Html {
    html!(cx,
        header class="flex flex-wrap items-center gap-x-4 gap-y-2 border-b border-line px-4 py-2" {
            h2 class=<HEADING> { (heading) }
            @if let Some(note) = note {
                span class="font-mono text-xs text-ink-muted" { (note) }
            }
            @if let Some(actions) = &actions {
                div class="ml-auto flex flex-wrap items-center gap-x-4 gap-y-1" { (actions) }
            }
        }
    )
}

/// Renders `section_head` with a note that has markup in it.
#[component]
pub fn section_head_with(
    cx: &App,
    heading: &str,
    note: Option<Html>,
    actions: Option<Html>,
) -> Html {
    html!(cx,
        header class="flex flex-wrap items-center gap-x-4 gap-y-2 border-b border-line px-4 py-2" {
            h2 class=<HEADING> { (heading) }
            @if let Some(note) = &note {
                span class="font-mono text-xs text-ink-muted" { (note) }
            }
            @if let Some(actions) = &actions {
                div class="ml-auto flex flex-wrap items-center gap-x-4 gap-y-1" { (actions) }
            }
        }
    )
}

#[component]
pub fn panel(cx: &App, heading: &str, note: Option<&str>, body: Html) -> Html {
    html!(cx,
        section {
            @section_head(heading, note, None)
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
pub fn detail(cx: &App, label: &str, value: Html) -> Html {
    html!(cx,
        div class="flex gap-4 border-b border-line-soft px-4 py-1.5 last:border-0" {
            dt class="w-24 shrink-0 text-ink-muted" { (label) }
            dd class="min-w-0 text-ink-strong" { (value) }
        }
    )
}

/// The address of a page, which is a path with the id of an entity after
/// it, or one that's already put together.
#[derive(Clone, Copy)]
pub struct Link<'a> {
    path: &'a str,
    id: Option<u64>,
}

impl<'a> Link<'a> {
    pub fn to(path: &'a str, id: u64) -> Self {
        Link { path, id: Some(id) }
    }

    pub fn at(href: &'a str) -> Self {
        Link {
            path: href,
            id: None,
        }
    }
}

impl Render for Link<'_> {
    fn render_to(&self, buf: &mut Buffer) {
        buf.push_text(self.path);
        if let Some(id) = self.id {
            id.render_to(buf);
        }
    }
}

impl Text for Link<'_> {}

#[component]
pub fn entity_link(cx: &App, href: Link<'_>, name: &str) -> Html {
    html!(cx, a class="text-ink-strong hover:text-accent" href=(href) { (name) })
}

/// Which image of a type to request.
#[derive(Clone, Copy, PartialEq)]
pub enum TypeArt {
    Icon,
    Bp,
    Bpc,
    Relic,
    /// A 3D render, which only exists for things that can be in space.
    Render,
}

#[derive(Clone, Copy, PartialEq)]
pub enum IconKind {
    Character,
    Corporation,
    Alliance,
    Type,
}

/// Artwork for an entity, served through our own image routes.
#[derive(Clone, Copy)]
pub struct Icon {
    pub kind: IconKind,
    pub id: u64,
    pub art: TypeArt,
}

impl Icon {
    pub fn character(id: u64) -> Self {
        Icon {
            kind: IconKind::Character,
            id,
            art: TypeArt::Icon,
        }
    }

    pub fn corporation(id: u64) -> Self {
        Icon {
            kind: IconKind::Corporation,
            id,
            art: TypeArt::Icon,
        }
    }

    pub fn alliance(id: u64) -> Self {
        Icon {
            kind: IconKind::Alliance,
            id,
            art: TypeArt::Icon,
        }
    }

    pub fn of_type(id: u64) -> Self {
        Icon::art(id, TypeArt::Icon)
    }

    pub fn art(id: u64, art: TypeArt) -> Self {
        Icon {
            kind: IconKind::Type,
            id,
            art,
        }
    }

    /// Returns the URL of the image to show at `px` CSS pixels, which is the
    /// smallest size that is at least 2x, or the largest one there is.
    pub fn src(&self, px: u32) -> Src {
        let flat = self.kind == IconKind::Type && self.art != TypeArt::Render;
        let largest = if flat { 64 } else { 1024 };
        let size = [32, 64, 128, 256, 512, 1024]
            .into_iter()
            .find(|size| px * 2 <= *size && *size <= largest)
            .unwrap_or(largest);
        let kind = match self.kind {
            IconKind::Character => "characters",
            IconKind::Corporation => "corporations",
            IconKind::Alliance => "alliances",
            IconKind::Type => "types",
        };
        let variation = match self.art {
            TypeArt::Icon => "",
            TypeArt::Bp => "&variation=bp",
            TypeArt::Bpc => "&variation=bpc",
            TypeArt::Relic => "&variation=relic",
            TypeArt::Render => "&variation=render",
        };
        Src {
            kind,
            id: self.id,
            size,
            variation,
        }
    }
}

/// The URL of an image, which [`Icon::src`] returns.
pub struct Src {
    kind: &'static str,
    id: u64,
    size: u32,
    variation: &'static str,
}

impl Render for Src {
    fn render_to(&self, buf: &mut Buffer) {
        buf.push_unescaped("/assets/");
        buf.push_unescaped(self.kind);
        buf.push_unescaped("/");
        self.id.render_to(buf);
        buf.push_unescaped("?size=");
        self.size.render_to(buf);
        buf.push_text(self.variation);
    }
}

impl Text for Src {}

/// Renders the artwork of an entity at `px` CSS pixels.
#[component]
pub fn icon(cx: &App, icon: Icon, px: u32) -> Html {
    html!(cx,
        img class="block shrink-0 bg-surface"
            style={ "width:" (px) "px;height:" (px) "px" }
            src=(icon.src(px))
            width=(px)
            height=(px)
            alt=""
            loading="lazy"
            decoding="async";
    )
}

/// Renders a link with the small logo and name of a corporation, alliance or faction.
#[component]
pub fn affiliation(cx: &App, logo: Icon, href: Link<'_>, name: &str) -> Html {
    html!(cx,
        a class="flex min-w-0 items-center gap-1.5 text-xs text-ink-muted hover:text-accent" href=(href) {
            @icon(logo, ICON_INLINE)
            span class="truncate" { (name) }
        }
    )
}

#[component]
pub fn corporation(cx: &App, corporation: &Named) -> Html {
    let href = Link::to("/corporation/", corporation.id);
    html!(cx, @affiliation(Icon::corporation(corporation.id), href, &corporation.name))
}

#[component]
pub fn alliance(cx: &App, alliance: &Named) -> Html {
    let href = Link::to("/alliance/", alliance.id);
    html!(cx, @affiliation(Icon::alliance(alliance.id), href, &alliance.name))
}

/// Renders the faction of an NPC, or the militia of a pilot, if it has a name.
#[component]
pub fn faction(cx: &App, faction: &Faction) -> Html {
    html!(cx,
        @if let Some(name) = &faction.name {
            // Faction logos are served from the corporation image route.
            @affiliation(Icon::corporation(faction.id), Link::to("/faction/", faction.id), name)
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
    html!(cx, span.font-mono.font-medium.(colour) { (format_args!("{shown:.1}")) })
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
            @entity_link(Link::to("/character/", character.id), &character.name)
        } @else if let (Some(ship), Some(href)) = (ship, ship_href) {
            @entity_link(Link::at(href), &ship.name)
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
pub fn fact(cx: &App, label: &str, value: Html) -> Html {
    html!(cx,
        span {
            span class="text-ink-muted" { (label) " " }
            span class="text-ink-strong" { (value) }
        }
    )
}

/// Renders the top of an entity page. `stats` is the table from `entity_stats`.
#[component]
pub fn hero(
    cx: &App,
    picture: Option<Icon>,
    kind: &str,
    name: &str,
    lines: Option<Html>,
    facts: Option<Html>,
    stats: Html,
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
                    (lines)
                    div class="flex flex-wrap gap-x-4 gap-y-1 text-xs" { (facts) }
                }
            }
            (stats)
        }
    )
}

#[derive(Clone, Copy)]
pub struct Totals {
    pub ships_destroyed: u64,
    pub ships_lost: u64,
    pub isk_destroyed: f64,
    pub isk_lost: f64,
}

impl Totals {
    pub fn efficiency(&self) -> Option<f64> {
        let total = self.isk_destroyed + self.isk_lost;
        (total > 0.0).then(|| self.isk_destroyed / total)
    }
}

pub struct EntityStats {
    pub all_time: Totals,
    pub days_90: Totals,
    pub days_7: Totals,
}

/// Renders the stats table of `hero`, with one row for each period.
///
/// `sided` is false for systems and regions, which don't have losses or an efficiency.
#[component]
pub fn entity_stats(cx: &App, stats: &EntityStats, sided: bool) -> Html {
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

const STATS_CELL: &str = "border-l border-line-soft px-4 py-1.5 text-right font-mono font-semibold";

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
                        Some(efficiency) => (format_args!("{:.1}%", efficiency * 100.0)),
                        None => "-",
                    }
                }
            }
        }
    )
}

/// Renders the tag for an alliance or corporation that no longer exists.
#[component]
pub fn closed_tag(cx: &App) -> Html {
    html!(cx, span class={ <TAG> " border border-line-strong px-1 text-ink-muted" } { "closed" })
}

/// Renders the tag for a character that has been deleted.
#[component]
pub fn deleted_tag(cx: &App) -> Html {
    html!(cx, span class={ <TAG> " border border-line-strong px-1 text-ink-muted" } { "deleted" })
}

/// Renders a link with the logo and name of a corporation or alliance, for `hero`.
#[component]
pub fn logo_link(cx: &App, logo: Icon, href: &str, name: &str) -> Html {
    html!(cx,
        a class="flex items-center gap-2 text-ink-strong hover:text-accent" href=(href) {
            @icon(logo, ICON_LOGO)
            span class="truncate" { (name) }
        }
    )
}
