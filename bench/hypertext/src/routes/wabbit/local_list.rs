//! The page with systems whose local chat we read now, or have read before.

use super::addresses;
use super::frame::{Framed, Live, Piece, SystemName};
use super::listing::{Cell, Name, Row, Table};
use crate::components::{Empty, Note, SectionHead};
use crate::data::System;
use crate::fmt;
use crate::prelude::*;
use shared::App;
pub use shared::routes::wabbit::local_list::{Followed, ID, Local};

pub fn show(cx: &App, shown: &Local) -> impl Renderable {
    maud! {
        Framed cx=cx frame=(&shown.frame) {
            SectionHead heading="local" {
                Note { "who is in the same systems as our characters" }
            }
            Live link=(attribute! { "/_" (addresses::LOCAL) "/live" }) { LocalList shown=shown; }
        }
    }
}

/// Renders the partial that keeps the page up to date.
pub fn news(shown: &Local) -> impl Renderable {
    maud! { Piece id=ID { LocalList shown=shown; } }
}

#[component]
fn local_list<'a>(shown: &'a Local) -> impl Renderable {
    maud! {
        div id=(ID) {
            @if shown.followed.is_empty() {
                Empty message="None of our characters are in a system right now.";
            } @else {
                Table headings=(&["system", "pilots", "seen by", "since"]) {
                    @for one in &shown.followed {
                        FollowedRow one=one;
                    }
                }
            }
            @if !shown.silent.is_empty() {
                SectionHead heading="characters that can't see local" {}
                Table headings=(&["name", "system", "why"]) {
                    @for one in &shown.silent {
                        Row {
                            Name { (one.name) }
                            Cell { (one.system.as_deref().unwrap_or("not known yet")) }
                            Cell { (one.why) }
                        }
                    }
                }
            }
            @if !shown.before.is_empty() {
                SectionHead heading="watched before" {}
                Table headings=(&["system", "until"]) {
                    @for (system, at) in &shown.before {
                        Row {
                            Name { LocalLink system=system; }
                            Cell { (fmt::timestamp(*at)) }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn followed_row<'a>(one: &'a Followed) -> impl Renderable {
    maud! {
        Row {
            Name { LocalLink system=(&one.system); }
            Cell {
                @if let Some(live) = &one.live {
                    span class="text-ink-strong" { (fmt::number(live.count)) }
                } @else {
                    "hidden by EVE"
                }
            }
            Cell {
                @for (at, name) in one.by.iter().enumerate() {
                    @if at > 0 { ", " }
                    (name)
                }
            }
            Cell { (one.live.as_ref().map(|live| fmt::timestamp(live.since))) }
        }
    }
}

#[component]
fn local_link<'a>(system: &'a System) -> impl Renderable {
    let href = addresses::local(system.id);
    maud! { SystemName system=system href=(Some(&href)) region_href=(None); }
}

/// Renders how many pilots are in local for the card of a system on the map.
///
/// `count` is `None` if the system isn't being watched right now. Then this is when it was
/// last watched, or nothing if it never was.
#[component]
pub fn on_map(system_id: u64, count: Option<u64>, last_watched: Option<i64>) -> impl Renderable {
    maud! {
        @if count.is_some() || last_watched.is_some() {
            p {
                a class="text-ink-strong hover:text-accent" href=(addresses::local(system_id)) {
                    @if let Some(count) = count { (fmt::number(count)) " in local" } @else { "local" }
                }
                @if let (None, Some(at)) = (count, last_watched) {
                    span class="text-ink-muted" { ", last seen " (fmt::timestamp(at)) }
                }
            }
        }
    }
}
