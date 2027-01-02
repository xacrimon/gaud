//! The activity feed of the home page and the entity pages, and the lists beside it.

use crate::components::{
    self, CHIP, CHIP_CHOICE, CHIP_CHOSEN, ICON_CARD, ICON_ROW, Icon, LABEL, TAG, TypeArt,
};
use crate::{App, fmt};
use gaud::{Escaped, Fixed, Html, LazyText, component, escaped, html, text};
pub use shared::feed::*;

// The columns are defined in the stylesheet since they're too long for a class name. The board
// is used where kills and losses aren't distinguished, so it lacks that column.
const GRID: Escaped = escaped!("grid items-center gap-2.5 px-4");
const FEED: Escaped = escaped!(<GRID> " feed-columns");
const BOARD: Escaped = escaped!(<GRID> " board-columns");

/// Renders the feed of an entity and the lists around it.
#[component]
pub fn render(
    cx: &App,
    entity: KillEntity,
    id: u64,
    show: Show,
    feed: &Feed,
    around: &Recent,
) -> Html {
    html!(cx,
        @page(around, None) {
            @entity_section(entity, id, show, feed)
        }
    )
}

/// Renders the feed of the home page. `panel` goes above the lists beside it.
#[component]
pub fn render_latest(cx: &App, feed: &Feed, around: &Recent, panel: &Html) -> Html {
    html!(cx,
        @page(around, Some(panel)) {
            @latest_section(feed)
        }
    )
}

/// Renders the feed of an entity.
///
/// It has links to list only kills or only losses, except for places, where there's no difference.
#[component]
pub fn entity_section(cx: &App, entity: KillEntity, id: u64, show: Show, feed: &Feed) -> Html {
    let links = Links {
        path: format!("/{}/{id}", entity.path()),
    };
    let sided = entity.sided();
    let pager = pager(cx, feed, links.clone(), show);
    let empty = match show {
        Show::All => "No recorded activity yet.",
        Show::Kills => "No recorded kills yet.",
        Show::Losses => "No recorded losses yet.",
    };
    html!(cx,
        @let links = &links;
        @section(feed, pager.as_ref()) {
            @components::section_head(entity.heading()) {
                @components::note { (note(feed)) }
                @components::actions {
                    @if sided {
                        div.flex.gap-1 {
                            @for choice in Show::EVERY {
                                a.<CHIP>.@if choice == show { <CHIP_CHOSEN> } @else { <CHIP_CHOICE> }
                                    href=(links.page(1, choice))
                                    hx-get=(links.part(1, choice))
                                    hx-push-url=(links.page(1, choice))
                                    aria-current="true"[choice == show] { (choice.value()) }
                            }
                        }
                    }
                    (pager)
                }
            }
            @if feed.entries.is_empty() {
                @components::empty(empty)
            } @else {
                @table(&feed.entries, sided)
            }
        }
    )
}

#[component]
pub fn latest_section(cx: &App, feed: &Feed) -> Html {
    let links = Links {
        path: "/".to_owned(),
    };
    let pager = pager(cx, feed, links, Show::All);

    html!(cx,
        @section(feed, pager.as_ref()) {
            @components::section_head("Latest kills") {
                @components::note { (note(feed)) }
                @components::actions(pager.as_ref())
            }
            @if feed.entries.is_empty() {
                @components::empty("No killmails yet.")
            } @else {
                @table(&feed.entries, false)
            }
        }
    )
}

/// Renders the section of a feed. Links in it inherit the target and swap that replace it.
#[component]
fn section(cx: &App, feed: &Feed, pager: Option<&Html>, content: &Html) -> Html {
    html!(cx,
        section.min-w-0.border-line."xl:border-r" #feed
            hx-target:inherited="this"
            hx-swap:inherited="outerHTML" {
            (content)
            @if let Some(pager) = pager {
                // The links below the feed also scroll to the top of the new page.
                div.flex.items-center.justify-between.gap-4.px-4.py-2
                    hx-swap:inherited="outerHTML show:top" {
                    span.font-mono.text-xs.text-ink-muted { (span(feed)) }
                    (pager)
                }
            }
        }
    )
}

