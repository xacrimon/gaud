//! Renders the page of a killmail.

use super::fitting::{self, Wheel};
use crate::components::{
    AllianceLink, CorporationLink, Detail, Empty, EntityLink, FactionLink, ICON_HERO, Icon,
    IconImage, LABEL, LogoLink, Panel, PartyIcon, PartyName, SystemLine, TAG,
};
use crate::fmt::{self, Fixed};
use crate::prelude::*;
use shared::routes::kill::eft;
use shared::routes::kill::inventory::{self, Item};
use shared::routes::kill::shown::{Attacker, Killmail, Party};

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
pub fn kill_page<'a>(killmail: &'a Killmail) -> impl Renderable {
    let fitted = fitting::on_wheel(&killmail.items);

    maud! {
        div class="grid items-start lg:grid-cols-[minmax(0,1fr)_28rem]" {
            div class="min-w-0 border-line lg:border-r" {
                section class="flex flex-wrap border-b border-line" {
                    div class="max-w-full p-4" {
                        Wheel hull=(killmail.hull)
                            hull_name=(&killmail.ship.name)
                            fitted=(&fitted)
                            slots=(killmail.slots);
                    }
                    Victim killmail=killmail;
                }
                ItemsPanel killmail=killmail;
            }
            AttackersPanel killmail=killmail;
        }
    }
}

#[component]
fn victim<'a>(killmail: &'a Killmail) -> impl Renderable {
    let (victim, ship) = (&killmail.victim, &killmail.ship);
    let pilot = victim.character.as_ref().unwrap_or(ship);
    let place = killmail.system.name.replace(' ', "_");

    maud! {
        div class="flex min-w-0 flex-[1_1_20rem] flex-col border-line md:border-l" {
            div class="flex gap-3.5 border-b border-line p-4" {
                // Structures, starbases and customs offices have no pilot.
                PartyIcon character=(victim.character.as_ref()) ship=(Some(ship)) px=ICON_HERO;
                div class="flex min-w-0 flex-col gap-1.5" {
                    div class="font-mono text-xs text-ink-muted" { "kill " (killmail.id) }
                    h1 class="truncate text-[22px] font-semibold" {
                        PartyName character=(victim.character.as_ref())
                            ship=(Some(ship))
                            unknown="Unknown pilot"
                            ship_href=(killmail.ship_href.as_deref());
                    }
                    @if let Some(corporation) = &victim.corporation {
                        LogoLink logo=(Icon::corporation(corporation.id))
                            href=(attribute! { "/corporation/" (corporation.id) }) { (corporation.name) }
                    }
                    @if let Some(alliance) = &victim.alliance {
                        LogoLink logo=(Icon::alliance(alliance.id))
                            href=(attribute! { "/alliance/" (alliance.id) }) { (alliance.name) }
                    }
                    @if let Some(faction) = &victim.faction {
                        FactionLink faction=faction;
                    }
                }
            }
            dl {
                Detail label="Ship" {
                    @if let Some(href) = &killmail.ship_href {
                        EntityLink href=href { (ship.name) }
                    } @else {
                        (ship.name)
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
                Detail label="System" { SystemLine system=(&killmail.system); }
                @if let Some(location) = &killmail.location {
                    Detail label="Location" {
                        (location.name)
                        span class="font-mono text-xs text-ink-muted" {
                            " " (fmt::distance(location.distance))
                        }
                    }
                }
                Detail label="Time" { span class=(MONO) { (fmt::timestamp(killmail.time)) } }
                Detail label="Damage" { span class=(MONO) { (fmt::number(killmail.damage_taken)) } }
                Detail label="Attackers" { span class=(MONO) { (killmail.attacker_count) } }
                @if let Some(war_id) = killmail.war_id {
                    Detail label="War" { span class=(MONO) { (war_id) } }
                }
            }
            div class="mt-auto" {
                @if let Some(worth) = &killmail.worth {
                    div class="flex border-t border-line" {
                        Value label="Total" value=(worth.dropped + worth.destroyed) colour="text-accent";
                        Value label="Destroyed" value=(worth.destroyed) colour="text-loss";
                        Value label="Dropped" value=(worth.dropped) colour="text-kill";
                    }
                }
                div class="flex flex-wrap gap-1 border-t border-line px-4 py-2" {
                    // The script copies `data-copy` on click.
                    button class=(ACTION)
                        type="button"
                        data-copy=(eft::export(&ship.name, &pilot.name, &killmail.items, killmail.slots)) {
                        "copy EFT"
                    }
                    a class=(ACTION)
                        href={ "https://esi.evetech.net/killmails/" (killmail.id) "/" (killmail.hash) "/" } {
                        "ESI json"
                    }
                    a class=(ACTION) href={ "https://evemaps.dotlan.net/system/" (place) } { "dotlan" }
                }
            }
        }
    }
}

/// Renders one of the totals of what the kill was worth.
#[component]
fn value(label: &'static str, value: f64, colour: &'static str) -> impl Renderable {
    maud! {
        div class="flex-1 border-r border-line px-4 py-2.5 last:border-r-0" {
            div class=(LABEL) { (label) }
            span."mt-0.5 block font-mono text-[15px]".(colour) { (fmt::isk(value)) }
        }
    }
}

/// Renders the hull and the items, grouped by slot.
#[component]
fn items_panel<'a>(killmail: &'a Killmail) -> impl Renderable {
    let (dropped, destroyed) = inventory::tally(&killmail.items);
    let rows: Vec<&Item> = std::iter::once(&killmail.hull_row)
        .chain(&killmail.items)
        .collect();

    maud! {
        Panel heading="Items"
            note=(maud! { (fmt::number(dropped)) " dropped - " (fmt::number(destroyed)) " destroyed" }) {
            div class="overflow-x-auto" {
                div class="min-w-[32rem]" {
                    // The items are already sorted by slot.
                    @for group in rows.chunk_by(|a, b| a.slot == b.slot) {
                        ItemGroup items=group;
                    }
                }
            }
        }
    }
}

/// Renders the items of a slot under a heading with their total value.
#[component]
fn item_group<'a>(items: &'a [&'a Item]) -> impl Renderable {
    let total = inventory::worth(items);

    maud! {
        section {
            h3 class={ (LABEL) " flex justify-between gap-3 border-b border-line-soft bg-surface px-4 py-1.5" } {
                (items[0].slot.heading())
                @if total > 0.0 {
                    span class="tracking-normal normal-case" { (fmt::isk(total)) }
                }
            }
            ul {
                @for item in items {
                    li { ItemRow item=item; }
                }
            }
        }
    }
}

#[component]
fn item_row<'a>(item: &'a Item) -> impl Renderable {
    maud! {
        div.(ITEM_GRID)."border-b border-line-soft"."h-[30px]"[item.loaded]."h-[38px]"[!item.loaded] {
            div class="flex justify-center" {
                IconImage icon=(Icon::art(item.type_id, item.art))
                    px=(if item.loaded { ICON_CHARGE } else { ICON_ITEM });
            }
            span.truncate.text-ink[item.loaded].text-ink-strong[!item.loaded] { (item.name) }
            // The quantity is hidden if it's 1, or 0, which is what loaded charges have.
            span class="text-right font-mono text-xs" {
                @if item.quantity > 1 { "x" (fmt::number(item.quantity)) }
            }
            @if item.dropped {
                span class={ (TAG) " text-kill" } { "dropped" }
            } @else {
                span class={ (TAG) " text-loss" } { "destroyed" }
            }
            // A value of zero is hidden. It means the item has no price or isn't counted.
            span class="text-right font-mono text-ink-strong" {
                (item.value.filter(|value| *value > 0.0).map(fmt::isk))
            }
        }
        @if !item.contents.is_empty() {
            ul class="ml-8 border-l border-line" {
                @for content in &item.contents {
                    li { ItemRow item=content; }
                }
            }
        }
    }
}

