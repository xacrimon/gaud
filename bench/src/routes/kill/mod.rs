//! The page of a killmail.
//!
//! `shown` has the killmail and `inventory` the items that were on the ship. `markup` renders
//! the page, using `fitting` for the fitting wheel and `eft` to export the fit as text.

pub mod eft;
pub mod fitting;
pub mod inventory;
pub mod markup;
pub mod shown;

use crate::data::{Rng, Universe};
use crate::{App, Page, Who, layout};
use gaud::{Html, html};
use shown::{ATTACKERS_SHOWN, Killmail, Victim};

fn show<'a>(cx: &'a App, killmail: &'a Killmail) -> Html<'a> {
    html!(cx,
        @layout::document(&format!("Killmail {}", killmail.id), false) {
            @markup::render(killmail)
        }
    )
}

/// Renders the attackers that are collapsed on the page.
fn attackers_only<'a>(cx: &'a App, killmail: &'a Killmail) -> Html<'a> {
    html!(cx, @markup::attacker_list(&killmail.attackers, killmail.damage_taken, false))
}

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let rng = &mut Rng::new(110);
    let route = "/kill/{id}";

    let killmail = Killmail::generate(universe, rng, Victim::Pilot, 37, ATTACKERS_SHOWN);
    pages.push(Page::new("kill", route, Who::Anonymous, killmail, show));

    let killmail = Killmail::generate(universe, rng, Victim::Pilot, 240, 240);
    pages.push(Page::new(
        "kill_all_attackers",
        "/kill/{id}?attackers=all",
        Who::Pilot,
        killmail,
        show,
    ));

    let killmail = Killmail::generate(universe, rng, Victim::Structure, 6, ATTACKERS_SHOWN);
    pages.push(Page::new(
        "kill_structure",
        route,
        Who::Anonymous,
        killmail,
        show,
    ));

    let killmail = Killmail::generate(universe, rng, Victim::Capsule, 1, ATTACKERS_SHOWN);
    pages.push(Page::new(
        "kill_capsule",
        route,
        Who::Anonymous,
        killmail,
        show,
    ));

    let mut killmail = Killmail::generate(universe, rng, Victim::Pilot, 100, 100);
    killmail.attackers.drain(..ATTACKERS_SHOWN);
    pages.push(Page::new(
        "kill_attackers_part",
        "/_/kill/{id}/attackers",
        Who::Anonymous,
        killmail,
        attackers_only,
    ));
}
