use crate::components::{self, Icon, Sides};
use crate::feed::KillEntity;
use crate::fmt::Date;
use crate::{feed, layout};
use maud::{ToHtml, html_lazy};
use shared::App;
pub use shared::routes::character::*;

pub fn show(app: &App, found: &Character) -> impl ToHtml {
    let activity = &found.activity;

    layout::document(
        app,
        &found.name,
        false,
        html_lazy! {
            (hero(found))
            (feed::render(KillEntity::Character, found.id, activity.show, &activity.feed, &activity.around))
        },
    )
}

fn hero(character: &Character) -> impl ToHtml {
    let id = character.id;
    html_lazy! {
        (components::hero(
            Some(Icon::character(id)),
            format_args!("character {id}"),
            &character.name,
            &character.activity.stats,
            Sides::Both,
            about(character),
        ))
    }
}

fn about(character: &Character) -> impl ToHtml {
    let corporation = &character.corporation;
    html_lazy! {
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
                components::name_or_id(character.alliance_name.as_deref(), alliance_id),
            ))
        }
        (components::facts(html_lazy! {
            (components::fact("Security", html_lazy! {
                span class="font-mono" {
                    @match character.security_status {
                        Some(status) => (format_args!("{status:.2}")),
                        None => "Unknown",
                    }
                }
            }))
            (components::fact("Born", html_lazy! {
                span class="font-mono" { (Date(character.birthday)) }
            }))
        }))
    }
}

pub fn feed_only(found: &Character) -> impl ToHtml {
    let activity = &found.activity;
    feed::entity_section(
        KillEntity::Character,
        found.id,
        activity.show,
        &activity.feed,
    )
}
