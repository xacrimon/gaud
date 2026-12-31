use crate::components::{Facts, Hero, Icon, Sides};
use crate::feed::{EntityFeed, KillEntity};
use crate::layout::Document;
use crate::prelude::*;
use shared::App;
pub use shared::routes::faction::*;

pub fn show(cx: &App, found: &Faction) -> impl Renderable {
    let activity = &found.activity;
    let id = found.id;
    maud! {
        Document cx=cx page_title=(&found.name) full_width=false {
            // Faction logos are served from the corporation image route.
            Hero picture=(Some(Icon::corporation(id)))
                kind="faction"
                id=id
                name=(&found.name)
                stats=(&activity.stats)
                sides=(Sides::Both) {
                Facts {}
            }
            EntityFeed entity=(KillEntity::Faction)
                id=id
                show=(activity.show)
                feed=(&activity.feed)
                around=(&activity.around);
        }
    }
}
