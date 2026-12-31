use crate::data::{Rng, Universe};
use crate::feed::Show;
use crate::routes::Activity;
use crate::{Page, View, Who};

pub struct Group {
    pub id: u64,
    pub name: String,
    pub types: usize,
    pub activity: Activity,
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
        View::Group,
    ));
}
