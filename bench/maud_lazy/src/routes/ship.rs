//! The page of a type that can be the ship on a killmail.

use crate::components::{self, Icon, Sides};
use crate::feed::KillEntity;
use crate::{feed, layout};
use maud::{ToHtml, html_lazy};
use shared::App;
pub use shared::routes::ship::*;

pub fn show(app: &App, found: &Ship) -> impl ToHtml {
    let activity = &found.activity;
    let id = found.id;
    let facts = components::facts(html_lazy! {
        @if let Some(group) = &found.group {
            (components::fact("Group", components::entity_link(
                format_args!("/group/{}", group.id),
                &group.name,
            )))
        }
    });

    layout::document(
        app,
        &found.name,
        false,
        html_lazy! {
            (components::hero(
                Some(Icon::art(id, found.art)),
                format_args!("{} {id}", found.kind),
                &found.name,
                &activity.stats,
                Sides::Both,
                &facts,
            ))
            (feed::render(KillEntity::Ship, id, activity.show, &activity.feed, &activity.around))
        },
    )
}
