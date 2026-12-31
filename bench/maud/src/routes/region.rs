use crate::components::{self, Sides};
use crate::feed::{KillEntity, Show};
use crate::{feed, layout};
use maud::{Html, html};
use shared::App;
pub use shared::routes::region::*;

pub fn show(app: &App, found: &Region) -> Html {
    let (region, activity) = (&found.region, &found.activity);
    let id = region.id;
    let systems = html! {
        span class="font-mono" { (found.systems) }
    };

    layout::document(
        app,
        &region.name,
        false,
        html! {
            (components::hero(
                None,
                format_args!("region {id}"),
                &region.name,
                &activity.stats,
                Sides::KillsOnly,
                components::facts(components::fact("Systems", systems)),
            ))
            (feed::render(KillEntity::Region, id, Show::All, &activity.feed, &activity.around))
        },
    )
}
