//! The page of a killmail.
//!
//! `shown` has the killmail and `inventory` the items that were on the ship. `markup` renders
//! the page, using `fitting` for the fitting wheel and `eft` to export the fit as text.

pub mod fitting;
pub mod markup;

use crate::{App, layout};
use gaud::{Html, html, text};
use shared::routes::kill::shown::Killmail;

pub fn show<'a>(cx: &'a App, killmail: &'a Killmail) -> Html<'a> {
    html!(cx,
        @layout::document(text!("Killmail " (killmail.id)), false) {
            @markup::render(killmail)
        }
    )
}

/// Renders the attackers that are collapsed on the page.
pub fn attackers_only<'a>(cx: &'a App, killmail: &'a Killmail) -> Html<'a> {
    html!(cx, @markup::attacker_list(&killmail.attackers, killmail.damage_taken, false))
}
