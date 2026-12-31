//! The page with the Triglavian sites in Pochven: those that are up, and when each came and went.
//!
//! Both lists use the filter from the form between them, which is stored in the query string.
//! The first page is kept up to date. It also lists our characters there, since they are who
//! sees the sites, and has the form that sends more of them.

use super::filter_fields::{self, Asked};
use super::filters::Source;
use super::history_list::UNSEEN;
use super::listing::{self, CELL};
use super::{addresses, frame, paging};
use crate::components::{self, LABEL, SUBMIT};
use crate::fmt::{self, Timestamp};
use maud::{ToHtml, html_lazy};
use shared::App;
use shared::data::{Named, System};
pub use shared::routes::wabbit::site_list::*;

pub fn sites_page(app: &App, sites: &Sites) -> impl ToHtml {
    frame::page(app, &sites.frame, render(app, &sites.shown))
}

/// Renders our characters in response to an order to send one to Pochven.
pub fn travel(refused: &Refused) -> impl ToHtml {
    characters(&refused.ours, Some(&refused.problem))
}

fn render(app: &App, shown: &Shown) -> impl ToHtml {
    let asked = &shown.asked;
    let first = asked.scrolled.before.is_empty();
    let content = html_lazy! {
        // This isn't about the filter or the period, so the other pages leave it out.
        @if first { (characters(&shown.ours, None)) }
        (up(app.now, shown))
        (head(shown))
        form class="flex flex-col gap-3 border-b border-line px-4 py-3" action=(addresses::SITES) {
            (filter_fields::render(&asked.typed, &asked.mistakes, &[Source::Sites], true, "sites"))
            (paging::period_row(app.now, &asked.scrolled.period, |since, until| {
                asked.link(addresses::SITES, &[("from", since), ("until", until)])
            }))
        }
        (changes(shown))
    };

    html_lazy! {
        @if first && asked.mistakes.0.is_empty() {
            (frame::live(asked.link(&format!("/_{}/live", addresses::SITES), &[]), &content))
        } @else {
            (content)
        }
    }
}

/// Renders the partials that keep the first page up to date, as the stream sends them.
pub fn sites_live(app: &App, sites: &Sites) -> impl ToHtml {
    let shown = &sites.shown;
    html_lazy! {
        (frame::piece(PRESENT, present(&shown.ours)))
        (frame::piece(UP, up(app.now, shown)))
        (frame::piece(HEAD, head(shown)))
        (frame::piece(CHANGES, changes(shown)))
    }
}

/// Renders our characters. `problem` is the reason one couldn't be sent.
fn characters(ours: &Ours, problem: Option<&str>) -> impl ToHtml {
    html_lazy! {
        div id=(CHARACTERS) {
            (listing::problem(problem))
            (components::section_head(
                "our characters",
                components::note("each sees who is in its system"),
            ))
            @if !ours.idle.is_empty() { (send(&ours.idle)) }
            (present(ours))
        }
    }
}

/// Renders the form that sends a character to Pochven.
fn send(idle: &[Named]) -> impl ToHtml {
    html_lazy! {
        (listing::posting(
            format_args!("{}/travel", addresses::SITES),
            CHARACTERS,
            Some(listing::ADDING),
            &[422],
            false,
            send_fields(idle),
        ))
    }
}

