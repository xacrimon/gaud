//! The page with systems whose local chat we read now, or have read before.

use super::{addresses, frame, listing};
use crate::components;
use crate::data::System;
use crate::{App, fmt};
use gaud::{Html, component, html, text};
pub use shared::routes::wabbit::local_list::*;

pub fn show<'a>(cx: &'a App, shown: &'a Local) -> Html<'a> {
    html!(cx,
        @frame::page(&shown.frame) {
            @components::section_head("local") {
                @components::note { "who is in the same systems as our characters" }
            }
            @frame::live(text!("/_" (addresses::LOCAL) "/live")) { @listed(shown) }
        }
    )
}

/// Renders the partial that keeps the page up to date.
pub fn news<'a>(cx: &'a App, shown: &'a Local) -> Html<'a> {
    html!(cx, @frame::piece(ID) { @listed(shown) })
}

#[component]
fn listed(cx: &App, shown: &Local) -> Html {
    html!(cx,
        div id=(ID) {
            @if shown.followed.is_empty() {
                @components::empty("None of our characters are in a system right now.")
            } @else {
                @listing::table_of(&["system", "pilots", "seen by", "since"]) {
                    @for one in &shown.followed {
                        @followed(one)
                    }
                }
            }
            @if !shown.silent.is_empty() {
                @components::section_head("characters that can't see local") {}
                @listing::table_of(&["name", "system", "why"]) {
                    @for one in &shown.silent {
                        @listing::row {
                            @listing::name { (one.name) }
                            @listing::cell { (one.system.as_deref().unwrap_or("not known yet")) }
                            @listing::cell { (one.why) }
                        }
                    }
                }
            }
            @if !shown.before.is_empty() {
                @components::section_head("watched before") {}
                @listing::table_of(&["system", "until"]) {
                    @for (system, at) in &shown.before {
                        @listing::row {
                            @listing::name { @link(system) }
                            @listing::cell { (fmt::timestamp(*at)) }
                        }
                    }
                }
            }
        }
    )
}

#[component]
fn followed(cx: &App, one: &Followed) -> Html {
    html!(cx,
        @listing::row {
            @listing::name { @link(&one.system) }
            @listing::cell {
                @match &one.live {
                    None => "hidden by EVE",
                    Some(live) => span class="text-ink-strong" { (fmt::number(live.count)) }
                }
            }
            @listing::cell {
                @for (at, name) in one.by.iter().enumerate() {
                    @if at > 0 { ", " }
                    (name)
                }
            }
            @listing::cell {
                @if let Some(live) = &one.live { (fmt::timestamp(live.since)) }
            }
        }
    )
}

#[component]
fn link(cx: &App, system: &System) -> Html {
    html!(cx, @frame::system(system, Some(&addresses::local(system.id)), None))
}

/// Renders how many pilots are in local for the card of a system on the map.
///
/// `count` is `None` if the system isn't being watched right now. Then this is when it was
/// last watched, or `None` if it never was.
#[component]
pub fn on_map(
    cx: &App,
    system_id: u64,
    count: Option<u64>,
    last_watched: Option<i64>,
) -> Option<Html> {
    if count.is_none() && last_watched.is_none() {
        return None;
    }

    Some(html!(cx,
        p {
            a class="text-ink-strong hover:text-accent" href=(addresses::local(system_id)) {
                @match count {
                    Some(count) => { (fmt::number(count)) " in local" }
                    None => "local",
                }
            }
            @if let (None, Some(at)) = (count, last_watched) {
                span class="text-ink-muted" { ", last seen " (fmt::timestamp(at)) }
            }
        }
    ))
}
