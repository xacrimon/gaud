use crate::components;
use crate::data::{Named, Rng, Universe};
use crate::feed::loading::{KillEntity, Show};
use crate::routes::Activity;
use crate::{App, Page, Who, feed, layout};
use gaud::{Html, html};

pub struct Region {
    region: Named,
    systems: usize,
    activity: Activity,
}

fn show<'a>(cx: &'a App, found: &'a Region) -> Html<'a> {
    let (region, activity) = (&found.region, &found.activity);
    let id = region.id;
    let facts = html!(cx,
        @components::fact("Systems") { span class="font-mono" { (found.systems) } }
    );

    html!(cx,
        @layout::document(&region.name, false) {
            @components::hero(None, &format!("region {id}"), &region.name, None, Some(facts.by_ref())) {
                @components::entity_stats(&activity.stats, false)
            }
            @feed::render(KillEntity::Region, id, Show::All, &activity.feed, &activity.around)
        }
    )
}

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let rng = &mut Rng::new(90);
    let found = Region {
        region: universe.systems[3].region.clone().unwrap(),
        systems: 94,
        activity: Activity::generate(universe, rng, 3, Show::All, false),
    };
    pages.push(Page::new(
        "region_page_3",
        "/region/{id}/page/{page}",
        Who::Anonymous,
        found,
        show,
    ));
}
