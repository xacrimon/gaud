//! The page with the Triglavian sites in Pochven: those that are up, and when each came and went.
//!
//! Both lists use the filter from the form between them, which is stored in the query string.
//! The first page is kept up to date. It also lists our characters there, since they are who
//! sees the sites, and has the form that sends more of them.

use super::addresses;
use super::filter_fields::{Asked, FilterFields};
use super::filters::Source;
use super::frame::{Framed, Live, Piece, SystemName};
use super::history_list::UNSEEN;
use super::listing::{
    ADDING, Action, CELL, Cell, Failure, Last, Name, Posting, Problem, Row, Table,
};
use super::paging::{Foot, PeriodRow, Scroller};
use crate::components::{Actions, Empty, LABEL, Note, SUBMIT, SectionHead};
use crate::data::{Named, System};
use crate::fmt;
use crate::prelude::*;
use shared::App;
pub use shared::routes::wabbit::site_list::*;

pub fn sites_page(cx: &App, sites: &Sites) -> impl Renderable {
    maud! { Framed cx=cx frame=(&sites.frame) { SiteLists cx=cx shown=(&sites.shown); } }
}

/// Renders an update to the first page, as the stream sends it.
pub fn sites_live(cx: &App, sites: &Sites) -> impl Renderable {
    let shown = &sites.shown;
    maud! {
        Piece id=PRESENT { PresentList ours=(&shown.ours); }
        Piece id=UP { CurrentSites cx=cx shown=shown; }
        Piece id=HEAD { Head shown=shown; }
        Piece id=CHANGES { Changes shown=shown; }
    }
}

/// Renders our characters in response to an order to send one to Pochven.
pub fn travel(refused: &Refused) -> impl Renderable {
    maud! { Characters ours=(&refused.ours) problem=(Some(&refused.problem)); }
}

#[component]
fn site_lists<'a>(cx: &'a App, shown: &'a Shown) -> impl Renderable {
    let asked = &shown.asked;
    let first = asked.scrolled.before.is_empty();
    let content = maud! {
        // This isn't about the filter or the period, so the other pages leave it out.
        @if first {
            Characters ours=(&shown.ours) problem=(None);
        }
        CurrentSites cx=cx shown=shown;
        Head shown=shown;
        form class="flex flex-col gap-3 border-b border-line px-4 py-3" action=(addresses::SITES) {
            FilterFields typed=(&asked.typed)
                mistakes=(&asked.mistakes)
                sources=(&[Source::Sites])
                places=true
                id="sites";
            PeriodRow now=(cx.now) asked=(&asked.scrolled.period) to=(|since: &str, until: &str| {
                asked.link(addresses::SITES, &[("from", since), ("until", until)])
            });
        }
        Changes shown=shown;
    };

    maud! {
        @if first && asked.mistakes.0.is_empty() {
            Live link=(asked.link(&format!("/_{}/live", addresses::SITES), &[])) { (content) }
        } @else {
            (content)
        }
    }
}

/// Renders our characters. `problem` is the reason one couldn't be sent.
#[component]
fn characters<'a>(ours: &'a Ours, problem: Option<&'a str>) -> impl Renderable {
    maud! {
        div id=(CHARACTERS) {
            Problem why=problem;
            SectionHead heading="our characters" {
                Note { "each sees who is in its system" }
            }
            @if !ours.idle.is_empty() {
                SendForm idle=(&ours.idle);
            }
            PresentList ours=ours;
        }
    }
}

