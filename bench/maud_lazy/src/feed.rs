//! The activity feed of the home page and the entity pages, and the lists beside it.

use crate::components::{
    self, CHIP, CHIP_CHOICE, CHIP_CHOSEN, ICON_CARD, ICON_ROW, Icon, LABEL, TAG, TypeArt,
};
use crate::fmt::{Isk, Number, Timestamp};
use maud::{ToHtml, html_lazy};
pub use shared::feed::*;

// The columns are defined in the stylesheet since they're too long for a class name. The board
// is used where kills and losses aren't distinguished, so it lacks that column.
const FEED: &str = "grid items-center gap-2.5 px-4 feed-columns";
const BOARD: &str = "grid items-center gap-2.5 px-4 board-columns";

/// Renders the feed of an entity and the lists around it.
pub fn render(
    entity: KillEntity,
    id: u64,
    show: Show,
    feed: &Feed,
    around: &Recent,
) -> impl ToHtml {
    page(around, "", entity_section(entity, id, show, feed))
}

/// Renders the feed of the home page. `panel` goes above the lists beside it.
pub fn render_latest(feed: &Feed, around: &Recent, panel: impl ToHtml) -> impl ToHtml {
    page(around, panel, latest_section(feed))
}

/// Renders the feed of an entity.
///
/// It has links to list only kills or only losses, except for places, where there's no difference.
pub fn entity_section(entity: KillEntity, id: u64, show: Show, feed: &Feed) -> impl ToHtml {
    let links = Links {
        path: format!("/{}/{id}", entity.path()),
    };
    let sided = entity.sided();
    let nothing = match show {
        Show::All => "No recorded activity yet.",
        Show::Kills => "No recorded kills yet.",
        Show::Losses => "No recorded losses yet.",
    };

    html_lazy! {
        @let links = &links;
        @let pager = pager(feed, links, show);
        // The pager is both above and below the list.
        @let pager = pager.as_ref();
        (section(feed, pager, html_lazy! {
            (components::section_head(entity.heading(), html_lazy! {
                (components::note(note(feed)))
                (components::actions(Some(html_lazy! {
                    @if sided { (choices(links, show)) }
                    @if let Some(pager) = pager { (pager) }
                })))
            }))
            @if feed.entries.is_empty() {
                (components::empty(nothing))
            } @else {
                (table(&feed.entries, if sided { FEED } else { BOARD }, sided))
            }
        }))
    }
}

/// Renders the links that choose between kills and losses.
fn choices(links: &Links, show: Show) -> impl ToHtml {
    html_lazy! {
        div class="flex gap-1" {
            @for choice in Show::EVERY {
                @let (chosen, page) = (choice == show, links.page(1, choice));
                a.(CHIP).(CHIP_CHOSEN)[chosen].(CHIP_CHOICE)[!chosen]
                    href=(page)
                    hx-get=(links.part(1, choice))
                    hx-push-url=(page)
                    aria-current=[chosen.then_some("true")] { (choice.value()) }
            }
        }
    }
}

pub fn latest_section(feed: &Feed) -> impl ToHtml {
    let links = Links {
        path: "/".to_owned(),
    };

    html_lazy! {
        @let pager = pager(feed, &links, Show::All);
        @let pager = pager.as_ref();
        (section(feed, pager, html_lazy! {
            (components::section_head("Latest kills", html_lazy! {
                (components::note(note(feed)))
                (components::actions(pager))
            }))
            @if feed.entries.is_empty() {
                (components::empty("No killmails yet."))
            } @else {
                (table(&feed.entries, BOARD, false))
            }
        }))
    }
}

/// Renders the section of a feed. Links in it inherit the target and swap that replace it.
fn section(feed: &Feed, pager: Option<&impl ToHtml>, content: impl ToHtml) -> impl ToHtml {
    html_lazy! {
        section class="min-w-0 border-line xl:border-r"
            hx-target:inherited="this"
            hx-swap:inherited="outerHTML"
            id="feed" {
            (content)
            @if let Some(pager) = pager {
                // The links below the feed also scroll to the top of the new page.
                div class="flex items-center justify-between gap-4 px-4 py-2"
                    hx-swap:inherited="outerHTML show:top" {
                    span class="font-mono text-xs text-ink-muted" { (span(feed)) }
                    (pager)
                }
            }
        }
    }
}

