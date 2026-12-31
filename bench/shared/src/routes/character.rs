use crate::data::{Named, Rng, Universe};
use crate::feed::{Feed, Show};
use crate::routes::Activity;
use crate::{Page, View, Who};

pub struct Character {
    pub id: u64,
    pub name: String,
    pub security_status: Option<f64>,
    pub birthday: i64,
    pub corporation: Named,
    pub alliance_id: Option<u64>,
    /// `None` if the alliance hasn't been fetched yet.
    pub alliance_name: Option<String>,
    pub deleted: bool,
    pub activity: Activity,
}

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let rng = &mut Rng::new(20);
    let mut character = |at: usize, page, show| {
        let pilot = &universe.pilots[at];
        let corporation = &universe.corporations[pilot.corporation];
        let alliance = universe.alliance_of(corporation);
        Character {
            id: pilot.character.id,
            name: pilot.character.name.clone(),
            security_status: (!at.is_multiple_of(5)).then(|| rng.unit() * 15.0 - 10.0),
            birthday: 1_100_000_000 + rng.range(0, 600_000_000) as i64,
            corporation: corporation.named.clone(),
            alliance_id: alliance.as_ref().map(|alliance| alliance.id),
            alliance_name: alliance
                .filter(|_| !at.is_multiple_of(4))
                .map(|alliance| alliance.name),
            deleted: at.is_multiple_of(7),
            activity: Activity::generate(universe, rng, page, show, true),
        }
    };

    let route = "/character/{id}";
    pages.push(Page::new(
        "character",
        route,
        Who::Anonymous,
        character(3, 1, Show::All),
        View::Character,
    ));
    pages.push(Page::new(
        "character_losses_page_4",
        "/character/{id}/page/{page}?show=losses",
        Who::Pilot,
        character(14, 4, Show::Losses),
        View::Character,
    ));
    let mut quiet = character(35, 1, Show::Kills);
    quiet.activity.feed = Feed {
        entries: Vec::new(),
        page: 1,
        more: false,
    };
    quiet.activity.around.top_kills.clear();
    quiet.activity.around.lists.alliances.clear();
    quiet.activity.around.lists.systems.clear();
    quiet.activity.around.hours = [0; 24];
    pages.push(Page::new(
        "character_without_kills",
        route,
        Who::Pilot,
        quiet,
        View::Character,
    ));
    pages.push(Page::new(
        "character_feed_part",
        "/_/character/{id}/feed",
        Who::Anonymous,
        character(8, 2, Show::All),
        View::CharacterFeed,
    ));
}
