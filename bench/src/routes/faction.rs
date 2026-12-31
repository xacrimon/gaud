use crate::components::{self, Icon, Sides};
use crate::data::{Rng, Universe};
use crate::feed::loading::{KillEntity, Show};
use crate::routes::Activity;
use crate::{App, Page, Who, feed, layout};
use gaud::{Html, html, text};

pub struct Faction {
    id: u64,
    name: String,
    activity: Activity,
}

fn show<'a>(cx: &'a App, found: &'a Faction) -> Html<'a> {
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

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let rng = &mut Rng::new(50);
    let faction = &universe.factions[2];
    let found = Faction {
        id: faction.id,
        name: faction.name.clone(),
        activity: Activity::generate(universe, rng, 1, Show::All, true),
    };
    pages.push(Page::new(
        "faction",
        "/faction/{id}",
        Who::Anonymous,
        found,
        show,
    ));
}
