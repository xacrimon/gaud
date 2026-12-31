use crate::data::{Rng, Universe};
use crate::feed::Show;
use crate::routes::Activity;
use crate::{Page, View, Who};

pub struct Faction {
    pub id: u64,
    pub name: String,
    pub activity: Activity,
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
        View::Faction,
    ));
}
