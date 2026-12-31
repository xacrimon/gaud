//! The page of a type that can be the ship on a killmail.

use crate::components::{self, Icon, TypeArt, Sides};
use crate::data::{Named, Rng, Universe};
use crate::feed::loading::{KillEntity, Show};
use crate::routes::Activity;
use crate::{App, Page, Who, feed, layout};
use gaud::{Html, html, text};

pub struct Ship {
    id: u64,
    name: String,
    /// What the type is, such as a ship or a structure.
    kind: &'static str,
    art: TypeArt,
    /// A group that is newer than the static data has no name or page.
    group: Option<Named>,
    activity: Activity,
}

fn show<'a>(cx: &'a App, found: &'a Ship) -> Html<'a> {
    let activity = &found.activity;
    let id = found.id;
    html!(cx,
        @layout::document(&found.name, false) {
            @components::hero(
                Some(Icon::art(id, found.art)),
                text!((found.kind) " " (id)),
                &found.name,
                &activity.stats,
                Sides::Both,
            ) {
                @components::facts {
                    @if let Some(group) = &found.group {
                        @components::fact("Group") {
                            @components::entity_link(text!("/group/" (group.id)), &group.name)
                        }
                    }
                }
            }
            @feed::render(KillEntity::Ship, id, activity.show, &activity.feed, &activity.around)
        }
    )
}

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let rng = &mut Rng::new(60);
    let ship = &universe.ships[5];
    let found = Ship {
        id: ship.named.id,
        name: ship.named.name.clone(),
        kind: "ship",
        art: TypeArt::Render,
        group: Some(ship.group.clone()),
        activity: Activity::generate(universe, rng, 2, Show::All, true),
    };
    pages.push(Page::new(
        "ship_page_2",
        "/ship/{id}/page/{page}",
        Who::Anonymous,
        found,
        show,
    ));
}