/// Renders the most valuable kills, and below them the feed and the lists beside it.
///
/// The lists start with `panel`, and go below the feed on narrow screens.
fn page(around: &Recent, panel: impl ToHtml, feed_section: impl ToHtml) -> impl ToHtml {
    html_lazy! {
        (most_valuable(&around.top_kills))
        div class="grid items-start xl:grid-cols-[minmax(0,1fr)_16rem] \
                   wide:grid-cols-[minmax(0,1fr)_20rem]" {
            (feed_section)
            (rail(&panel, around))
        }
    }
}

/// Renders links to the first page and the pages around this one, if there is more than one.
///
/// We only know whether there is a next page and not how many there are in total.
fn pager(feed: &Feed, links: &Links, show: Show) -> Option<impl ToHtml> {
    let more = feed.more && feed.page < MAX_PAGE;

    if feed.page == 1 && !more {
        return None;
    }

    let mut pages = vec![1];
    pages.extend((feed.page.saturating_sub(2).max(2))..=feed.page);

    Some(html_lazy! {
        div class="flex gap-1" {
            @if feed.page > 1 {
                (page_link(links, show, feed.page - 1, "<", Some("newer")))
            }
            @for (at, &page) in pages.iter().enumerate() {
                @if at > 0 && page - pages[at - 1] > 1 {
                    span class="self-center px-0.5 font-mono text-xs text-ink-muted" { "..." }
                }
                @if page == feed.page {
                    span.(CHIP).(CHIP_CHOSEN)."min-w-7".text-center aria-current="page" { (page) }
                } @else {
                    (page_link(links, show, page, page, None))
                }
            }
            @if more {
                (page_link(links, show, feed.page + 1, feed.page + 1, None))
                (page_link(links, show, feed.page + 1, ">", Some("older")))
            }
        }
    })
}

/// Renders a link to a page of the feed.
///
/// htmx swaps in the feed and pushes the URL of the page. Without htmx it's a normal link.
fn page_link(
    links: &Links,
    show: Show,
    page: u32,
    text: impl ToHtml,
    label: Option<&str>,
) -> impl ToHtml {
    let href = links.page(page, show);
    html_lazy! {
        a.(CHIP).(CHIP_CHOICE)."min-w-7".text-center
            href=(href)
            hx-get=(links.part(page, show))
            hx-push-url=(href)
            aria-label=[label] { (text) }
    }
}

/// Renders the strip of kills above a feed, or nothing if there are none.
fn most_valuable(kills: &[TopKill]) -> impl ToHtml {
    html_lazy! {
        @if !kills.is_empty() {
            section class="border-b border-line" {
                (components::section_head(
                    "Most valuable",
                    components::note(format_args!("kills, {LIST_DAYS} days")),
                ))
                div class="grid grid-cols-2 sm:grid-cols-3 mid:grid-cols-6" {
                    @for kill in kills { (valuable(kill)) }
                }
            }
        }
    }
}

fn valuable(kill: &TopKill) -> impl ToHtml {
    html_lazy! {
        a class="group flex min-w-0 items-center gap-2.5 border-b border-r \
                 border-line-soft px-4 py-2 mid:border-b-0 mid:last:border-r-0"
            href={ "/kill/" (kill.killmail_id) } {
            (components::icon(Icon::art(kill.ship.id, TypeArt::Render), ICON_CARD))
            div class="flex min-w-0 flex-col" {
                span class="font-mono text-[15px] font-semibold text-ink-strong \
                            group-hover:text-accent" { (Isk(kill.value)) }
                span class="truncate text-ink-strong" { (kill.ship.name) }
                span class="truncate text-xs text-ink-muted" {
                    @if let Some(victim) = &kill.victim { (victim) }
                }
            }
        }
    }
}

