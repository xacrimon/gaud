//! The page with the Triglavian sites in Pochven: those that are up, and when each came and went.
//!
//! Both lists use the filter from the form between them, which is stored in the query string.
//! The first page is kept up to date. It also lists our characters there, since they are who
//! sees the sites, and has the form that sends more of them.

use super::filter_fields::{self, Asked};
use super::filters::Source;
use super::frame;
use super::history_list::UNSEEN;
use super::listing::{self, CELL};
use super::{addresses, paging};
use crate::components::{self, LABEL, SUBMIT};
use crate::data::{Named, System};
use crate::{App, fmt};
use gaud::{Html, component, html, text};
pub use shared::routes::wabbit::site_list::*;

pub fn sites_page<'a>(cx: &'a App, sites: &'a Sites) -> Html<'a> {
    html!(cx, @frame::page(&sites.frame) { @render(&sites.shown) })
}

/// Renders an update to the first page, as the stream sends it.
pub fn sites_live<'a>(cx: &'a App, sites: &'a Sites) -> Html<'a> {
    news(cx, &sites.shown)
}

/// Renders our characters in response to an order to send one to Pochven.
pub fn travel<'a>(cx: &'a App, refused: &'a Refused) -> Html<'a> {
    characters(cx, &refused.ours, Some(&refused.problem))
}

#[component]
fn render(cx: &App, shown: &Shown) -> Html {
    let asked = &shown.asked;
    let first = asked.scrolled.before.is_empty();
    let content = html!(cx,
        // This isn't about the filter or the period, so the other pages leave it out.
        @if first {
            @characters(&shown.ours, None)
        }
        @up(shown)
        @head(shown)
        form class="flex flex-col gap-3 border-b border-line px-4 py-3" action=(addresses::SITES) {
            @filter_fields::render(&asked.typed, &asked.mistakes, &[Source::Sites], true, "sites")
            @paging::period_row(&asked.scrolled.period, &|since, until| {
                asked.link(addresses::SITES, &[("from", since), ("until", until)])
            })
        }
        @changes(shown)
    );

    html!(cx,
        @if !first || !asked.mistakes.0.is_empty() {
            (content)
        } @else {
            @frame::live(&asked.link(&format!("/_{}/live", addresses::SITES), &[]), &content)
        }
    )
}

/// Renders the partials that keep the first page up to date.
#[component]
fn news(cx: &App, shown: &Shown) -> Html {
    html!(cx,
        @frame::piece(PRESENT) { @present(&shown.ours) }
        @frame::piece(UP) { @up(shown) }
        @frame::piece(HEAD) { @head(shown) }
        @frame::piece(CHANGES) { @changes(shown) }
    )
}

/// Renders our characters. `problem` is the reason one couldn't be sent.
#[component]
fn characters(cx: &App, ours: &Ours, problem: Option<&str>) -> Html {
    html!(cx,
        div id=(CHARACTERS) {
            @listing::problem(problem)
            @components::section_head("our characters") {
                @components::note { "each sees who is in its system" }
            }
            @if !ours.idle.is_empty() {
                @send(&ours.idle)
            }
            @present(ours)
        }
    )
}

/// Renders the form that sends a character to Pochven.
#[component]
fn send(cx: &App, idle: &[Named]) -> Html {
    html!(cx,
        @listing::posting(
            text!((addresses::SITES) "/travel"),
            CHARACTERS,
            Some(listing::ADDING),
            &[422],
            false,
        ) {
            @listing::failure("Could not send that character.")
            label class=<LABEL> for="traveller" { "send to pochven" }
            div class="flex max-w-2xl flex-wrap gap-1.5" {
                select class="h-[30px] border border-line-strong bg-bg px-2 font-mono text-xs"
                    id="traveller"
                    name="character_id" {
                    @for character in idle {
                        option value=(character.id) { (character.name) }
                    }
                }
                button class=<SUBMIT> type="submit" { "send" }
            }
            p class="font-mono text-xs text-ink-muted" {
                "The character docks in an NPC station, in a system where none of the others are if \
                 possible. From outside Pochven it first flies to Jita and buys a filament with its \
                 own ISK, for which it claims the daily goal for gate jumps if needed. It leaves any \
                 ship but a corvette behind, and may get killed on the way."
            }
        }
    )
}

#[component]
fn present(cx: &App, ours: &Ours) -> Html {
    html!(cx,
        div id=(PRESENT) {
            @if ours.present.is_empty() {
                @components::empty("None are in Pochven or on their way there.")
            } @else {
                @listing::table_of(&["name", "system", "where", ""]) {
                    @for one in &ours.present {
                        @listing::row {
                            @listing::name { (one.name) }
                            @listing::cell {
                                @if let Some(location) = &one.location {
                                    @frame::system(&location.system, None, None)
                                }
                            }
                            @listing::cell { @whereabouts(one) }
                            // A character without an order gets an empty cell.
                            @listing::last { @if one.has_order { @stop(one) } }
                        }
                    }
                }
            }
        }
    )
}

