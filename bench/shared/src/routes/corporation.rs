use crate::data::{Rng, Universe};
use crate::feed::Show;
use crate::routes::Activity;
use crate::{Page, View, Who};

pub struct Corporation {
    pub id: u64,
    pub name: String,
    pub ticker: String,
    pub member_count: u64,
    pub closed: bool,
    pub date_founded: Option<i64>,
    pub alliance_id: Option<u64>,
    pub alliance_name: Option<String>,
    pub activity: Activity,
}

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let rng = &mut Rng::new(30);
    let mut corporation = |at: usize, show| {
        let corporation = &universe.corporations[at];
        let alliance = universe.alliance_of(corporation);
        Corporation {
            id: corporation.named.id,
            name: corporation.named.name.clone(),
            ticker: corporation.ticker.clone(),
            member_count: rng.range(1, 4000),
            closed: at.is_multiple_of(3),
            date_founded: (!at.is_multiple_of(4))
                .then(|| 1_150_000_000 + rng.range(0, 500_000_000) as i64),
            alliance_id: alliance.as_ref().map(|alliance| alliance.id),
            alliance_name: alliance.map(|alliance| alliance.name),
            activity: Activity::generate(universe, rng, 1, show, true),
        }
    };

    let route = "/corporation/{id}";
    pages.push(Page::new(
        "corporation",
        route,
        Who::Anonymous,
        corporation(17, Show::All),
        View::Corporation,
    ));
    pages.push(Page::new(
        "corporation_kills",
        "/corporation/{id}?show=kills",
        Who::Pilot,
        corporation(18, Show::Kills),
        View::Corporation,
    ));
}
