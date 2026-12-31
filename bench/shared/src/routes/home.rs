use crate::data::{Rng, Universe};
use crate::feed::{FEED_LIMIT, Feed, Recent};
use crate::{Page, View, Who};

pub struct Home {
    pub feed: Feed,
    pub around: Recent,
}

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let rng = &mut Rng::new(10);
    let mut home = |page| Home {
        feed: Feed::generate(universe, rng, page, FEED_LIMIT, 0),
        around: Recent::generate(universe, rng),
    };

    pages.push(Page::new("home", "/", Who::Anonymous, home(1), View::Home));
    pages.push(Page::new(
        "home_page_7",
        "/page/{page}",
        Who::Pilot,
        home(7),
        View::Home,
    ));
    pages.push(Page::new(
        "home_feed_part",
        "/_/home/feed",
        Who::Anonymous,
        home(2),
        View::HomeFeed,
    ));
    pages.push(Page::new(
        "killmail_posted",
        "POST /killmail",
        Who::Anonymous,
        131_402_117,
        View::KillmailPosted,
    ));
}
