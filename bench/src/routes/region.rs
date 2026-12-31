use crate::components::{self, Sides};
use crate::feed::{KillEntity, Show};
use crate::{App, feed, layout};
use gaud::{Html, html, text};
pub use shared::routes::region::*;

pub fn show<'a>(cx: &'a App, found: &'a Region) -> Html<'a> {
    let (region, activity) = (&found.region, &found.activity);
    let id = region.id;
    html!(cx,
        @layout::document(&region.name, false) {
            @components::hero(None, text!("region " (id)), &region.name, &activity.stats, Sides::KillsOnly) {
                @components::facts {
                    @components::fact("Systems") { span class="font-mono" { (found.systems) } }
                }
            }
            @feed::render(KillEntity::Region, id, Show::All, &activity.feed, &activity.around)
        }
    )
}
