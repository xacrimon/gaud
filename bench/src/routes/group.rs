use crate::components;
use crate::data::{Rng, Universe};
use crate::feed::loading::{KillEntity, Show};
use crate::routes::Activity;
use crate::{App, Page, Who, feed, layout};
use gaud::{Html, html};

pub struct Group {
    id: u64,
    name: String,
    types: usize,
    activity: Activity,
}

fn show<'a>(cx: &'a App, found: &'a Group) -> Html<'a> {
    let activity = &found.activity;
    let id = found.id;
    let facts = html!(cx,
        @components::fact("Types") { span class="font-mono" { (found.types) } }
    );

    html!(cx,
        @layout::document(&found.name, false) {
            @components::hero(None, &format!("group {id}"), &found.name, None, Some(facts.by_ref())) {
                @components::entity_stats(&activity.stats, true)
            }
            @feed::render(KillEntity::Group, id, activity.show, &activity.feed, &activity.around)
        }
    )
}

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let rng = &mut Rng::new(70);
    let group = &universe.ships[2].group;
    let found = Group {
        id: group.id,
        name: group.name.clone(),
        types: 37,
        activity: Activity::generate(universe, rng, 1, Show::Losses, true),
    };
    pages.push(Page::new(
        "group_losses",
        "/group/{id}?show=losses",
        Who::Anonymous,
        found,
        show,
    ));
}