/// Renders the form that sends a character to Pochven.
#[component]
fn send_form<'a>(idle: &'a [Named]) -> impl Renderable {
    maud! {
        Posting post=(attribute! { (addresses::SITES) "/travel" })
            target=CHARACTERS
            class=(Some(ADDING))
            problems=(&[422])
            reset=false {
            Failure why="Could not send that character.";
            label class=(LABEL) for="traveller" { "send to pochven" }
            div class="flex max-w-2xl flex-wrap gap-1.5" {
                select class="h-[30px] border border-line-strong bg-bg px-2 font-mono text-xs"
                    id="traveller"
                    name="character_id" {
                    @for character in idle {
                        option value=(character.id) { (character.name) }
                    }
                }
                button class=(SUBMIT) type="submit" { "send" }
            }
            p class="font-mono text-xs text-ink-muted" {
                "The character docks in an NPC station, in a system where none of the others are if \
                 possible. From outside Pochven it first flies to Jita and buys a filament with its \
                 own ISK, for which it claims the daily goal for gate jumps if needed. It leaves any \
                 ship but a corvette behind, and may get killed on the way."
            }
        }
    }
}

#[component]
fn present_list<'a>(ours: &'a Ours) -> impl Renderable {
    maud! {
        div id=(PRESENT) {
            @if ours.present.is_empty() {
                Empty message="None are in Pochven or on their way there.";
            } @else {
                Table headings=(&["name", "system", "where", ""]) {
                    @for one in &ours.present {
                        Row {
                            Name { (one.name) }
                            Cell {
                                @if let Some(location) = &one.location {
                                    SystemName system=(&location.system) href=(None) region_href=(None);
                                }
                            }
                            Cell { Whereabouts one=one; }
                            // A character without an order gets an empty cell.
                            Last { @if one.has_order { Stop one=one; } }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn stop<'a>(one: &'a Present) -> impl Renderable {
    maud! {
        Action name="stop"
            post=(attribute! { (addresses::SITES) "/travel/" (one.id) "/stop" })
            target=CHARACTERS
            confirm=(Some(attribute! {
                "Stop sending " (one.name) " to Pochven? "
                "If it is in space, it will still dock at the station it is flying to."
            }));
    }
}

/// Renders where a character is, and how its order is going if it has one.
#[component]
fn whereabouts<'a>(one: &'a Present) -> impl Renderable {
    // Neither is about anything if the character has no order.
    let why_stuck = one.why_stuck.as_ref().filter(|_| one.has_order);
    let heading = one.heading.as_ref().filter(|_| one.has_order);

    maud! {
        @if let Some(location) = &one.location {
            (place(location))
            @if let Some(why) = why_stuck {
                ", "
                span class="text-loss" { (why) }
            } @else if let Some(heading) = heading {
                @if heading.to_jita && heading.left == 0 {
                    ", getting a filament"
                } @else {
                    ", on its way to " (heading.end) ", " (fmt::counted(heading.left, "jump")) " left"
                }
            }
        } @else {
            span class="text-loss" { "not online, goes on once it is" }
        }
    }
}

#[component]
fn current_sites<'a>(cx: &'a App, shown: &'a Shown) -> impl Renderable {
    let ordered = shown.up.as_ref().map(|up| {
        let mut ordered: Vec<&Up> = up.iter().collect();
        ordered.sort_by_key(|one| (&one.system.name, &one.site));
        ordered
    });

    maud! {
        div id=(UP) {
            @if let Some(up) = &ordered {
                @let heading = format!("sites: {} up", up.len());
                SectionHead heading=(&heading) {
                    Note { Checked cx=cx shown=shown; }
                }
                @if shown.heard.is_none() {
                    Empty message="We haven't got the sites from EVE yet.";
                } @else if !up.is_empty() {
                    Table headings=(&["system", "site", "up for", "first seen"]) {
                        @for one in up {
                            UpRow cx=cx one=one shown=shown;
                        }
                    }
                } @else if shown.asked.is_everything() {
                    Empty message="No sites.";
                } @else {
                    Empty message="No sites match the filter.";
                }
            }
        }
    }
}

/// Renders how old the list is, and what it takes to update it if nobody is watching.
#[component]
fn checked<'a>(cx: &'a App, shown: &'a Shown) -> impl Renderable {
    maud! {
        @match shown.heard.filter(|_| shown.is_watched) {
            Some(heard) => {
                span class="text-kill" { "watched" }
                ", last checked " (fmt::duration(cx.now - heard)) " ago"
            }
            None => {
                span class="text-loss" { "not watched" }
                @if let Some(heard) = shown.heard {
                    " since " (fmt::timestamp(heard))
                }
                ", which takes a character in Pochven with an up-to-date skynet"
            }
        }
    }
}

#[component]
fn up_row<'a>(cx: &'a App, one: &'a Up, shown: &'a Shown) -> impl Renderable {
    // If nobody is watching, we only know that it was there until then.
    let until = if shown.is_watched {
        cx.now
    } else {
        shown.heard.unwrap_or(cx.now)
    };
    let known = one.since_known && shown.is_watched;

    maud! {
        Row {
            Name { SystemLink system=(&one.system) asked=(&shown.asked); }
            Cell { SiteName name=(&one.site); }
            Cell { (fmt::stay(until - one.since, known)) }
            Cell { (fmt::timestamp(one.since)) }
        }
    }
}

#[component]
fn head<'a>(shown: &'a Shown) -> impl Renderable {
    let pager = pager(shown);

    maud! {
        div id=(HEAD) {
            SectionHead heading="history" {
                Note { "newest first, times can be some minutes late" }
                @if let Some(pager) = &pager {
                    Actions { (pager) }
                }
            }
        }
    }
}

fn pager(shown: &Shown) -> Option<Scroller> {
    let asked = &shown.asked;
    Scroller::new(
        (!asked.scrolled.before.is_empty()).then(|| asked.link(addresses::SITES, &[])),
        shown
            .older
            .as_ref()
            .map(|older| asked.link(addresses::SITES, &[("before", older)])),
    )
}

#[component]
fn changes<'a>(shown: &'a Shown) -> impl Renderable {
    let nothing = if !shown.asked.mistakes.0.is_empty() {
        "The filter has errors, see above."
    } else if shown.asked.is_everything() {
        "Nothing yet."
    } else {
        "Nothing matches the filter."
    };
    let pager = pager(shown);

    maud! {
        div id=(CHANGES) {
            @if shown.changes.is_empty() {
                Empty message=nothing;
            } @else {
                Table headings=(&["time", "system", "change"]) {
                    @for change in &shown.changes {
                        ChangeRow change=change asked=(&shown.asked);
                    }
                }
            }
            Foot scroller=(pager.as_ref());
        }
    }
}

