use crate::data::{Named, Rng, Universe};
use crate::feed::Show;
use crate::routes::Activity;
use crate::{Page, View, Who};

pub struct Region {
    pub region: Named,
    pub systems: usize,
    pub activity: Activity,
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
        View::Region,
    ));
}
