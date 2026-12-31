//! Renders the page of a killmail.

use super::eft;
use super::fitting::{self, Fitted};
use super::inventory::{self, Item};
use super::shown::{Attacker, Killmail, Party};
use crate::components::{self, ICON_HERO, Icon, LABEL, TAG};
use crate::{App, fmt};
use gaud::{Html, component, html};

// Icon sizes of item rows. The smaller one is for loaded charges.
const ICON_ITEM: u32 = 32;
const ICON_CHARGE: u32 = 24;
// The size of attacker portraits and ships.
const ICON_ATTACKER: u32 = 64;

const MONO: &str = "font-mono";
const ACTION: &str = "border border-line-strong px-2 py-0.5 font-mono text-xs font-medium text-ink \
     hover:border-accent hover:text-accent";
const ITEM_GRID: &str =
    "grid grid-cols-[2rem_minmax(0,1fr)_3.5rem_5.25rem_5.25rem] items-center gap-3 px-4";

#[component]
pub fn render(cx: &App, killmail: &Killmail) -> Html {
    // The items to show on the fitting wheel, including loaded charges.
    let fitted: Vec<Fitted> = killmail
        .items
        .iter()
        .filter(|item| item.slot.on_rack())
        .map(|item| Fitted {
            flag: item.flag,
            name: &item.name,
            icon: Icon::art(item.type_id, item.art),
            dropped: item.dropped,
            charge: item.loaded,
        })
        .collect();

    html!(cx,
        div class="grid items-start lg:grid-cols-[minmax(0,1fr)_28rem]" {
            div class="min-w-0 border-line lg:border-r" {
                section class="flex flex-wrap border-b border-line" {
                    div class="max-w-full p-4" {
                        @fitting::wheel(killmail.hull, &killmail.ship.name, &fitted, killmail.slots)
                    }
                    @victim(killmail)
                }
                @items_panel(killmail)
            }
            @attackers_panel(killmail)
        }
    )
}

#[component]
fn victim(cx: &App, killmail: &Killmail) -> Html {
    let victim = &killmail.victim;
    let dotlan = format!(
        "https://evemaps.dotlan.net/system/{}",
        killmail.system.name.replace(' ', "_")
    );
    let pilot = match &victim.character {
        Some(character) => &character.name,
        None => &killmail.ship.name,
    };

    html!(cx,
        div class="flex min-w-0 flex-[1_1_20rem] flex-col border-line md:border-l" {
            div class="flex gap-3.5 border-b border-line p-4" {
                // Structures, starbases and customs offices have no pilot.
                @components::party_icon(victim.character.as_ref(), Some(&killmail.ship), ICON_HERO)
                div class="flex min-w-0 flex-col gap-1.5" {
                    div class="font-mono text-xs text-ink-muted" { "kill " (killmail.id) }
                    h1 class="truncate text-[22px] font-semibold" {
                        @components::party_name(
                            victim.character.as_ref(),
                            Some(&killmail.ship),
                            "Unknown pilot",
                            killmail.ship_href.as_deref(),
                        )
                    }
                    @if let Some(corporation) = &victim.corporation {
                        @components::logo_link(
                            Icon::corporation(corporation.id),
                            &format!("/corporation/{}", corporation.id),
                            &corporation.name,
                        )
                    }
                    @if let Some(alliance) = &victim.alliance {
                        @components::logo_link(
                            Icon::alliance(alliance.id),
                            &format!("/alliance/{}", alliance.id),
                            &alliance.name,
                        )
                    }
                    @if let Some(faction) = &victim.faction {
                        @components::faction(faction)
                    }
                }
            }
            dl {
                @components::detail("Ship") {
                    @if let Some(href) = &killmail.ship_href {
                        @components::entity_link(components::Link::at(href), &killmail.ship.name)
                    } @else {
                        (killmail.ship.name)
                    }
                    @if let Some(group) = &killmail.ship_group {
                        " "
                        @if let Some(href) = &killmail.ship_group_href {
                            a class="text-ink-muted hover:text-accent" href=(href) { (group) }
                        } @else {
                            span class="text-ink-muted" { (group) }
                        }
                    }
                }
                @components::detail("System") { @components::system(&killmail.system) }
                @if let Some(location) = &killmail.location {
                    @components::detail("Location") {
                        (location.name)
                        span class="font-mono text-xs text-ink-muted" {
                            " " (fmt::distance(location.distance))
                        }
                    }
                }
                @components::detail("Time") { span class=<MONO> { (fmt::timestamp(killmail.time)) } }
                @components::detail("Damage") {
                    span class=<MONO> { (fmt::number(killmail.damage_taken)) }
                }
                @components::detail("Attackers") { span class=<MONO> { (killmail.attacker_count) } }
                @if let Some(war_id) = killmail.war_id {
                    @components::detail("War") { span class=<MONO> { (war_id) } }
                }
            }
            div class="mt-auto" {
                @if let Some(worth) = &killmail.worth {
                    div class="flex border-t border-line" {
                        @value("Total", worth.dropped + worth.destroyed, "text-accent")
                        @value("Destroyed", worth.destroyed, "text-loss")
                        @value("Dropped", worth.dropped, "text-kill")
                    }
                }
                div class="flex flex-wrap gap-1 border-t border-line px-4 py-2" {
                    // The script copies `data-copy` on click.
                    button class=<ACTION>
                        type="button"
                        data-copy=(eft::export(&killmail.ship.name, pilot, &killmail.items, killmail.slots)) {
                        "copy EFT"
                    }
                    a class=<ACTION>
                        href={ "https://esi.evetech.net/killmails/" (killmail.id) "/" (killmail.hash) "/" } {
                        "ESI json"
                    }
                    a class=<ACTION> href=(dotlan) { "dotlan" }
                }
            }
        }
    )
}