/// Renders the attackers ordered by damage, with a link to load the rest if there are more.
#[component]
fn attackers_panel<'a>(killmail: &'a Killmail) -> impl Renderable {
    let (attackers, total) = (&killmail.attackers, killmail.attacker_count);

    maud! {
        Panel heading="Attackers" note=(maud! { (total) " on the killmail" }) {
            @if attackers.is_empty() {
                Empty message="No attackers recorded.";
            } @else {
                AttackerList attackers=attackers damage_taken=(killmail.damage_taken) leading=true;
                @if total > attackers.len() {
                    @let everyone = attribute! { "/kill/" (killmail.id) "?attackers=all" };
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
    }
}

/// Renders a list of attackers. `leading` means that the first one did the most damage.
#[component]
pub fn attacker_list<'a>(
    attackers: &'a [Attacker],
    damage_taken: u64,
    leading: bool,
) -> impl Renderable {
    maud! {
        ul {
            @for (position, attacker) in attackers.iter().enumerate() {
                li {
                    AttackerRow attacker=attacker
                        damage_taken=damage_taken
                        top=(leading && position == 0);
                }
            }
        }
    }
}

#[component]
fn attacker_row<'a>(attacker: &'a Attacker, damage_taken: u64, top: bool) -> impl Renderable {
    let (party, ship) = (&attacker.party, attacker.ship.as_ref());
    // If there is no pilot, the ship is already used as the picture and name of the row.
    let flown = ship.filter(|_| party.character.is_some());
    // ESI uses the ship as the weapon if it has no weapon to report.
    let weapon = attacker
        .weapon
        .as_ref()
        .filter(|weapon| ship.is_none_or(|ship| ship.id != weapon.id));
    // This is the share of the damage the victim took, not of what all attackers did combined.
    let share =
        (damage_taken > 0).then(|| attacker.damage_done as f64 / damage_taken as f64 * 100.0);

    maud! {
        div class="flex items-center gap-2.5 border-b border-line-soft px-4 py-2" {
            PartyIcon character=(party.character.as_ref()) ship=ship px=ICON_ATTACKER;
            @if let Some(flown) = flown {
                IconImage icon=(Icon::of_type(flown.id)) px=ICON_ATTACKER;
            } @else {
                div class="shrink-0" style={ "width:" (ICON_ATTACKER) "px" } {}
            }
            div class="flex min-w-0 flex-1 flex-col gap-0.5" {
                div class="flex items-baseline gap-2" {
                    div class="min-w-0 truncate font-medium" {
                        PartyName character=(party.character.as_ref())
                            ship=ship
                            unknown="Unknown attacker"
                            ship_href=(attacker.ship_href.as_deref());
                    }
                    @if attacker.final_blow {
                        span class={ (TAG) " shrink-0 text-accent" } { "final blow" }
                    }
                    @if top && attacker.damage_done > 0 {
                        span class={ (TAG) " shrink-0 text-accent" } { "top dmg" }
                    }
                }
                Affiliations party=party;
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
                    span class="text-xs text-ink-muted" { (Fixed(share, 1)) "%" }
                }
            }
        }
    }
}

/// Renders the corporation, followed by the alliance or, if there is none, the faction.
#[component]
fn affiliations<'a>(party: &'a Party) -> impl Renderable {
    maud! {
        @if let Some(corporation) = &party.corporation {
            CorporationLink corporation=corporation;
        }
        @if let Some(alliance) = &party.alliance {
            AllianceLink alliance=alliance;
        } @else if let Some(faction) = &party.faction {
            FactionLink faction=faction;
        }
    }
}
