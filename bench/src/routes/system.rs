use crate::components::{self, Sides};
use crate::feed::{KillEntity, Show};
use crate::{App, feed, layout};
use gaud::{Html, html, text};
pub use shared::routes::system::*;

pub fn show<'a>(cx: &'a App, found: &'a System) -> Html<'a> {
    let (system, activity) = (&found.system, &found.activity);
    let id = system.id;
    html!(cx,
        @layout::document(&system.name, false) {
            @components::hero(None, text!("system " (id)), &system.name, &activity.stats, Sides::KillsOnly) {
                @components::facts {
                    @if let Some(status) = system.security {
                        @components::fact("Security") { @components::security(status) }
                    }
                    @if let Some(region) = &system.region {
                        @components::fact("Region") {
                            @components::entity_link(text!("/region/" (region.id)), &region.name)
                        }
                    }
                }
            }
            @feed::render(KillEntity::System, id, Show::All, &activity.feed, &activity.around)
        }
    )
}
