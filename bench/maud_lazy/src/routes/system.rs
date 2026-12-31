use crate::components::{self, Sides};
use crate::feed::{KillEntity, Show};
use crate::{feed, layout};
use maud::{ToHtml, html_lazy};
use shared::App;
pub use shared::routes::system::*;

pub fn show(app: &App, found: &System) -> impl ToHtml {
    let (system, activity) = (&found.system, &found.activity);
    let id = system.id;
    let facts = components::facts(html_lazy! {
        @if let Some(status) = system.security {
            (components::fact("Security", components::security(status)))
        }
        @if let Some(region) = &system.region {
            (components::fact("Region", components::entity_link(
                format_args!("/region/{}", region.id),
                &region.name,
            )))
        }
    });

    layout::document(
        app,
        &system.name,
        false,
        html_lazy! {
            (components::hero(
                None,
                format_args!("system {id}"),
                &system.name,
                &activity.stats,
                Sides::KillsOnly,
                &facts,
            ))
            (feed::render(KillEntity::System, id, Show::All, &activity.feed, &activity.around))
        },
    )
}
