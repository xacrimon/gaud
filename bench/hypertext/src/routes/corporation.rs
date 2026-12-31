use crate::components::{EntityLink, Fact, Facts, GoneTag, Hero, Icon, Sides};
use crate::feed::{EntityFeed, KillEntity};
use crate::fmt;
use crate::layout::Document;
use crate::prelude::*;
use shared::App;
pub use shared::routes::corporation::*;

pub fn show(cx: &App, found: &Corporation) -> impl Renderable {
    let activity = &found.activity;
    let id = found.id;
    maud! {
        Document cx=cx page_title=(&found.name) full_width=false {
            Hero picture=(Some(Icon::corporation(id)))
                kind="corporation"
                id=id
                name=(&found.name)
                stats=(&activity.stats)
                sides=(Sides::Both) {
                div class="flex items-center gap-2" {
                    span class="font-mono text-ink-muted" { "[" (found.ticker) "]" }
                    @if found.closed { GoneTag how="closed"; }
                }
                Facts {
                    Fact label="Members" { (found.member_count) }
                    @if let Some(founded) = found.date_founded {
                        Fact label="Founded" { (fmt::date(founded)) }
                    }
                    @if let Some(alliance_id) = found.alliance_id {
                        Fact label="Alliance" {
                            EntityLink href=(attribute! { "/alliance/" (alliance_id) }) {
                                @match &found.alliance_name {
                                    Some(name) => (name),
                                    None => { "#" (alliance_id) }
                                }
                            }
                        }
                    }
                }
            }
            EntityFeed entity=(KillEntity::Corporation)
                id=id
                show=(activity.show)
                feed=(&activity.feed)
                around=(&activity.around);
        }
    }
}
