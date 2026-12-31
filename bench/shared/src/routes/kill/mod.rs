//! The page of a killmail.

pub mod eft;
pub mod fitting;
pub mod inventory;
pub mod shown;

use crate::data::{Rng, Universe};
use crate::{Page, View, Who};
use shown::{ATTACKERS_SHOWN, Killmail, Victim};

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let rng = &mut Rng::new(110);
    let route = "/kill/{id}";

    let killmail = Killmail::generate(universe, rng, Victim::Pilot, 37, ATTACKERS_SHOWN);
    pages.push(Page::new(
        "kill",
        route,
        Who::Anonymous,
        killmail,
        View::Kill,
    ));

    let killmail = Killmail::generate(universe, rng, Victim::Pilot, 240, 240);
    pages.push(Page::new(
        "kill_all_attackers",
        "/kill/{id}?attackers=all",
        Who::Pilot,
        killmail,
        View::Kill,
    ));

    let killmail = Killmail::generate(universe, rng, Victim::Structure, 6, ATTACKERS_SHOWN);
    pages.push(Page::new(
        "kill_structure",
        route,
        Who::Anonymous,
        killmail,
        View::Kill,
    ));

    let killmail = Killmail::generate(universe, rng, Victim::Capsule, 1, ATTACKERS_SHOWN);
    pages.push(Page::new(
        "kill_capsule",
        route,
        Who::Anonymous,
        killmail,
        View::Kill,
    ));

    let mut killmail = Killmail::generate(universe, rng, Victim::Pilot, 100, 100);
    killmail.attackers.drain(..ATTACKERS_SHOWN);
    pages.push(Page::new(
        "kill_attackers_part",
        "/_/kill/{id}/attackers",
        Who::Anonymous,
        killmail,
        View::KillAttackers,
    ));
}
