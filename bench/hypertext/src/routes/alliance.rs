use crate::components::{EntityLink, Fact, Facts, GoneTag, Hero, Icon, Sides};
use crate::feed::{EntityFeed, KillEntity};
use crate::fmt;
use crate::layout::Document;
use crate::prelude::*;
use shared::App;
pub use shared::routes::alliance::*;

pub fn show(cx: &App, found: &Alliance) -> impl Renderable {
    let activity = &found.activity;
    let id = found.id;
    maud! {
        Document cx=cx page_title=(&found.name) full_width=false {
            Hero picture=(Some(Icon::alliance(id)))
                kind="alliance"
                id=id
                name=(&found.name)
                stats=(&activity.stats)
                sides=(Sides::Both) {
                div class="flex items-center gap-2" {
                    span class="font-mono text-ink-muted" { "[" (found.ticker) "]" }
                    @if found.closed { GoneTag how="closed"; }
                }
                Facts {
                    Fact label="Founded" { (fmt::date(found.date_founded)) }
                    @if let Some(executor_id) = found.executor_corporation_id {
                        Fact label="Executor corporation" {
                            EntityLink href=(attribute! { "/corporation/" (executor_id) }) {
                                @match &found.executor_name {
                                    Some(name) => (name),
                                    None => { "#" (executor_id) }
                                }
                            }
                        }
                    }
                }
            }
            EntityFeed entity=(KillEntity::Alliance)
                id=id
                show=(activity.show)
                feed=(&activity.feed)
                around=(&activity.around);
        }
    }
}
