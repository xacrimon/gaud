use crate::components::{self, Icon, Sides};
use crate::feed::KillEntity;
use crate::{feed, layout};
use maud::{ToHtml, html_lazy};
use shared::App;
pub use shared::routes::faction::*;

pub fn show(app: &App, found: &Faction) -> impl ToHtml {
    let activity = &found.activity;
    let id = found.id;

    layout::document(
        app,
        &found.name,
        false,
        html_lazy! {
            // Faction logos are served from the corporation image route.
            (components::hero(
                Some(Icon::corporation(id)),
                format_args!("faction {id}"),
                &found.name,
                &activity.stats,
                Sides::Both,
                components::facts(""),
            ))
            (feed::render(KillEntity::Faction, id, activity.show, &activity.feed, &activity.around))
        },
    )
}