/// What the rows of a list beside the feed are.
#[derive(Clone, Copy)]
enum Ranked {
    Ship,
    System,
    Alliance,
    Corporation,
    Character,
}

/// Renders `first` followed by the lists beside a feed. Empty lists are left out.
fn rail(first: impl ToHtml, around: &Recent) -> impl ToHtml {
    let lists = &around.lists;
    let most_hour = around.hours.iter().copied().max().unwrap_or(0);

    html_lazy! {
        aside class="grid grid-cols-[repeat(auto-fill,minmax(18rem,1fr))] items-start border-t \
                     border-line xl:block xl:border-t-0" {
            (first)
            (ranked("Ships flown", &lists.ships, Ranked::Ship))
            (ranked("Top systems", &lists.systems, Ranked::System))
            (ranked("Top alliances", &lists.alliances, Ranked::Alliance))
            (ranked("Top corporations", &lists.corporations, Ranked::Corporation))
            (ranked("Top pilots", &lists.characters, Ranked::Character))
            @if most_hour > 0 {
                (components::panel(
                    "Activity by hour",
                    format_args!("UTC, {HOUR_DAYS} days"),
                    by_hour(&around.hours, most_hour),
                ))
            }
        }
    }
}

fn by_hour(hours: &[u64], most: u64) -> impl ToHtml {
    html_lazy! {
        div class="flex h-[72px] items-end gap-0.5 border-b border-line-soft px-4 py-2.5" {
            @for &kills in hours {
                div class="flex-1 bg-ink-muted"
                    style=(format_args!("height:{:.1}%", kills as f64 / most as f64 * 100.0)) {}
            }
        }
    }
}

/// Renders a list ordered by kills.
fn ranked(heading: &str, rows: &[Listed], kind: Ranked) -> impl ToHtml {
    html_lazy! {
        @if let Some(first) = rows.first() {
            @let most = first.kills;
            (components::panel(
                heading,
                format_args!("kills, {LIST_DAYS} days"),
                html_lazy! {
                    @for listed in rows {
                        div class="flex items-center gap-2.5 border-b border-line-soft px-4 py-1.5" {
                            (ranked_picture(listed, kind))
                            div class="flex min-w-0 flex-1 flex-col gap-1" {
                                span class="truncate text-ink-strong" { (ranked_name(listed, kind)) }
                                (bar(listed.kills as f64 / most as f64))
                            }
                            span class="w-12 text-right font-mono text-xs" { (Number(listed.kills)) }
                        }
                    }
                },
            ))
        }
    }
}

fn ranked_picture(listed: &Listed, kind: Ranked) -> impl ToHtml {
    let id = listed.id;
    html_lazy! {
        @match kind {
            Ranked::Ship => (components::icon(Icon::of_type(id), ICON_ROW)),
            Ranked::System => span class="w-7 text-right text-xs" {
                @if let Some(status) = listed.system.as_ref().and_then(|system| system.security) {
                    (components::security(status))
                }
            }
            Ranked::Alliance => (components::icon(Icon::alliance(id), ICON_ROW)),
            Ranked::Corporation => (components::icon(Icon::corporation(id), ICON_ROW)),
            Ranked::Character => (components::icon(Icon::character(id), ICON_ROW)),
        }
    }
}

fn ranked_name(listed: &Listed, kind: Ranked) -> impl ToHtml {
    let path = match kind {
        Ranked::Ship => "ship",
        Ranked::System => "system",
        Ranked::Alliance => "alliance",
        Ranked::Corporation => "corporation",
        Ranked::Character => "character",
    };

    html_lazy! {
        @if listed.has_page {
            (components::entity_link(format_args!("/{path}/{}", listed.id), &listed.name))
        } @else {
            (listed.name)
        }
    }
}

fn bar(share: f64) -> impl ToHtml {
    html_lazy! {
        div class="h-1 bg-line-soft" {
            div class="h-1 bg-ink-muted" style=(format_args!("width:{:.1}%", share * 100.0)) {}
        }
    }
}

