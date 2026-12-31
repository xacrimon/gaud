//! The handlers, in the module named after the first path segment of their route.

pub mod alliance;
pub mod character;
pub mod corporation;
pub mod errors;
pub mod faction;
pub mod group;
pub mod home;
pub mod kill;
pub mod region;
pub mod search;
pub mod ship;
pub mod system;
pub mod wabbit;

use crate::Page;
use crate::components::{EntityStats, Totals};
use crate::data::{Rng, Universe};
use crate::feed::loading::{FEED_LIMIT, Feed, Recent, Show};

/// What an entity page shows below its hero.
pub struct Activity {
    pub stats: EntityStats,
    pub show: Show,
    pub feed: Feed,
    pub around: Recent,
}

impl Activity {
    pub fn generate(
        universe: &Universe,
        rng: &mut Rng,
        page: u32,
        show: Show,
        sided: bool,
    ) -> Self {
        let mut totals = |scale: f64| Totals {
            ships_destroyed: (rng.unit() * 90_000.0 * scale) as u64,
            ships_lost: (rng.unit() * 40_000.0 * scale) as u64,
            isk_destroyed: rng.isk(13.0) * scale,
            isk_lost: rng.isk(12.5) * scale,
        };
        let stats = EntityStats {
            all_time: totals(1.0),
            days_90: totals(0.1),
            days_7: totals(0.01),
        };

        let losses = match show {
            _ if !sided => 0,
            Show::All => 35,
            Show::Kills => 0,
            Show::Losses => 100,
        };

        Activity {
            stats,
            show,
            feed: Feed::generate(universe, rng, page, FEED_LIMIT, losses),
            around: Recent::generate(universe, rng),
        }
    }
}

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    home::add(universe, pages);
    kill::add(universe, pages);
    character::add(universe, pages);
    corporation::add(universe, pages);
    alliance::add(universe, pages);
    faction::add(universe, pages);
    ship::add(universe, pages);
    group::add(universe, pages);
    system::add(universe, pages);
    region::add(universe, pages);
    search::add(universe, pages);
    errors::add(pages);
    wabbit::add(universe, pages);
}
