use crate::components::{self, Icon, Sides};
use crate::feed::KillEntity;
use crate::fmt::Date;
use crate::{feed, layout};
use maud::{ToHtml, html_lazy};
use shared::App;
pub use shared::routes::alliance::*;

pub fn show(app: &App, found: &Alliance) -> impl ToHtml {
    let activity = &found.activity;
    let id = found.id;
    let about = html_lazy! {
        div class="flex items-center gap-2" {
            span class="font-mono text-ink-muted" { "[" (found.ticker) "]" }
            @if found.closed { (components::gone_tag("closed")) }
        }
        (components::facts(html_lazy! {
            (components::fact("Founded", Date(found.date_founded)))
            @if let Some(executor_id) = found.executor_corporation_id {
                (components::fact("Executor corporation", components::entity_link(
                    format_args!("/corporation/{executor_id}"),
                    components::name_or_id(found.executor_name.as_deref(), executor_id),
                )))
            }
        }))
    };

    layout::document(
        app,
        &found.name,
        false,
        html_lazy! {
            (components::hero(
                Some(Icon::alliance(id)),
                format_args!("alliance {id}"),
                &found.name,
                &activity.stats,
                Sides::Both,
                &about,
            ))
            (feed::render(KillEntity::Alliance, id, activity.show, &activity.feed, &activity.around))
        },
    )
}
