//! The page with systems whose local chat we read now, or have read before.

use super::{addresses, frame, listing};
use crate::components;
use crate::fmt::{Number, Timestamp};
use maud::{ToHtml, html_lazy};
use shared::App;
use shared::data::System;
pub use shared::routes::wabbit::local_list::*;

pub fn show(app: &App, shown: &Local) -> impl ToHtml {
    frame::page(
        app,
        &shown.frame,
        html_lazy! {
            (components::section_head(
                "local",
                components::note("who is in the same systems as our characters"),
            ))
            (frame::live(format_args!("/_{}/live", addresses::LOCAL), listed(shown)))
        },
    )
}

/// Renders the partial that keeps the page up to date.
pub fn news(shown: &Local) -> impl ToHtml {
    frame::piece(ID, listed(shown))
}

fn listed(shown: &Local) -> impl ToHtml {
    html_lazy! {
        div id=(ID) {
            @if shown.followed.is_empty() {
                (components::empty("None of our characters are in a system right now."))
            } @else {
                (listing::table_of(&["system", "pilots", "seen by", "since"], html_lazy! {
                    @for one in &shown.followed { (followed(one)) }
                }))
            }
            @if !shown.silent.is_empty() {
                (components::section_head("characters that can't see local", ""))
                (listing::table_of(&["name", "system", "why"], html_lazy! {
                    @for one in &shown.silent {
                        (listing::row(html_lazy! {
                            (listing::name(&one.name))
                            (listing::cell(one.system.as_deref().unwrap_or("not known yet")))
                            (listing::cell(&one.why))
                        }))
                    }
                }))
            }
            @if !shown.before.is_empty() {
                (components::section_head("watched before", ""))
                (listing::table_of(&["system", "until"], html_lazy! {
                    @for (system, at) in &shown.before {
                        (listing::row(html_lazy! {
                            (listing::name(link(system)))
                            (listing::cell(Timestamp(*at)))
                        }))
                    }
                }))
            }
        }
    }
}

fn followed(one: &Followed) -> impl ToHtml {
    listing::row(html_lazy! {
        (listing::name(link(&one.system)))
        (listing::cell(html_lazy! {
            @match &one.live {
                Some(live) => span class="text-ink-strong" { (Number(live.count)) }
                None => "hidden by EVE",
            }
        }))
        (listing::cell(html_lazy! {
            @for (at, name) in one.by.iter().enumerate() {
                @if at > 0 { ", " }
                (name)
            }
        }))
        (listing::cell(html_lazy! {
            @if let Some(live) = &one.live { (Timestamp(live.since)) }
        }))
    })
}

fn link(system: &System) -> impl ToHtml {
    html_lazy! {
        (frame::system(system, Some(&addresses::local(system.id)), None))
    }
}

/// Renders how many pilots are in local for the card of a system on the map.
///
/// `count` is `None` if the system isn't being watched right now. Then this is when it was
/// last watched, or `None` if it never was.
pub fn on_map(
    system_id: u64,
    count: Option<u64>,
    last_watched: Option<i64>,
) -> Option<impl ToHtml> {
    if count.is_none() && last_watched.is_none() {
        return None;
    }

    Some(html_lazy! {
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
