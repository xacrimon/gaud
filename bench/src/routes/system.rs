use crate::components::{self, Sides};
use crate::data::{Rng, Universe};
use crate::feed::loading::{KillEntity, Show};
use crate::routes::Activity;
use crate::{App, Page, Who, data, feed, layout};
use gaud::{Html, html, text};

pub struct System {
    system: data::System,
    activity: Activity,
}

fn show<'a>(cx: &'a App, found: &'a System) -> Html<'a> {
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

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let rng = &mut Rng::new(80);
    let found = System {
        system: universe.systems[12].clone(),
        activity: Activity::generate(universe, rng, 1, Show::All, false),
    };
    pages.push(Page::new("system", "/system/{id}", Who::Pilot, found, show));
}
