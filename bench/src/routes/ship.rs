//! The page of a type that can be the ship on a killmail.

use crate::components::{self, Icon, Sides};
use crate::feed::KillEntity;
use crate::{App, feed, layout};
use gaud::{Html, html, text};
pub use shared::routes::ship::*;

pub fn show<'a>(cx: &'a App, found: &'a Ship) -> Html<'a> {
    let activity = &found.activity;
    let id = found.id;
    html!(cx,
        @layout::document(&found.name, false) {
            @components::hero(
                Some(Icon::art(id, found.art)),
                text!((found.kind) " " (id)),
                &found.name,
                &activity.stats,
                Sides::Both,
            ) {
                @components::facts {
                    @if let Some(group) = &found.group {
                        @components::fact("Group") {
                            @components::entity_link(text!("/group/" (group.id)), &group.name)
                        }
                    }
                }
            }
            @feed::render(KillEntity::Ship, id, activity.show, &activity.feed, &activity.around)
        }
    )
}