/// Renders one of the totals of what the kill was worth.
#[component]
fn value(cx: &App, label: &str, value: f64, colour: &str) -> Html {
    html!(cx,
        div class="flex-1 border-r border-line px-4 py-2.5 last:border-r-0" {
            div class=<LABEL> { (label) }
            span."mt-0.5 block font-mono text-[15px]".(colour) { (fmt::isk(value)) }
        }
    )
}

/// Renders the hull and the items, grouped by slot.
#[component]
fn items_panel(cx: &App, killmail: &Killmail) -> Html {
    let (dropped, destroyed) = inventory::tally(&killmail.items);
    let subtitle = format!(
        "{} dropped - {} destroyed",
        fmt::number(dropped),
        fmt::number(destroyed)
    );
    let rows: Vec<&Item> = std::iter::once(&killmail.hull_row)
        .chain(&killmail.items)
        .collect();

    html!(cx,
        @components::panel("Items", Some(&subtitle)) {
            div class="overflow-x-auto" {
                div class="min-w-[32rem]" {
                    // The items are already sorted by slot.
                    @for group in rows.chunk_by(|a, b| a.slot == b.slot) {
                        @item_group(group)
                    }
                }
            }
        }
    )
}

/// Renders the items of a slot under a heading with their total value.
#[component]
fn item_group(cx: &App, items: &[&Item]) -> Html {
    let total = inventory::worth(items);

    html!(cx,
        section {
            h3 class={ <LABEL> " flex justify-between gap-3 border-b border-line-soft bg-surface px-4 py-1.5" } {
                (items[0].slot.heading())
                @if total > 0.0 {
                    span class="tracking-normal normal-case" { (fmt::isk(total)) }
                }
            }
            ul {
                @for item in items {
                    li { @item_row(item) }
                }
            }
        }
    )
}

#[component]
fn item_row(cx: &App, item: &Item) -> Html {
    html!(cx,
        div.<ITEM_GRID>."border-b border-line-soft"."h-[30px]"[item.loaded]."h-[38px]"[!item.loaded] {
            div class="flex justify-center" {
                @components::icon(
                    Icon::art(item.type_id, item.art),
                    if item.loaded { ICON_CHARGE } else { ICON_ITEM },
                )
            }
            span.truncate.text-ink[item.loaded].text-ink-strong[!item.loaded] { (item.name) }
            // The quantity is hidden if it's 1, or 0, which is what loaded charges have.
            span class="text-right font-mono text-xs" {
                @if item.quantity > 1 { "x" (fmt::number(item.quantity)) }
            }
            @if item.dropped {
                span class={ <TAG> " text-kill" } { "dropped" }
            } @else {
                span class={ <TAG> " text-loss" } { "destroyed" }
            }
            // A value of zero is hidden. It means the item has no price or isn't counted.
            span class="text-right font-mono text-ink-strong" {
                @if let Some(value) = item.value.filter(|value| *value > 0.0) { (fmt::isk(value)) }
            }
        }
        @if !item.contents.is_empty() {
            ul class="ml-8 border-l border-line" {
                @for content in &item.contents {
                    li { @item_row(content) }
                }
            }
        }
    )
}

