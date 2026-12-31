//! The activity feed of the home page and the entity pages, and the lists beside it.

use crate::components::{
    Actions, CHIP, CHIP_CHOICE, CHIP_CHOSEN, Empty, EntityLink, ICON_CARD, ICON_ROW, Icon,
    IconImage, LABEL, Note, Panel, PartyIcon, PartyName, SectionHead, Security, SystemLine, TAG,
    TypeArt,
};
use crate::fmt::{self, Fixed};
use crate::prelude::*;
pub use shared::feed::*;

// The columns are defined in the stylesheet since they're too long for a class name. The board
// is used where kills and losses aren't distinguished, so it lacks that column.
const FEED: &str = "grid items-center gap-2.5 px-4 feed-columns";
const BOARD: &str = "grid items-center gap-2.5 px-4 board-columns";

/// Renders the feed of an entity and the lists around it.
#[component]
pub fn entity_feed<'a>(
    entity: KillEntity,
    id: u64,
    show: Show,
    feed: &'a Feed,
    around: &'a Recent,
) -> impl Renderable {
    maud! {
        FeedPage around=around panel=(None::<&str>) {
            EntitySection entity=entity id=id show=show feed=feed;
        }
    }
}

/// Renders the feed of the home page. The children go above the lists beside it.
#[component]
pub fn latest_feed<'a, R: Renderable>(
    feed: &'a Feed,
    around: &'a Recent,
    children: &R,
) -> impl Renderable {
    maud! {
        FeedPage around=around panel=children {
            LatestSection feed=feed;
        }
    }
}

/// Renders the feed of an entity.
///
/// It has links to list only kills or only losses, except for places, where there's no difference.
#[component]
pub fn entity_section<'a>(
    entity: KillEntity,
    id: u64,
    show: Show,
    feed: &'a Feed,
) -> impl Renderable {
    let links = Links {
        path: format!("/{}/{id}", entity.path()),
    };
    let sided = entity.sided();
    let pager = Pager::new(feed, links.clone(), show);
    let empty = match show {
        Show::All => "No recorded activity yet.",
        Show::Kills => "No recorded kills yet.",
        Show::Losses => "No recorded losses yet.",
    };
    maud! {
        FeedSection feed=feed pager=(pager.as_ref()) {
            SectionHead heading=(entity.heading()) {
                Note { (note(feed)) }
                Actions {
                    @if sided {
                        div class="flex gap-1" {
                            @for choice in Show::EVERY {
                                a.(CHIP).(CHIP_CHOSEN)[choice == show].(CHIP_CHOICE)[choice != show]
                                    href=(links.page(1, choice))
                                    hx-get=(links.part(1, choice))
                                    hx-push-url=(links.page(1, choice))
                                    aria-current=[(choice == show).then_some("true")] { (choice.value()) }
                            }
                        }
                    }
                    (pager)
                }
            }
            @if feed.entries.is_empty() {
                Empty message=empty;
            } @else {
                Table entries=(&feed.entries) grid=(if sided { FEED } else { BOARD }) sides=sided;
            }
        }
    }
}

#[component]
pub fn latest_section<'a>(feed: &'a Feed) -> impl Renderable {
    let links = Links {
        path: "/".to_owned(),
    };
    let pager = Pager::new(feed, links, Show::All);
    maud! {
        FeedSection feed=feed pager=(pager.as_ref()) {
            SectionHead heading="Latest kills" {
                Note { (note(feed)) }
                @if let Some(pager) = &pager {
                    Actions { (pager) }
                }
            }
            @if feed.entries.is_empty() {
                Empty message="No killmails yet.";
            } @else {
                Table entries=(&feed.entries) grid=BOARD sides=false;
            }
        }
    }
}

