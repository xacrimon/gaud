use super::addresses;
use super::frame::Frame;
use crate::data::{NOW, Rng, System, Universe};
use crate::{Page, View, Who};

/// The maximum number of previously watched systems to list.
pub const MOST_BEFORE: usize = 100;
pub const ID: &str = "wabbit-local";

/// A system where we currently know who is there.
pub struct Live {
    pub since: i64,
    pub count: u64,
}

/// A system that has some of our characters in it.
pub struct Followed {
    pub system: System,
    /// `None` if EVE doesn't list the pilots in this system.
    pub live: Option<Live>,
    /// The names of the characters.
    pub by: Vec<String>,
}

/// A character that can't see who is in its system.
pub struct Silent {
    pub name: String,
    /// The name of the system, if EVE has told us where the character is.
    pub system: Option<String>,
    pub why: String,
}

pub struct Local {
    pub frame: Frame,
    pub followed: Vec<Followed>,
    pub silent: Vec<Silent>,
    /// Previously watched systems and when that ended, newest first.
    pub before: Vec<(System, i64)>,
}

pub fn generate(
    universe: &Universe,
    rng: &mut Rng,
    followed: usize,
    silent: usize,
    before: usize,
) -> Local {
    let name = |rng: &mut Rng| {
        universe.pilots[rng.index(universe.pilots.len())]
            .character
            .name
            .clone()
    };

    let mut followed: Vec<Followed> = (0..followed)
        .map(|_| Followed {
            system: universe.system(rng),
            live: (!rng.chance(15)).then(|| Live {
                since: NOW - rng.range(60, 3 * 86_400) as i64,
                count: (rng.unit() * rng.unit() * 900.0) as u64,
            }),
            by: (0..rng.range(1, 4)).map(|_| name(rng)).collect(),
        })
        .collect();
    followed.sort_by(|a, b| a.system.name.cmp(&b.system.name));

    let silent = (0..silent)
        .map(|_| Silent {
            name: name(rng),
            system: (!rng.chance(30)).then(|| universe.system(rng).name),
            why: match rng.chance(50) {
                true => "waiting for EVE".to_owned(),
                false => "the local chat window is closed".to_owned(),
            },
        })
        .collect();

    let mut at = NOW;
    let before = (0..before.min(MOST_BEFORE))
        .map(|_| {
            at -= rng.range(300, 3 * 86_400) as i64;
            (universe.system(rng), at)
        })
        .collect();

    Local {
        frame: Frame::new("Local", addresses::LOCAL),
        followed,
        silent,
        before,
    }
}

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let rng = &mut Rng::new(320);

    pages.push(Page::new(
        "wabbit_local",
        "/wabbit/local",
        Who::User,
        generate(universe, rng, 8, 3, 70),
        View::Locals,
    ));
    pages.push(Page::new(
        "wabbit_local_empty",
        "/wabbit/local",
        Who::User,
        generate(universe, rng, 0, 0, 0),
        View::Locals,
    ));
    pages.push(Page::new(
        "wabbit_local_live",
        "/_/wabbit/local/live",
        Who::User,
        generate(universe, rng, 5, 1, 100),
        View::LocalsLive,
    ));
}