/// Renders the attackers ordered by damage, with a link to load the rest if there are more.
#[component]
fn attackers_panel(cx: &App, killmail: &Killmail) -> Html {
    let (attackers, total) = (&killmail.attackers, killmail.attacker_count);
    let everyone = format!("/kill/{}?attackers=all", killmail.id);

    html!(cx,
        @components::panel("Attackers", Some(&format!("{total} on the killmail"))) {
            @if attackers.is_empty() {
                @components::empty("No attackers recorded.")
            } @else {
                @attacker_list(attackers, killmail.damage_taken, true)
                @if total > attackers.len() {
                    // htmx replaces the link with the rest of the list. Without htmx it opens
                    // a page with all of them.
                    a class="block border-b border-line-soft px-4 py-2 font-mono text-xs text-accent \
                             hover:text-accent-strong"
                        href=(everyone)
                        hx-get={ "/_/kill/" (killmail.id) "/attackers" }
                        hx-push-url=(everyone)
                        hx-swap="outerHTML"
                        // Ignore more clicks while loading, since each would render the whole
                        // list again.
                        hx-sync="this:drop" { "list all attackers" }
                }
            }
        }
    )
}

/// Renders a list of attackers. `leading` means that the first one did the most damage.
#[component]
pub fn attacker_list(cx: &App, attackers: &[Attacker], damage_taken: u64, leading: bool) -> Html {
    html!(cx,
        ul {
            @for (position, attacker) in attackers.iter().enumerate() {
                li { @attacker_row(attacker, damage_taken, leading && position == 0) }
            }
        }
    )
}

#[component]
fn attacker_row(cx: &App, attacker: &Attacker, damage_taken: u64, top: bool) -> Html {
    let party = &attacker.party;
    // If there is no pilot, the ship is already used as the picture and name of the row.
    let flown = attacker.ship.as_ref().filter(|_| party.character.is_some());
    // ESI uses the ship as the weapon if it has no weapon to report.
    let weapon = attacker.weapon.as_ref().filter(|weapon| {
        attacker
            .ship
            .as_ref()
            .is_none_or(|ship| ship.id != weapon.id)
    });
    // This is the share of the damage the victim took, not of what all attackers did combined.
    let share =
        (damage_taken > 0).then(|| attacker.damage_done as f64 / damage_taken as f64 * 100.0);

    html!(cx,
        div class="flex items-center gap-2.5 border-b border-line-soft px-4 py-2" {
            @components::party_icon(party.character.as_ref(), attacker.ship.as_ref(), ICON_ATTACKER)
            @if let Some(flown) = flown {
                @components::icon(Icon::of_type(flown.id), ICON_ATTACKER)
            } @else {
                div class="shrink-0" style={ "width:" (ICON_ATTACKER) "px" } {}
            }
            div class="flex min-w-0 flex-1 flex-col gap-0.5" {
                div class="flex items-baseline gap-2" {
                    div class="min-w-0 truncate font-medium" {
                        @components::party_name(
                            party.character.as_ref(),
                            attacker.ship.as_ref(),
                            "Unknown attacker",
                            attacker.ship_href.as_deref(),
                        )
                    }
                    @if attacker.final_blow {
                        span class={ <TAG> " shrink-0 text-accent" } { "final blow" }
                    }
                    @if top && attacker.damage_done > 0 {
                        span class={ <TAG> " shrink-0 text-accent" } { "top dmg" }
                    }
                }
                @affiliations(party)
                @if flown.is_some() || weapon.is_some() {
                    div class="truncate text-xs text-ink-muted" {
                        @if let Some(flown) = flown {
                            @if let Some(href) = &attacker.ship_href {
                                a class="hover:text-accent" href=(href) { (flown.name) }
                            } @else {
                                (flown.name)
                            }
                        }
                        @if flown.is_some() && weapon.is_some() { " / " }
                        @if let Some(weapon) = weapon { (weapon.name) }
                    }
                }
            }
            div class="flex w-[68px] shrink-0 flex-col items-end font-mono" {
                span class="text-ink-strong" { (fmt::number(attacker.damage_done)) }
                @if let Some(share) = share {
                    span class="text-xs text-ink-muted" { (format_args!("{share:.1}%")) }
                }
            }
        }
    )
}

/// Renders the corporation, followed by the alliance or, if there is none, the faction.
#[component]
fn affiliations(cx: &App, party: &Party) -> Html {
    html!(cx,
        @if let Some(corporation) = &party.corporation {
            @components::corporation(corporation)
        }
        @if let Some(alliance) = &party.alliance {
            @components::alliance(alliance)
        } @else if let Some(faction) = &party.faction {
            @components::faction(faction)
        }
    )
}