/// Renders the section of a feed. Links in it inherit the target and swap that replace it.
#[component]
fn feed_section<'a, R: Renderable>(
    feed: &'a Feed,
    pager: Option<&'a Pager<'a>>,
    children: &R,
) -> impl Renderable {
    maud! {
        section class="min-w-0 border-line xl:border-r"
            // `hx-target` is checked as a plain attribute, which leaves no way to have a
            // modifier on it other than quotes.
            "hx-target:inherited"="this"
            "hx-swap:inherited"="outerHTML"
            id="feed" {
            (children)
            @if let Some(pager) = pager {
                // The links below the feed also scroll to the top of the new page.
                div class="flex items-center justify-between gap-4 px-4 py-2"
                    "hx-swap:inherited"="outerHTML show:top" {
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
#[component]
fn feed_page<'a, P: Renderable, R: Renderable>(
    around: &'a Recent,
    panel: &P,
    children: &R,
) -> impl Renderable {
    maud! {
        MostValuable kills=(&around.top_kills);
        div class="grid items-start xl:grid-cols-[minmax(0,1fr)_16rem] \
                   wide:grid-cols-[minmax(0,1fr)_20rem]" {
            (children)
            Rail around=around { (panel) }
        }
    }
}

/// The links to the first page and the pages around this one.
struct Pager<'a> {
    feed: &'a Feed,
    links: Links,
    show: Show,
    /// Whether there is a next page. We don't know how many there are in total.
    more: bool,
}

impl<'a> Pager<'a> {
    /// Returns `None` if there is only one page.
    fn new(feed: &'a Feed, links: Links, show: Show) -> Option<Self> {
        let more = feed.more && feed.page < MAX_PAGE;
        (feed.page > 1 || more).then_some(Pager {
            feed,
            links,
            show,
            more,
        })
    }
}

impl Renderable for Pager<'_> {
    fn render_to(&self, buffer: &mut hypertext::Buffer) {
        let (links, show, current) = (&self.links, self.show, self.feed.page);
        let mut pages = vec![1];
        pages.extend((current.saturating_sub(2).max(2))..=current);

        maud! {
            div class="flex gap-1" {
                @if current > 1 {
                    PageLink links=links show=show page=(current - 1) label=(Some("newer")) { "<" }
                }
                @for (at, page) in pages.iter().copied().enumerate() {
                    @if at > 0 && page - pages[at - 1] > 1 {
                        span class="self-center px-0.5 font-mono text-xs text-ink-muted" { "..." }
                    }
                    @if page == current {
                        span class={ (CHIP) " " (CHIP_CHOSEN) " min-w-7 text-center" } aria-current="page" {
                            (page)
                        }
                    } @else {
                        PageLink links=links show=show page=page label=(None) { (page) }
                    }
                }
                @if self.more {
                    PageLink links=links show=show page=(current + 1) label=(None) { (current + 1) }
                    PageLink links=links show=show page=(current + 1) label=(Some("older")) { ">" }
                }
            }
        }
        .render_to(buffer);
    }
}

/// Renders a link to a page of the feed.
///
/// htmx swaps in the feed and pushes the URL of the page. Without htmx it's a normal link.
#[component]
fn page_link<'a, R: Renderable>(
    links: &'a Links,
    show: Show,
    page: u32,
    label: Option<&'a str>,
    children: &R,
) -> impl Renderable {
    maud! {
        a class={ (CHIP) " " (CHIP_CHOICE) " min-w-7 text-center" }
            href=(links.page(page, show))
            hx-get=(links.part(page, show))
            hx-push-url=(links.page(page, show))
            aria-label=[label] { (children) }
    }
}

/// Renders the strip of kills above a feed, or nothing if there are none.
#[component]
fn most_valuable<'a>(kills: &'a [TopKill]) -> impl Renderable {
    maud! {
        @if !kills.is_empty() {
            section class="border-b border-line" {
                SectionHead heading="Most valuable" {
                    Note { "kills, " (LIST_DAYS) " days" }
                }
                div class="grid grid-cols-2 sm:grid-cols-3 mid:grid-cols-6" {
                    @for kill in kills {
                        a class="group flex min-w-0 items-center gap-2.5 border-b border-r \
                                 border-line-soft px-4 py-2 mid:border-b-0 mid:last:border-r-0"
                            href={ "/kill/" (kill.killmail_id) } {
                            IconImage icon=(Icon::art(kill.ship.id, TypeArt::Render)) px=ICON_CARD;
                            div class="flex min-w-0 flex-col" {
                                span class="font-mono text-[15px] font-semibold text-ink-strong \
                                            group-hover:text-accent" { (fmt::isk(kill.value)) }
                                span class="truncate text-ink-strong" { (kill.ship.name) }
                                span class="truncate text-xs text-ink-muted" { (kill.victim) }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// What the rows of a list beside the feed are.
#[derive(Clone, Copy)]
enum Kind {
    Ship,
    System,
    Alliance,
    Corporation,
    Character,
}

/// Renders the children followed by the lists beside a feed. Empty lists are left out.
#[component]
fn rail<'a, R: Renderable>(around: &'a Recent, children: &R) -> impl Renderable {
    let lists = &around.lists;
    let most_hour = around.hours.iter().copied().max().unwrap_or(0);

    maud! {
        aside class="grid grid-cols-[repeat(auto-fill,minmax(18rem,1fr))] items-start border-t \
                     border-line xl:block xl:border-t-0" {
            (children)
            Ranked heading="Ships flown" rows=(&lists.ships) kind=(Kind::Ship);
            Ranked heading="Top systems" rows=(&lists.systems) kind=(Kind::System);
            Ranked heading="Top alliances" rows=(&lists.alliances) kind=(Kind::Alliance);
            Ranked heading="Top corporations" rows=(&lists.corporations) kind=(Kind::Corporation);
            Ranked heading="Top pilots" rows=(&lists.characters) kind=(Kind::Character);
            @if most_hour > 0 {
                Panel heading="Activity by hour" note=(maud! { "UTC, " (HOUR_DAYS) " days" }) {
                    div class="flex h-[72px] items-end gap-0.5 border-b border-line-soft px-4 py-2.5" {
                        @for kills in around.hours {
                            div class="flex-1 bg-ink-muted"
                                style={ "height:" (Fixed(kills as f64 / most_hour as f64 * 100.0, 1)) "%" } {}
                        }
                    }
                }
            }
        }
    }
}

/// Renders a list ordered by kills.
#[component]
fn ranked<'a>(heading: &'a str, rows: &'a [Listed], kind: Kind) -> impl Renderable {
    maud! {
        @if let Some(most) = rows.first().map(|row| row.kills) {
            Panel heading=heading note=(maud! { "kills, " (LIST_DAYS) " days" }) {
                @for listed in rows {
                    div class="flex items-center gap-2.5 border-b border-line-soft px-4 py-1.5" {
                        RankedPicture listed=listed kind=kind;
                        div class="flex min-w-0 flex-1 flex-col gap-1" {
                            span class="truncate text-ink-strong" { RankedName listed=listed kind=kind; }
                            Bar share=(listed.kills as f64 / most as f64);
                        }
                        span class="w-12 text-right font-mono text-xs" { (fmt::number(listed.kills)) }
                    }
                }
            }
        }
    }
}

#[component]
fn ranked_picture<'a>(listed: &'a Listed, kind: Kind) -> impl Renderable {
    maud! {
        @match kind {
            Kind::Ship => IconImage icon=(Icon::of_type(listed.id)) px=ICON_ROW;
            Kind::System => span class="w-7 text-right text-xs" {
                @if let Some(status) = listed.system.as_ref().and_then(|system| system.security) {
                    Security status=status;
                }
            }
            Kind::Alliance => IconImage icon=(Icon::alliance(listed.id)) px=ICON_ROW;
            Kind::Corporation => IconImage icon=(Icon::corporation(listed.id)) px=ICON_ROW;
            Kind::Character => IconImage icon=(Icon::character(listed.id)) px=ICON_ROW;
        }
    }
}

#[component]
fn ranked_name<'a>(listed: &'a Listed, kind: Kind) -> impl Renderable {
    let path = match kind {
        Kind::Ship => "ship",
        Kind::System => "system",
        Kind::Alliance => "alliance",
        Kind::Corporation => "corporation",
        Kind::Character => "character",
    };

    maud! {
        @if listed.has_page {
            EntityLink href=(attribute! { "/" (path) "/" (listed.id) }) { (listed.name) }
        } @else {
            (listed.name)
        }
    }
}

#[component]
fn bar(share: f64) -> impl Renderable {
    maud! {
        div class="h-1 bg-line-soft" {
            div class="h-1 bg-ink-muted" style={ "width:" (Fixed(share * 100.0, 1)) "%" } {}
        }
    }
}

#[component]
fn table<'a>(entries: &'a [Entry], grid: &'a str, sides: bool) -> impl Renderable {
    maud! {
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
                    Row entry=entry grid=grid sides=sides;
                }
            }
        }
    }
}

