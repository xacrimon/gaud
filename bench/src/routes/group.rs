use crate::components::{self, Sides};
use crate::feed::KillEntity;
use crate::{App, feed, layout};
use gaud::{Html, html, text};
pub use shared::routes::group::*;

pub fn show<'a>(cx: &'a App, found: &'a Group) -> Html<'a> {
    let activity = &found.activity;
    let id = found.id;
    html!(cx,
        @layout::document(&found.name, false) {
            @components::hero(None, text!("group " (id)), &found.name, &activity.stats, Sides::Both) {
                @components::facts {
                    @components::fact("Types") { span class="font-mono" { (found.types) } }
                }
            }
            @feed::render(KillEntity::Group, id, activity.show, &activity.feed, &activity.around)
        }
    )
}