/// Renders the most valuable kills, and below them the feed and the lists beside it.
///
/// The lists start with `panel`, and go below the feed on narrow screens.
#[component]
fn page(cx: &App, around: &Recent, panel: Option<&Html>, feed_section: &Html) -> Html {
    html!(cx,
        @most_valuable(&around.top_kills)
        div.grid.items-start."xl:grid-cols-[minmax(0,1fr)_16rem]"
            ."wide:grid-cols-[minmax(0,1fr)_20rem]" {
            (feed_section)
            @rail(panel, around)
        }
    )
}

/// Renders links to the first page and the pages around this one, if there is more than one.
///
/// We only know whether there is a next page and not how many there are in total.
#[component]
fn pager(cx: &App, feed: &Feed, links: Links, show: Show) -> Option<Html> {
    let more = feed.more && feed.page < MAX_PAGE;

    if feed.page == 1 && !more {
        return None;
    }

    let mut pages = vec![1];
    pages.extend((feed.page.saturating_sub(2).max(2))..=feed.page);

    Some(html!(cx,
        div.flex.gap-1 {
            @if feed.page > 1 {
                @page_link(&links, show, feed.page - 1, &"<", Some("newer"))
            }
            @for (at, page) in pages.iter().copied().enumerate() {
                @if at > 0 && page - pages[at - 1] > 1 {
                    span.self-center.px-0.5.font-mono.text-xs.text-ink-muted { "..." }
                }
                @if page == feed.page {
                    span.<CHIP>.<CHIP_CHOSEN>.min-w-7.text-center aria-current="page" {
                        (page)
                    }
                } @else {
                    @page_link(&links, show, page, text!((page)), None)
                }
            }
            @if more {
                @page_link(&links, show, feed.page + 1, text!((feed.page + 1)), None)
                @page_link(&links, show, feed.page + 1, &">", Some("older"))
            }
        }
    ))
}

/// Renders a link to a page of the feed.
///
/// htmx swaps in the feed and pushes the URL of the page. Without htmx it's a normal link.
#[component]
fn page_link(
    cx: &App,
    links: &Links,
    show: Show,
    page: u32,
    text: LazyText,
    label: Option<&str>,
) -> Html {
    html!(cx,
        a.<CHIP>.<CHIP_CHOICE>.min-w-7.text-center
            href=(links.page(page, show))
            hx-get=(links.part(page, show))
            hx-push-url=(links.page(page, show))
            aria-label=[label] { (text) }
    )
}