fn table(entries: &[Entry], grid: &str, sides: bool) -> impl ToHtml {
    html_lazy! {
        div class="overflow-x-auto" {
            div class="min-w-[60rem]" {
                div class={ (grid) " " (LABEL) " border-b border-line py-1.5" } {
                    @if sides { span {} }
                    span { "Time" }
                    span class="text-right" { "ISK" }
                    span class="col-span-2" { "Ship / system" }
                    span class="col-span-2" { "Victim" }
                    span class="col-span-2" { "Final blow" }
                }
                @for entry in entries {
                    (row(entry, grid, sides))
                }
            }
        }
    }
}

fn row(entry: &Entry, grid: &str, sides: bool) -> impl ToHtml {
    let href = format!("/kill/{}", entry.id);
    html_lazy! {
        div.(grid)."h-12".border-b.border-line-soft.bg-loss-surface[entry.loss] {
            @if sides {
                @if entry.loss {
                    span.(TAG).text-loss { "loss" }
                } @else {
                    span.(TAG).text-kill { "kill" }
                }
            }
            a class="font-mono text-xs text-ink-muted hover:text-accent" href=(href) {
                (Timestamp(entry.time))
            }
            a class="text-right font-mono text-ink-strong hover:text-accent" href=(href) {
                @if let Some(value) = entry.value { (Isk(value)) }
            }
            a href=(href) { (components::icon(Icon::of_type(entry.ship.id), ICON_ROW)) }
            div class="flex min-w-0 flex-col" {
                a class="truncate font-medium text-ink-strong hover:text-accent" href=(href) {
                    (entry.ship.name)
                }
                span class="truncate text-xs" { (components::system(&entry.system)) }
            }
            (party(&entry.victim, "Unknown pilot", Some("Independent"), ""))
            (party(&entry.final_blow, "Unknown attacker", None, involved(entry)))
        }
    }
}

/// Renders the note after the name of the final blow.
///
/// This is the tag of the kill, or the number of other attackers if it has none.
fn involved(entry: &Entry) -> impl ToHtml {
    html_lazy! {
        @if let Some(tag) = entry.tag {
            @let solo = tag == Tag::Solo;
            span.(TAG).shrink-0.text-kill[solo].text-ink-muted[!solo] { (tag.text()) }
        } @else if entry.attackers > 1 {
            span class="shrink-0 font-mono text-xs text-ink-muted" {
                "+" (Number(entry.attackers - 1))
            }
        }
    }
}

/// Renders two cells, one with the corporation logo and one with the name and corporation.
///
/// `unknown` is shown as the name if there is neither a pilot nor a ship, and `independent` in
/// place of a missing corporation. `note` goes after the name.
fn party(
    party: &Party,
    unknown: &str,
    independent: Option<&str>,
    note: impl ToHtml,
) -> impl ToHtml {
    let (character, ship) = (party.character.as_ref(), party.ship.as_ref());
    html_lazy! {
        @if let Some(corporation) = &party.corporation {
            a href={ "/corporation/" (corporation.id) } {
                (components::icon(Icon::corporation(corporation.id), ICON_ROW))
            }
        } @else {
            (components::party_icon(character, ship, ICON_ROW))
        }
        div class="flex min-w-0 flex-col" {
            div class="flex items-baseline gap-2" {
                div class="truncate" { (components::party_name(character, ship, unknown, None)) }
                (note)
            }
            @if let Some(corporation) = &party.corporation {
                a class="truncate text-xs text-ink-muted hover:text-accent"
                    href={ "/corporation/" (corporation.id) } { (corporation.name) }
            } @else if let Some(faction) = &party.faction {
                // We only show the faction for NPCs here. The kill page also shows the militia
                // of pilots.
                @if let Some(name) = &faction.name {
                    a class="truncate text-xs text-ink-muted hover:text-accent"
                        href={ "/faction/" (faction.id) } { (name) }
                }
            } @else if let Some(independent) = independent {
                // An NPC that has a faction isn't independent.
                span class="truncate text-xs text-ink-muted" { (independent) }
            }
        }
    }
}
