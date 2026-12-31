//! The page with systems whose local chat we read now, or have read before.

use super::{addresses, frame, listing};
use crate::components;
use crate::fmt::{Number, Timestamp};
use maud::{Html, html};
use shared::App;
use shared::data::System;
pub use shared::routes::wabbit::local_list::*;

pub fn show(app: &App, shown: &Local) -> Html {
    let note = html! { "who is in the same systems as our characters" };
    let link = format!("/_{}/live", addresses::LOCAL);

    frame::page(
        app,
        &shown.frame,
        html! {
            (components::section_head("local", Some(note), None))
            (frame::live(&link, listed(shown)))
        },
    )
}

/// Renders the partial that keeps the page up to date.
pub fn news(shown: &Local) -> Html {
    frame::piece(ID, listed(shown))
}

fn listed(shown: &Local) -> Html {
    html! {
        div id=(ID) {
            @if shown.followed.is_empty() {
                (components::empty("None of our characters are in a system right now."))
            } @else {
                (listing::table_of(&["system", "pilots", "seen by", "since"], html! {
                    @for one in &shown.followed { (followed(one)) }
                }))
            }
            @if !shown.silent.is_empty() {
                (components::section_head("characters that can't see local", None, None))
                (listing::table_of(&["name", "system", "why"], html! {
                    @for one in &shown.silent {
                        (listing::row(html! {
                            (listing::name(&one.name))
                            (listing::cell(one.system.as_deref().unwrap_or("not known yet")))
                            (listing::cell(&one.why))
                        }))
                    }
                }))
            }
            @if !shown.before.is_empty() {
                (components::section_head("watched before", None, None))
                (listing::table_of(&["system", "until"], html! {
                    @for (system, at) in &shown.before {
                        (listing::row(html! {
                            (listing::name(link(system)))
                            (listing::cell(Timestamp(*at)))
                        }))
                    }
                }))
            }
        }
    }
}

fn followed(one: &Followed) -> Html {
    listing::row(html! {
        (listing::name(link(&one.system)))
        (listing::cell(html! {
            @match &one.live {
                Some(live) => span class="text-ink-strong" { (Number(live.count)) }
                None => "hidden by EVE",
            }
        }))
        (listing::cell(one.by.join(", ")))
        (listing::cell(html! {
            @if let Some(live) = &one.live { (Timestamp(live.since)) }
        }))
    })
}

fn link(system: &System) -> Html {
    frame::system(system, Some(&addresses::local(system.id)), None)
}

/// Renders how many pilots are in local for the card of a system on the map.
///
/// `count` is `None` if the system isn't being watched right now. Then this is when it was
/// last watched, or `None` if it never was.
pub fn on_map(system_id: u64, count: Option<u64>, last_watched: Option<i64>) -> Option<Html> {
    if count.is_none() && last_watched.is_none() {
        return None;
    }

    Some(html! {
        p {
            a class="text-ink-strong hover:text-accent" href=(addresses::local(system_id)) {
                @match count {
                    Some(count) => { (Number(count)) " in local" }
                    None => "local",
                }
            }
            @if let (None, Some(at)) = (count, last_watched) {
                span class="text-ink-muted" { ", last seen " (Timestamp(at)) }
            }
        }
    })
}