#[component]
fn change_row<'a>(change: &'a SiteChange, asked: &'a Asked) -> impl Renderable {
    maud! {
        tr class="border-b border-line-soft" {
            td class={ (CELL) " text-ink-muted md:whitespace-nowrap" } { (fmt::timestamp(change.at)) }
            td class={ (CELL) " md:whitespace-nowrap" } { SystemLink system=(&change.system) asked=asked; }
            // `w-full` makes this cell take the remaining width.
            td class={ (CELL) " w-full text-ink-muted" } {
                SiteName name=(&change.site);
                " "
                @if change.appeared {
                    span class="text-kill" { "appeared" }
                } @else {
                    span class="text-loss" { "gone" }
                }
                " "
                @if !change.seen { (UNSEEN) }
                // The time is never exact, since we only see the sites every few minutes.
                @if let Some(lasted) = change.lasted {
                    @if !change.seen { ", " }
                    @if change.lasted_known {
                        "after about " (fmt::duration(lasted))
                    } @else {
                        "after " (fmt::stay(lasted, false))
                    }
                }
            }
        }
    }
}

#[component]
fn site_name<'a>(name: &'a str) -> impl Renderable {
    maud! { span class="text-ink-strong" { (name) } }
}

/// Renders a system that links to the same page for just that system.
#[component]
fn system_link<'a>(system: &'a System, asked: &'a Asked) -> impl Renderable {
    let there = asked.link(
        addresses::SITES,
        &[("places", &format!("#{}", system.id)), ("exclude", "")],
    );

    maud! { SystemName system=system href=(Some(&there)) region_href=(None); }
}
