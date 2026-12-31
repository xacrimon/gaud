use crate::components::{self, Icon, Sides};
use crate::feed::KillEntity;
use crate::fmt::Date;
use crate::{feed, layout};
use maud::{Html, html};
use shared::App;
pub use shared::routes::corporation::*;

pub fn show(app: &App, found: &Corporation) -> Html {
    let activity = &found.activity;
    let id = found.id;
    let about = html! {
        div class="flex items-center gap-2" {
            span class="font-mono text-ink-muted" { "[" (found.ticker) "]" }
            @if found.closed { (components::gone_tag("closed")) }
        }
        (components::facts(html! {
            (components::fact("Members", found.member_count))
            @if let Some(founded) = found.date_founded {
                (components::fact("Founded", Date(founded)))
            }
            @if let Some(alliance_id) = found.alliance_id {
                (components::fact("Alliance", components::entity_link(
                    format_args!("/alliance/{alliance_id}"),
                    &components::name_or_id(found.alliance_name.as_deref(), alliance_id),
                )))
            }
        }))
    };

    layout::document(
        app,
        &found.name,
        false,
        html! {
            (components::hero(
                Some(Icon::corporation(id)),
                format_args!("corporation {id}"),
                &found.name,
                &activity.stats,
                Sides::Both,
                about,
            ))
            (feed::render(KillEntity::Corporation, id, activity.show, &activity.feed, &activity.around))
        },
    )
}
