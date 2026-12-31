use crate::components::{self, Sides};
use crate::feed::{KillEntity, Show};
use crate::{feed, layout};
use maud::{ToHtml, html_lazy};
use shared::App;
pub use shared::routes::region::*;

pub fn show(app: &App, found: &Region) -> impl ToHtml {
    let (region, activity) = (&found.region, &found.activity);
    let id = region.id;
    layout::document(
        app,
        &region.name,
        false,
        html_lazy! {
            (components::hero(
                None,
                format_args!("region {id}"),
                &region.name,
                &activity.stats,
                Sides::KillsOnly,
                components::facts(components::fact("Systems", html_lazy! {
                    span class="font-mono" { (found.systems) }
                })),
            ))
            (feed::render(KillEntity::Region, id, Show::All, &activity.feed, &activity.around))
        },
    )
}
