use crate::data::{Rng, Universe};
use crate::feed::Show;
use crate::routes::Activity;
use crate::{Page, View, Who, data};

pub struct System {
    pub system: data::System,
    pub activity: Activity,
}

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let rng = &mut Rng::new(80);
    let found = System {
        system: universe.systems[12].clone(),
        activity: Activity::generate(universe, rng, 1, Show::All, false),
    };
    pages.push(Page::new(
        "system",
        "/system/{id}",
        Who::Pilot,
        found,
        View::System,
    ));
}