#[component]
fn stop(cx: &App, one: &Present) -> Html {
    html!(cx,
        @listing::action(
            "stop",
            text!((addresses::SITES) "/travel/" (one.id) "/stop"),
            CHARACTERS,
            Some(text!(
                "Stop sending " (one.name) " to Pochven? "
                "If it is in space, it will still dock at the station it is flying to."
            )),
        )
    )
}

/// Renders where a character is, and how its order is going if it has one.
#[component]
fn whereabouts(cx: &App, one: &Present) -> Html {
    html!(cx,
        @match &one.location {
            None => span class="text-loss" { "not online, goes on once it is" },
            Some(location) => {
                (place(location))
                @if !one.has_order {
                } @else if let Some(why) = &one.why_stuck {
                    ", "
                    span class="text-loss" { (why) }
                } @else if let Some(heading) = &one.heading {
                    @if heading.to_jita && heading.left == 0 {
                        ", getting a filament"
                    } @else {
                        ", on its way to " (heading.end) ", " (fmt::counted(heading.left, "jump")) " left"
                    }
                }
            }
        }
    )
}

#[component]
fn up(cx: &App, shown: &Shown) -> Html {
    let Some(up) = &shown.up else {
        return html!(cx, div id=(UP) {});
    };

    let mut ordered: Vec<&Up> = up.iter().collect();
    ordered.sort_by_key(|one| (&one.system.name, &one.site));

    html!(cx,
        div id=(UP) {
            @components::section_head(&format!("sites: {} up", up.len())) {
                @components::note { @checked(shown) }
            }
            @if shown.heard.is_none() {
                @components::empty("We haven't got the sites from EVE yet.")
            } @else if ordered.is_empty() {
                @components::empty(
                    if shown.asked.is_everything() { "No sites." } else { "No sites match the filter." }
                )
            } @else {
                @listing::table_of(&["system", "site", "up for", "first seen"]) {
                    @for one in &ordered {
                        @up_row(one, shown)
                    }
                }
            }
        }
    )
}

/// Renders how old the list is, and what it takes to update it if nobody is watching.
#[component]
fn checked(cx: &App, shown: &Shown) -> Html {
    html!(cx,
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
    )
}

#[component]
fn up_row(cx: &App, one: &Up, shown: &Shown) -> Html {
    // If nobody is watching, we only know that it was there until then.
    let until = if shown.is_watched {
        cx.now
    } else {
        shown.heard.unwrap_or(cx.now)
    };
    let known = one.since_known && shown.is_watched;

    html!(cx,
        @listing::row {
            @listing::name { @system(&one.system, &shown.asked) }
            @listing::cell { @site(&one.site) }
            @listing::cell { (fmt::stay(until - one.since, known)) }
            @listing::cell { (fmt::timestamp(one.since)) }
        }
    )
}

#[component]
fn head(cx: &App, shown: &Shown) -> Html {
    html!(cx,
        div id=(HEAD) {
            @components::section_head("history") {
                @components::note { "newest first, times can be some minutes late" }
                @components::actions(pager(cx, shown).as_ref())
            }
        }
    )
}

fn pager<'a>(cx: &'a App, shown: &'a Shown) -> Option<Html<'a>> {
    let asked = &shown.asked;
    paging::scroller(
        cx,
        (!asked.scrolled.before.is_empty()).then(|| asked.link(addresses::SITES, &[])),
        shown
            .older
            .as_ref()
            .map(|older| asked.link(addresses::SITES, &[("before", older)])),
    )
}

#[component]
fn changes(cx: &App, shown: &Shown) -> Html {
    let nothing = if !shown.asked.mistakes.0.is_empty() {
        "The filter has errors, see above."
    } else if shown.asked.is_everything() {
        "Nothing yet."
    } else {
        "Nothing matches the filter."
    };

    html!(cx,
        div id=(CHANGES) {
            @if shown.changes.is_empty() {
                @components::empty(nothing)
            } @else {
                @listing::table_of(&["time", "system", "change"]) {
                    @for change in &shown.changes {
                        @change_row(change, shown)
                    }
                }
            }
            @paging::foot(pager(cx, shown).as_ref())
        }
    )
}

#[component]
fn change_row(cx: &App, change: &SiteChange, shown: &Shown) -> Html {
    html!(cx,
        tr class="border-b border-line-soft" {
            td class={ <CELL> " text-ink-muted md:whitespace-nowrap" } { (fmt::timestamp(change.at)) }
            td class={ <CELL> " md:whitespace-nowrap" } { @system(&change.system, &shown.asked) }
            // `w-full` makes this cell take the remaining width.
            td class={ <CELL> " w-full text-ink-muted" } {
                @site(&change.site)
                " "
                span class=(if change.appeared { "text-kill" } else { "text-loss" }) {
                    (if change.appeared { "appeared" } else { "gone" })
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
    )
}

#[component]
fn site(cx: &App, name: &str) -> Html {
    html!(cx, span class="text-ink-strong" { (name) })
}

/// Renders a system that links to the same page for just that system.
#[component]
fn system(cx: &App, system: &System, asked: &Asked) -> Html {
    let there = asked.link(
        addresses::SITES,
        &[("places", &format!("#{}", system.id)), ("exclude", "")],
    );

    html!(cx, @frame::system(system, Some(&there), None))
}
