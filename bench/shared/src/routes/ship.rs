use crate::components::TypeArt;
use crate::data::{Named, Rng, Universe};
use crate::feed::Show;
use crate::routes::Activity;
use crate::{Page, View, Who};

pub struct Ship {
    pub id: u64,
    pub name: String,
    /// What the type is, such as a ship or a structure.
    pub kind: &'static str,
    pub art: TypeArt,
    /// A group that is newer than the static data has no name or page.
    pub group: Option<Named>,
    pub activity: Activity,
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
        View::Ship,
    ));
}
