use crate::components::{self, Sides};
use crate::feed::KillEntity;
use crate::{feed, layout};
use maud::{Html, html};
use shared::App;
pub use shared::routes::group::*;

pub fn show(app: &App, found: &Group) -> Html {
    let activity = &found.activity;
    let id = found.id;
    let types = html! {
        span class="font-mono" { (found.types) }
    };

    layout::document(
        app,
        &found.name,
        false,
        html! {
            (components::hero(
                None,
                format_args!("group {id}"),
                &found.name,
                &activity.stats,
                Sides::Both,
                components::facts(components::fact("Types", types)),
            ))
            (feed::render(KillEntity::Group, id, activity.show, &activity.feed, &activity.around))
        },
    )
}
