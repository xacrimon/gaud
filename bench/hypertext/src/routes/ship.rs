//! The page of a type that can be the ship on a killmail.

use crate::components::{EntityLink, Fact, Facts, Hero, Icon, Sides};
use crate::feed::{EntityFeed, KillEntity};
use crate::layout::Document;
use crate::prelude::*;
use shared::App;
pub use shared::routes::ship::*;

pub fn show(cx: &App, found: &Ship) -> impl Renderable {
    let activity = &found.activity;
    let id = found.id;
    maud! {
        Document cx=cx page_title=(&found.name) full_width=false {
            Hero picture=(Some(Icon::art(id, found.art)))
                kind=(found.kind)
                id=id
                name=(&found.name)
                stats=(&activity.stats)
                sides=(Sides::Both) {
                Facts {
                    @if let Some(group) = &found.group {
                        Fact label="Group" {
                            EntityLink href=(attribute! { "/group/" (group.id) }) { (group.name) }
                        }
                    }
                }
            }
            EntityFeed entity=(KillEntity::Ship)
                id=id
                show=(activity.show)
                feed=(&activity.feed)
                around=(&activity.around);
        }
    }
}
