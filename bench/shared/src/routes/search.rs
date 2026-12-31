use crate::data::{Rng, Universe};
use crate::{Page, View, Who};

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Killmail,
    Character,
    Corporation,
    Alliance,
    Faction,
    Ship,
    Group,
    System,
    Region,
}

impl Kind {
    pub fn text(self) -> &'static str {
        match self {
            Kind::Killmail => "killmail",
            Kind::Character => "character",
            Kind::Corporation => "corporation",
            Kind::Alliance => "alliance",
            Kind::Faction => "faction",
            Kind::Ship => "ship",
            Kind::Group => "group",
            Kind::System => "system",
            Kind::Region => "region",
        }
    }

    /// Returns the first path segment of the page for a result.
    pub fn path(self) -> &'static str {
        match self {
            Kind::Killmail => "kill",
            kind => kind.text(),
        }
    }
}

pub struct Item {
    pub id: u64,
    pub kind: Kind,
    pub name: String,
    /// Set for an alliance or corporation that no longer exists.
    pub closed: bool,
}

pub struct Search {
    pub query: String,
    pub items: Vec<Item>,
}

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let rng = &mut Rng::new(100);
    let mut items = vec![
        Item {
            id: universe.ships[7].named.id,
            kind: Kind::Ship,
            name: universe.ships[7].named.name.clone(),
            closed: false,
        },
        Item {
            id: universe.systems[40].id,
            kind: Kind::System,
            name: universe.systems[40].name.clone(),
            closed: false,
        },
        Item {
            id: universe.ships[7].group.id,
            kind: Kind::Group,
            name: universe.ships[7].group.name.clone(),
            closed: false,
        },
    ];
    for at in 0..4 {
        let pilot = universe.pilot(rng);
        items.push(Item {
            id: pilot.character.id,
            kind: Kind::Character,
            name: pilot.character.name.clone(),
            closed: at == 3,
        });
    }
    for at in 0..2 {
        let corporation = universe.corporation(rng);
        items.push(Item {
            id: corporation.named.id,
            kind: Kind::Corporation,
            name: corporation.named.name.clone(),
            closed: at == 1,
        });
    }
    items.push(Item {
        id: universe.alliances[4].id,
        kind: Kind::Alliance,
        name: universe.alliances[4].name.clone(),
        closed: false,
    });

    let found = Search {
        query: "ha".to_owned(),
        items,
    };
    let nothing = Search {
        query: "zzyzx".to_owned(),
        items: Vec::new(),
    };
    let route = "/_/search/results";
    pages.push(Page::new(
        "search_results",
        route,
        Who::Anonymous,
        found,
        View::Search,
    ));
    pages.push(Page::new(
        "search_without_matches",
        route,
        Who::Anonymous,
        nothing,
        View::Search,
    ));
}