/// Renders the strip of kills above a feed, or nothing if there are none.
#[component]
fn most_valuable(cx: &App, kills: &[TopKill]) -> Option<Html> {
    if kills.is_empty() {
        return None;
    }

    Some(html!(cx,
        section.border-b.border-line {
            @components::section_head("Most valuable") {
                @components::note { "kills, " (LIST_DAYS) " days" }
            }
            div.grid.grid-cols-2."sm:grid-cols-3"."mid:grid-cols-6" {
                @for kill in kills {
                    a.group.flex.min-w-0.items-center.gap-2.5.border-b.border-r.border-line-soft
                        .px-4.py-2."mid:border-b-0"."mid:last:border-r-0"
                        href={ "/kill/" (kill.killmail_id) } {
                        @components::icon(Icon::art(kill.ship.id, TypeArt::Render), ICON_CARD)
                        div.flex.min-w-0.flex-col {
                            span.font-mono."text-[15px]".font-semibold.text-ink-strong
                                ."group-hover:text-accent" { (fmt::isk(kill.value)) }
                            span.truncate.text-ink-strong { (kill.ship.name) }
                            span.truncate.text-xs.text-ink-muted { (kill.victim) }
                        }
                    }
                }
            }
        }
    ))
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
#[component]
fn rail(cx: &App, first: Option<&Html>, around: &Recent) -> Html {
    let lists = &around.lists;
    let most_hour = around.hours.iter().copied().max().unwrap_or(0);

    html!(cx,
        aside.grid."grid-cols-[repeat(auto-fill,minmax(18rem,1fr))]".items-start.border-t
            .border-line."xl:block"."xl:border-t-0" {
            (first)
            @ranked("Ships flown", &lists.ships, Ranked::Ship)
            @ranked("Top systems", &lists.systems, Ranked::System)
            @ranked("Top alliances", &lists.alliances, Ranked::Alliance)
            @ranked("Top corporations", &lists.corporations, Ranked::Corporation)
            @ranked("Top pilots", &lists.characters, Ranked::Character)
            @if most_hour > 0 {
                @components::panel("Activity by hour", Some(text!("UTC, " (HOUR_DAYS) " days"))) {
                    div.flex."h-[72px]".items-end.gap-0.5.border-b.border-line-soft.px-4.py-2.5 {
                        @for kills in around.hours {
                            div.flex-1.bg-ink-muted
                                style={ "height:" (Fixed(kills as f64 / most_hour as f64 * 100.0, 1)) "%" } {}
                        }
                    }
                }
            }
        }
    )
}

/// Renders a list ordered by kills, or nothing if it's empty.
#[component]
fn ranked(cx: &App, heading: &str, rows: &[Listed], kind: Ranked) -> Option<Html> {
    let most = rows.first()?.kills;

    Some(html!(cx,
        @components::panel(heading, Some(text!("kills, " (LIST_DAYS) " days"))) {
            @for listed in rows {
                div.flex.items-center.gap-2.5.border-b.border-line-soft.px-4.py-1.5 {
                    @ranked_picture(listed, kind)
                    div.flex.min-w-0.flex-1.flex-col.gap-1 {
                        span.truncate.text-ink-strong { @ranked_name(listed, kind) }
                        @bar(listed.kills as f64 / most as f64)
                    }
                    span.w-12.text-right.font-mono.text-xs { (fmt::number(listed.kills)) }
                }
            }
        }
    ))
}

#[component]
fn ranked_picture(cx: &App, listed: &Listed, kind: Ranked) -> Html {
    html!(cx,
        @match kind {
            Ranked::Ship => @components::icon(Icon::of_type(listed.id), ICON_ROW),
            Ranked::System => span.w-7.text-right.text-xs {
                @if let Some(status) = listed.system.as_ref().and_then(|system| system.security) {
                    @components::security(status)
                }
            }
            Ranked::Alliance => @components::icon(Icon::alliance(listed.id), ICON_ROW),
            Ranked::Corporation => @components::icon(Icon::corporation(listed.id), ICON_ROW),
            Ranked::Character => @components::icon(Icon::character(listed.id), ICON_ROW),
        }
    )
}

#[component]
fn ranked_name(cx: &App, listed: &Listed, kind: Ranked) -> Html {
    let path = match kind {
        Ranked::Ship => "ship",
        Ranked::System => "system",
        Ranked::Alliance => "alliance",
        Ranked::Corporation => "corporation",
        Ranked::Character => "character",
    };

    html!(cx,
        @if listed.has_page {
            @components::entity_link(text!("/" (path) "/" (listed.id)), &listed.name)
        } @else {
            (listed.name)
        }
    )
}

#[component]
fn bar(cx: &App, share: f64) -> Html {
    html!(cx,
        div.h-1.bg-line-soft {
            div.h-1.bg-ink-muted style={ "width:" (Fixed(share * 100.0, 1)) "%" } {}
        }
    )
}

#[component]
fn table(cx: &App, entries: &[Entry], sides: bool) -> Html {
    html!(cx,
        div.overflow-x-auto {
            div."min-w-[60rem]" {
                div.@if sides { <FEED> } @else { <BOARD> }.<LABEL>.border-b.border-line.py-1.5 {
                    @if sides { span {} }
                    span { "Time" }
                    span.text-right { "ISK" }
                    span.col-span-2 { "Ship / system" }
                    span.col-span-2 { "Victim" }
                    span.col-span-2 { "Final blow" }
                }
                @for entry in entries {
                    @row(entry, sides)
                }
            }
        }
    )
}

#[component]
fn row(cx: &App, entry: &Entry, sides: bool) -> Html {
    html!(cx,
        @let href = text!("/kill/" (entry.id));
        div.@if sides { <FEED> } @else { <BOARD> }.h-12.border-b.border-line-soft
            .bg-loss-surface[entry.loss] {
            @if sides {
                @if entry.loss {
                    span.<TAG>.text-loss { "loss" }
                } @else {
                    span.<TAG>.text-kill { "kill" }
                }
            }
            a.font-mono.text-xs.text-ink-muted."hover:text-accent" href=(href) {
                (fmt::timestamp(entry.time))
            }
            a.text-right.font-mono.text-ink-strong."hover:text-accent" href=(href) {
                @if let Some(value) = entry.value { (fmt::isk(value)) }
            }
            a href=(href) { @components::icon(Icon::of_type(entry.ship.id), ICON_ROW) }
            div.flex.min-w-0.flex-col {
                a.truncate.font-medium.text-ink-strong."hover:text-accent" href=(href) {
                    (entry.ship.name)
                }
                span.truncate.text-xs { @components::system(&entry.system) }
            }
            @party(&entry.victim, "Unknown pilot", Some("Independent"), None)
            @party(&entry.final_blow, "Unknown attacker", None) { @involved(entry) }
        }
    )
}

/// Renders the note after the name of the final blow.
///
/// This is the tag of the kill, or the number of other attackers if it has none.
#[component]
fn involved(cx: &App, entry: &Entry) -> Html {
    html!(cx,
        @if let Some(tag) = entry.tag {
            span.<TAG>.shrink-0.@if tag == Tag::Solo { "text-kill" } @else { "text-ink-muted" } {
                (tag.text())
            }
        } @else if entry.attackers > 1 {
            span.shrink-0.font-mono.text-xs.text-ink-muted {
                "+" (fmt::number(entry.attackers - 1))
            }
        }
    )
}

/// Renders two cells, one with the corporation logo and one with the name and corporation.
///
/// `unknown` is shown as the name if there is neither a pilot nor a ship, and `independent` in
/// place of a missing corporation. `note` goes after the name.
#[component]
fn party(
    cx: &App,
    party: &Party,
    unknown: &str,
    independent: Option<&str>,
    note: Option<&Html>,
) -> Html {
    html!(cx,
        @if let Some(corporation) = &party.corporation {
            a href={ "/corporation/" (corporation.id) } {
                @components::icon(Icon::corporation(corporation.id), ICON_ROW)
            }
        } @else {
            @components::party_icon(party.character.as_ref(), party.ship.as_ref(), ICON_ROW)
        }
        div.flex.min-w-0.flex-col {
            div.flex.items-baseline.gap-2 {
                div.truncate {
                    @components::party_name(party.character.as_ref(), party.ship.as_ref(), unknown, None)
                }
                (note)
            }
            @if let Some(corporation) = &party.corporation {
                a.truncate.text-xs.text-ink-muted."hover:text-accent"
                    href={ "/corporation/" (corporation.id) } { (corporation.name) }
            } @else if let Some(faction) = &party.faction {
                // We only show the faction for NPCs here. The kill page also shows the militia
                // of pilots.
                @if let Some(name) = &faction.name {
                    a.truncate.text-xs.text-ink-muted."hover:text-accent"
                        href={ "/faction/" (faction.id) } { (name) }
                }
            } @else if let Some(independent) = independent {
                // An NPC that has a faction isn't independent.
                span.truncate.text-xs.text-ink-muted { (independent) }
            }
        }
    )
}
