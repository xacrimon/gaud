use crate::components::{self, Icon, Sides};
use crate::feed::KillEntity;
use crate::{App, feed, fmt, layout};
use gaud::{Fixed, Html, component, html, text};
pub use shared::routes::character::*;

pub fn show<'a>(cx: &'a App, found: &'a Character) -> Html<'a> {
    let activity = &found.activity;

    html!(cx,
        @layout::document(&found.name, false) {
            @hero(found)
            @feed::render(KillEntity::Character, found.id, activity.show, &activity.feed, &activity.around)
        }
    )
}

#[component]
fn hero(cx: &App, character: &Character) -> Html {
    let id = character.id;
    html!(cx,
        @components::hero(
            Some(Icon::character(id)),
            text!("character " (id)),
            &character.name,
            &character.activity.stats,
            Sides::Both,
        ) {
            @if character.deleted {
                div class="flex" { @components::gone_tag("deleted") }
            }
            @components::logo_link(
                Icon::corporation(character.corporation.id),
                text!("/corporation/" (character.corporation.id)),
                &character.corporation.name,
            )
            @if let Some(alliance_id) = character.alliance_id {
                @components::logo_link(
                    Icon::alliance(alliance_id),
                    text!("/alliance/" (alliance_id)),
                    // The alliance may not have been fetched yet.
                    text!(
                        @match &character.alliance_name {
                            Some(name) => (name),
                            None => { "#" (alliance_id) }
                        }
                    ),
                )
            }
            @components::facts {
                @components::fact("Security") {
                    span class="font-mono" {
                        @match character.security_status {
                            Some(status) => (Fixed(status, 2)),
                            None => "Unknown",
                        }
                    }
                }
                @components::fact("Born") { span class="font-mono" { (fmt::date(character.birthday)) } }
            }
        }
    )
}

pub fn feed_only<'a>(cx: &'a App, found: &'a Character) -> Html<'a> {
    let activity = &found.activity;
    html!(cx, @feed::entity_section(KillEntity::Character, found.id, activity.show, &activity.feed))
}
