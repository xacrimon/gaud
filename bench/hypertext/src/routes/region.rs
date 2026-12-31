use crate::components::{Fact, Facts, Hero, Sides};
use crate::feed::{EntityFeed, KillEntity, Show};
use crate::layout::Document;
use crate::prelude::*;
use shared::App;
pub use shared::routes::region::*;

pub fn show(cx: &App, found: &Region) -> impl Renderable {
    let (region, activity) = (&found.region, &found.activity);
    let id = region.id;
    maud! {
        Document cx=cx page_title=(&region.name) full_width=false {
            Hero picture=(None)
                kind="region"
                id=id
                name=(&region.name)
                stats=(&activity.stats)
                sides=(Sides::KillsOnly) {
                Facts {
                    Fact label="Systems" { span class="font-mono" { (found.systems) } }
                }
            }
            EntityFeed entity=(KillEntity::Region)
                id=id
                show=(Show::All)
                feed=(&activity.feed)
                around=(&activity.around);
        }
    }
}
