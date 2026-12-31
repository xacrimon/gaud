//! The page of a killmail.
//!
//! `markup` renders the page, using `fitting` for the fitting wheel.

pub mod fitting;
pub mod markup;

use crate::layout;
use maud::{ToHtml, html_lazy};
use shared::App;
use shared::routes::kill::shown::Killmail;

pub fn show(app: &App, killmail: &Killmail) -> impl ToHtml {
    html_lazy! {
        (layout::document(
            app,
            format_args!("Killmail {}", killmail.id),
            false,
            markup::render(killmail),
        ))
    }
}

/// Renders the attackers that are collapsed on the page.
pub fn attackers_only(killmail: &Killmail) -> impl ToHtml {
    markup::attacker_list(&killmail.attackers, killmail.damage_taken, false)
}