#[component]
fn row<'a>(entry: &'a Entry, grid: &'a str, sides: bool) -> impl Renderable {
    let href = attribute! { "/kill/" (entry.id) };

    maud! {
        div.(grid)."h-12 border-b border-line-soft".bg-loss-surface[entry.loss] {
            @if sides {
                @if entry.loss {
                    span class={ (TAG) " text-loss" } { "loss" }
                } @else {
                    span class={ (TAG) " text-kill" } { "kill" }
                }
            }
            a class="font-mono text-xs text-ink-muted hover:text-accent" href=(href) {
                (fmt::timestamp(entry.time))
            }
            a class="text-right font-mono text-ink-strong hover:text-accent" href=(href) {
                (entry.value.map(fmt::isk))
            }
            a href=(href) { IconImage icon=(Icon::of_type(entry.ship.id)) px=ICON_ROW; }
            div class="flex min-w-0 flex-col" {
                a class="truncate font-medium text-ink-strong hover:text-accent" href=(href) {
                    (entry.ship.name)
                }
                span class="truncate text-xs" { SystemLine system=(&entry.system); }
            }
            PartyCells party=(&entry.victim) unknown="Unknown pilot" independent=(Some("Independent")) {}
            PartyCells party=(&entry.final_blow) unknown="Unknown attacker" independent=(None) {
                Involved entry=entry;
            }
        }
    }
}

