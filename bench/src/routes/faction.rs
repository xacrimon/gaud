use crate::components::{self, Icon, Sides};
use crate::feed::KillEntity;
use crate::{App, feed, layout};
use gaud::{Html, html, text};
pub use shared::routes::faction::*;

pub fn show<'a>(cx: &'a App, found: &'a Faction) -> Html<'a> {
    let activity = &found.activity;
    let id = found.id;

    html!(cx,
        @layout::document(&found.name, false) {
            // Faction logos are served from the corporation image route.
            @components::hero(
                Some(Icon::corporation(id)),
                text!("faction " (id)),
                &found.name,
                &activity.stats,
                Sides::Both,
            ) {
                @components::facts {}
            }
            @feed::render(KillEntity::Faction, id, activity.show, &activity.feed, &activity.around)
        }
    )
}