fn send_fields(idle: &[Named]) -> impl ToHtml {
    html_lazy! {
        (listing::failure("Could not send that character."))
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

fn present(ours: &Ours) -> impl ToHtml {
    html_lazy! {
        div id=(PRESENT) {
            @if ours.present.is_empty() {
                (components::empty("None are in Pochven or on their way there."))
            } @else {
                (listing::table_of(&["name", "system", "where", ""], html_lazy! {
                    @for one in &ours.present { (present_row(one)) }
                }))
            }
        }
    }
}

fn present_row(one: &Present) -> impl ToHtml {
    listing::row(html_lazy! {
        (listing::name(&one.name))
        (listing::cell(html_lazy! {
            @if let Some(location) = &one.location {
                (frame::system(&location.system, None, None))
            }
        }))
        (listing::cell(whereabouts(one)))
        // A character without an order gets an empty cell.
        (listing::last(html_lazy! {
            @if one.has_order { (stop(one)) }
        }))
    })
}

fn stop(one: &Present) -> impl ToHtml {
    html_lazy! {
        (listing::action(
            "stop",
            format_args!("{}/travel/{}/stop", addresses::SITES, one.id),
            CHARACTERS,
            Some(format_args!(
                "Stop sending {} to Pochven? If it is in space, it will still dock at the station \
                 it is flying to.",
                one.name,
            )),
        ))
    }
}

/// Renders where a character is, and how its order is going if it has one.
fn whereabouts(one: &Present) -> impl ToHtml {
    html_lazy! {
        @if let Some(location) = &one.location {
            (place(location))
            @if one.has_order { (progress(one)) }
        } @else {
            span class="text-loss" { "not online, goes on once it is" }
        }
    }
}

fn progress(one: &Present) -> impl ToHtml {
    html_lazy! {
        @match (&one.why_stuck, &one.heading) {
            (Some(why), _) => { ", " span class="text-loss" { (why) } }
            (None, Some(heading)) if heading.to_jita && heading.left == 0 => {
                ", getting a filament"
            }
            (None, Some(heading)) => {
                ", on its way to " (heading.end) ", " (fmt::counted(heading.left, "jump")) " left"
            }
            (None, None) => {}
        }
    }
}

fn up(now: i64, shown: &Shown) -> impl ToHtml {
    html_lazy! {
        div id=(UP) {
            @if let Some(up) = &shown.up { (sites_up_now(now, up, shown)) }
        }
    }
}

fn sites_up_now(now: i64, up: &[Up], shown: &Shown) -> impl ToHtml {
    let mut ordered: Vec<&Up> = up.iter().collect();
    ordered.sort_by_key(|one| (&one.system.name, &one.site));
    let nothing = if shown.asked.is_everything() {
        "No sites."
    } else {
        "No sites match the filter."
    };

    html_lazy! {
        (components::section_head(
            format_args!("sites: {} up", up.len()),
            components::note(checked(now, shown)),
        ))
        @if shown.heard.is_none() {
            (components::empty("We haven't got the sites from EVE yet."))
        } @else if ordered.is_empty() {
            (components::empty(nothing))
        } @else {
            @let ordered = &ordered;
            (listing::table_of(&["system", "site", "up for", "first seen"], html_lazy! {
                @for one in ordered { (up_row(now, one, shown)) }
            }))
        }
    }
}

/// Renders how old the list is, and what it takes to update it if nobody is watching.
fn checked(now: i64, shown: &Shown) -> impl ToHtml {
    html_lazy! {
        @match shown.heard {
            Some(heard) if shown.is_watched => {
                span class="text-kill" { "watched" }
                ", last checked " (fmt::duration(now - heard)) " ago"
            }
            heard => {
                span class="text-loss" { "not watched" }
                @if let Some(heard) = heard { " since " (Timestamp(heard)) }
                ", which takes a character in Pochven with an up-to-date skynet"
            }
        }
    }
}

fn up_row(now: i64, one: &Up, shown: &Shown) -> impl ToHtml {
    // If nobody is watching, we only know that it was there until then.
    let until = if shown.is_watched {
        now
    } else {
        shown.heard.unwrap_or(now)
    };
    let known = one.since_known && shown.is_watched;

    listing::row(html_lazy! {
        (listing::name(system(&one.system, &shown.asked)))
        (listing::cell(site(&one.site)))
        (listing::cell(maud::display(fmt::stay(until - one.since, known))))
        (listing::cell(Timestamp(one.since)))
    })
}

fn head(shown: &Shown) -> impl ToHtml {
    html_lazy! {
        div id=(HEAD) {
            (components::section_head("history", html_lazy! {
                (components::note("newest first, times can be some minutes late"))
                (components::actions(pager(shown)))
            }))
        }
    }
}

fn pager(shown: &Shown) -> Option<impl ToHtml> {
    let asked = &shown.asked;
    paging::scroller(
        (!asked.scrolled.before.is_empty()).then(|| asked.link(addresses::SITES, &[])),
        shown
            .older
            .as_ref()
            .map(|older| asked.link(addresses::SITES, &[("before", older)])),
    )
}

fn changes(shown: &Shown) -> impl ToHtml {
    let nothing = if !shown.asked.mistakes.0.is_empty() {
        "The filter has errors, see above."
    } else if shown.asked.is_everything() {
        "Nothing yet."
    } else {
        "Nothing matches the filter."
    };

    html_lazy! {
        div id=(CHANGES) {
            @if shown.changes.is_empty() {
                (components::empty(nothing))
            } @else {
                (listing::table_of(&["time", "system", "change"], html_lazy! {
                    @for change in &shown.changes { (change_row(change, shown)) }
                }))
            }
            (paging::foot(pager(shown)))
        }
    }
}

fn change_row(change: &SiteChange, shown: &Shown) -> impl ToHtml {
    html_lazy! {
        tr class="border-b border-line-soft" {
            td class={ (CELL) " text-ink-muted md:whitespace-nowrap" } { (Timestamp(change.at)) }
            td class={ (CELL) " md:whitespace-nowrap" } { (system(&change.system, &shown.asked)) }
            // `w-full` makes this cell take the remaining width.
            td class={ (CELL) " w-full text-ink-muted" } {
                (site(&change.site))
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

fn site(name: &str) -> impl ToHtml {
    html_lazy! {
        span class="text-ink-strong" { (name) }
    }
}

/// Renders a system that links to the same page for just that system.
fn system(system: &System, asked: &Asked) -> impl ToHtml {
    let there = asked.link(
        addresses::SITES,
        &[("places", &format!("#{}", system.id)), ("exclude", "")],
    );
    html_lazy! {
        (frame::system(system, Some(&there), None))
    }
}
