use crate::components::{EntityLink, Fact, Facts, Hero, Security, Sides};
use crate::feed::{EntityFeed, KillEntity, Show};
use crate::layout::Document;
use crate::prelude::*;
use shared::App;
pub use shared::routes::system::*;

pub fn show(cx: &App, found: &System) -> impl Renderable {
    let (system, activity) = (&found.system, &found.activity);
    let id = system.id;
    maud! {
        Document cx=cx page_title=(&system.name) full_width=false {
            Hero picture=(None)
                kind="system"
                id=id
                name=(&system.name)
                stats=(&activity.stats)
                sides=(Sides::KillsOnly) {
                Facts {
                    @if let Some(status) = system.security {
                        Fact label="Security" { Security status=status; }
                    }
                    @if let Some(region) = &system.region {
                        Fact label="Region" {
                            EntityLink href=(attribute! { "/region/" (region.id) }) { (region.name) }
                        }
                    }
                }
            }
            EntityFeed entity=(KillEntity::System)
                id=id
                show=(Show::All)
                feed=(&activity.feed)
                around=(&activity.around);
        }
    }
}
