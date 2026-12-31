//! The page of a killmail. `markup` renders it, using `fitting` for the fitting wheel.

pub mod fitting;
pub mod markup;

use crate::layout::Document;
use crate::prelude::*;
use markup::{AttackerList, KillPage};
use shared::App;
use shared::routes::kill::shown::Killmail;

pub fn show(cx: &App, killmail: &Killmail) -> impl Renderable {
    let title = format!("Killmail {}", killmail.id);
    maud! {
        Document cx=cx page_title=(&title) full_width=false {
            KillPage killmail=killmail;
        }
    }
}

/// Renders the attackers that are collapsed on the page.
pub fn attackers_only(killmail: &Killmail) -> impl Renderable {
    maud! {
        AttackerList attackers=(&killmail.attackers)
            damage_taken=(killmail.damage_taken)
            leading=false;
    }
}