/// Renders the note after the name of the final blow.
///
/// This is the tag of the kill, or the number of other attackers if it has none.
#[component]
fn involved<'a>(entry: &'a Entry) -> impl Renderable {
    maud! {
        @if let Some(tag) = entry.tag {
            span.(TAG).shrink-0.text-kill[tag == Tag::Solo].text-ink-muted[tag != Tag::Solo] {
                (tag.text())
            }
        } @else if entry.attackers > 1 {
            span class="shrink-0 font-mono text-xs text-ink-muted" {
                "+" (fmt::number(entry.attackers - 1))
            }
        }
    }
}

/// Renders two cells, one with the corporation logo and one with the name and corporation.
///
/// `unknown` is shown as the name if there is neither a pilot nor a ship, and `independent` in
/// place of a missing corporation. The children go after the name.
#[component]
fn party_cells<'a, R: Renderable>(
    party: &'a Party,
    unknown: &'a str,
    independent: Option<&'a str>,
    children: &R,
) -> impl Renderable {
    let (character, ship) = (party.character.as_ref(), party.ship.as_ref());

    maud! {
        @if let Some(corporation) = &party.corporation {
            a href={ "/corporation/" (corporation.id) } {
                IconImage icon=(Icon::corporation(corporation.id)) px=ICON_ROW;
            }
        } @else {
            PartyIcon character=character ship=ship px=ICON_ROW;
        }
        div class="flex min-w-0 flex-col" {
            div class="flex items-baseline gap-2" {
                div class="truncate" {
                    PartyName character=character ship=ship unknown=unknown ship_href=(None);
                }
                (children)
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
