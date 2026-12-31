use crate::components::{self, Icon, Sides};
use crate::feed::KillEntity;
use crate::fmt::Date;
use crate::{feed, layout};
use maud::{Html, html};
use shared::App;
pub use shared::routes::character::*;

pub fn show(app: &App, found: &Character) -> Html {
    let activity = &found.activity;

    layout::document(
        app,
        &found.name,
        false,
        html! {
            (hero(found))
            (feed::render(KillEntity::Character, found.id, activity.show, &activity.feed, &activity.around))
        },
    )
}

fn hero(character: &Character) -> Html {
    let id = character.id;
    let corporation = &character.corporation;
    let about = html! {
        @if character.deleted {
            div class="flex" { (components::gone_tag("deleted")) }
        }
        (components::logo_link(
            Icon::corporation(corporation.id),
            format_args!("/corporation/{}", corporation.id),
            &corporation.name,
        ))
        @if let Some(alliance_id) = character.alliance_id {
            // The alliance may not have been fetched yet.
            (components::logo_link(
                Icon::alliance(alliance_id),
                format_args!("/alliance/{alliance_id}"),
                &components::name_or_id(character.alliance_name.as_deref(), alliance_id),
            ))
        }
        (components::facts(html! {
            (components::fact("Security", html! {
                span class="font-mono" {
                    @match character.security_status {
                        Some(status) => (format_args!("{status:.2}")),
                        None => "Unknown",
                    }
                }
            }))
            (components::fact("Born", html! {
                span class="font-mono" { (Date(character.birthday)) }
            }))
        }))
    };

    components::hero(
        Some(Icon::character(id)),
        format_args!("character {id}"),
        &character.name,
        &character.activity.stats,
        Sides::Both,
        about,
    )
}

pub fn feed_only(found: &Character) -> Html {
    let activity = &found.activity;
    feed::entity_section(
        KillEntity::Character,
        found.id,
        activity.show,
        &activity.feed,
    )
}
