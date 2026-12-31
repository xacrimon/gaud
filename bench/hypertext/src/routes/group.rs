use crate::components::{Fact, Facts, Hero, Sides};
use crate::feed::{EntityFeed, KillEntity};
use crate::layout::Document;
use crate::prelude::*;
use shared::App;
pub use shared::routes::group::*;

pub fn show(cx: &App, found: &Group) -> impl Renderable {
    let activity = &found.activity;
    let id = found.id;
    maud! {
        Document cx=cx page_title=(&found.name) full_width=false {
            Hero picture=(None)
                kind="group"
                id=id
                name=(&found.name)
                stats=(&activity.stats)
                sides=(Sides::Both) {
                Facts {
                    Fact label="Types" { span class="font-mono" { (found.types) } }
                }
            }
            EntityFeed entity=(KillEntity::Group)
                id=id
                show=(activity.show)
                feed=(&activity.feed)
                around=(&activity.around);
        }
    }
}
