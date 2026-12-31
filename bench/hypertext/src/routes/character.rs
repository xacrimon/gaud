use crate::components::{Fact, Facts, GoneTag, Hero, Icon, LogoLink, Sides};
use crate::feed::{EntityFeed, EntitySection, KillEntity};
use crate::fmt::{self, Fixed};
use crate::layout::Document;
use crate::prelude::*;
use shared::App;
pub use shared::routes::character::*;

pub fn show(cx: &App, found: &Character) -> impl Renderable {
    let activity = &found.activity;
    maud! {
        Document cx=cx page_title=(&found.name) full_width=false {
            CharacterHero character=found;
            EntityFeed entity=(KillEntity::Character)
                id=(found.id)
                show=(activity.show)
                feed=(&activity.feed)
                around=(&activity.around);
        }
    }
}

#[component]
fn character_hero<'a>(character: &'a Character) -> impl Renderable {
    let id = character.id;
    let corporation = &character.corporation;
    maud! {
        Hero picture=(Some(Icon::character(id)))
            kind="character"
            id=id
            name=(&character.name)
            stats=(&character.activity.stats)
            sides=(Sides::Both) {
            @if character.deleted {
                div class="flex" { GoneTag how="deleted"; }
            }
            LogoLink logo=(Icon::corporation(corporation.id))
                href=(attribute! { "/corporation/" (corporation.id) }) { (corporation.name) }
            @if let Some(alliance_id) = character.alliance_id {
                LogoLink logo=(Icon::alliance(alliance_id))
                    href=(attribute! { "/alliance/" (alliance_id) }) {
                    // The alliance may not have been fetched yet.
                    @match &character.alliance_name {
                        Some(name) => (name),
                        None => { "#" (alliance_id) }
                    }
                }
            }
            Facts {
                Fact label="Security" {
                    span class="font-mono" {
                        @match character.security_status {
                            Some(status) => (Fixed(status, 2)),
                            None => "Unknown",
                        }
                    }
                }
                Fact label="Born" { span class="font-mono" { (fmt::date(character.birthday)) } }
            }
        }
    }
}

pub fn feed_only(found: &Character) -> impl Renderable {
    let activity = &found.activity;
    maud! {
        EntitySection entity=(KillEntity::Character)
            id=(found.id)
            show=(activity.show)
            feed=(&activity.feed);
    }
}
