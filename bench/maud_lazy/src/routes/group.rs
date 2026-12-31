use crate::components::{self, Sides};
use crate::feed::KillEntity;
use crate::{feed, layout};
use maud::{ToHtml, html_lazy};
use shared::App;
pub use shared::routes::group::*;

pub fn show(app: &App, found: &Group) -> impl ToHtml {
    let activity = &found.activity;
    let id = found.id;
    layout::document(
        app,
        &found.name,
        false,
        html_lazy! {
            (components::hero(
                None,
                format_args!("group {id}"),
                &found.name,
                &activity.stats,
                Sides::Both,
                components::facts(components::fact("Types", html_lazy! {
                    span class="font-mono" { (found.types) }
                })),
            ))
            (feed::render(KillEntity::Group, id, activity.show, &activity.feed, &activity.around))
        },
    )
}
