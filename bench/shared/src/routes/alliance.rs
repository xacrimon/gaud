use crate::data::{Rng, Universe};
use crate::feed::Show;
use crate::routes::Activity;
use crate::{Page, View, Who};

pub struct Alliance {
    pub id: u64,
    pub name: String,
    pub ticker: String,
    pub date_founded: i64,
    pub closed: bool,
    pub executor_corporation_id: Option<u64>,
    pub executor_name: Option<String>,
    pub activity: Activity,
}

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let rng = &mut Rng::new(40);
    let alliance = &universe.alliances[9];
    let executor = universe.corporation(rng);
    let found = Alliance {
        id: alliance.id,
        name: alliance.name.clone(),
        ticker: "U&A".to_owned(),
        date_founded: 1_301_000_000,
        closed: false,
        executor_corporation_id: Some(executor.named.id),
        executor_name: Some(executor.named.name.clone()),
        activity: Activity::generate(universe, rng, 1, Show::All, true),
    };
    pages.push(Page::new(
        "alliance",
        "/alliance/{id}",
        Who::Anonymous,
        found,
        View::Alliance,
    ));
}
