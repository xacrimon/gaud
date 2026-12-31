//! The page with systems whose local chat we read now, or have read before.

use super::frame::Frame;
use super::{addresses, frame, listing};
use crate::components;
use crate::data::{NOW, Rng, System, Universe};
use crate::{App, Page, Who, fmt};
use gaud::{Html, component, html, text};

/// The maximum number of previously watched systems to list.
const MOST_BEFORE: usize = 100;
const ID: &str = "wabbit-local";

/// A system where we currently know who is there.
struct Live {
    since: i64,
    count: u64,
}

/// A system that has some of our characters in it.
struct Followed {
    system: System,
    /// `None` if EVE doesn't list the pilots in this system.
    live: Option<Live>,
    /// The names of the characters.
    by: Vec<String>,
}

/// A character that can't see who is in its system.
struct Silent {
    name: String,
    /// The name of the system, if EVE has told us where the character is.
    system: Option<String>,
    why: String,
}

pub struct Local {
    frame: Frame,
    followed: Vec<Followed>,
    silent: Vec<Silent>,
    /// Previously watched systems and when that ended, newest first.
    before: Vec<(System, i64)>,
}

fn show<'a>(cx: &'a App, shown: &'a Local) -> Html<'a> {
    html!(cx,
        @frame::page(&shown.frame) {
            @components::section_head("local") {
                @components::note { "who is in the same systems as our characters" }
            }
            @frame::live(text!("/_" <addresses::LOCAL> "/live")) { @listed(shown) }
        }
    )
}

/// Renders the partial that keeps the page up to date.
fn news<'a>(cx: &'a App, shown: &'a Local) -> Html<'a> {
    html!(cx, @frame::piece(ID) { @listed(shown) })
}

#[component]
fn listed(cx: &App, shown: &Local) -> Html {
    html!(cx,
        div id=<ID> {
            @if shown.followed.is_empty() {
                @components::empty("None of our characters are in a system right now.")
            } @else {
                @listing::table_of(&["system", "pilots", "seen by", "since"]) {
                    @for one in &shown.followed {
                        @followed(one)
                    }
                }
            }
            @if !shown.silent.is_empty() {
                @components::section_head("characters that can't see local") {}
                @listing::table_of(&["name", "system", "why"]) {
                    @for one in &shown.silent {
                        @listing::row {
                            @listing::name { (one.name) }
                            @listing::cell { (one.system.as_deref().unwrap_or("not known yet")) }
                            @listing::cell { (one.why) }
                        }
                    }
                }
            }
            @if !shown.before.is_empty() {
                @components::section_head("watched before") {}
                @listing::table_of(&["system", "until"]) {
                    @for (system, at) in &shown.before {
                        @listing::row {
                            @listing::name { @link(system) }
                            @listing::cell { (fmt::timestamp(*at)) }
                        }
                    }
                }
            }
        }
    )
}

#[component]
fn followed(cx: &App, one: &Followed) -> Html {
    html!(cx,
        @listing::row {
            @listing::name { @link(&one.system) }
            @listing::cell {
                @match &one.live {
                    None => "hidden by EVE",
                    Some(live) => span class="text-ink-strong" { (fmt::number(live.count)) }
                }
            }
            @listing::cell {
                @for (at, name) in one.by.iter().enumerate() {
                    @if at > 0 { ", " }
                    (name)
                }
            }
            @listing::cell {
                @if let Some(live) = &one.live { (fmt::timestamp(live.since)) }
            }
        }
    )
}

#[component]
fn link(cx: &App, system: &System) -> Html {
    html!(cx, @frame::system(system, Some(&addresses::local(system.id)), None))
}

/// Renders how many pilots are in local for the card of a system on the map.
///
/// `count` is `None` if the system isn't being watched right now. Then this is when it was
/// last watched, or `None` if it never was.
pub fn on_map<'a>(
    cx: &'a App,
    system_id: u64,
    count: Option<u64>,
    last_watched: Option<i64>,
) -> Option<Html<'a>> {
    if count.is_none() && last_watched.is_none() {
        return None;
    }

    Some(html!(cx,
        p {
            a class="text-ink-strong hover:text-accent" href=(addresses::local(system_id)) {
                @match count {
                    Some(count) => { (fmt::number(count)) " in local" }
                    None => "local",
                }
            }
            @if let (None, Some(at)) = (count, last_watched) {
                span class="text-ink-muted" { ", last seen " (fmt::timestamp(at)) }
            }
        }
    ))
}

fn generate(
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
        show,
    ));
    pages.push(Page::new(
        "wabbit_local_empty",
        "/wabbit/local",
        Who::User,
        generate(universe, rng, 0, 0, 0),
        show,
    ));
    pages.push(Page::new(
        "wabbit_local_live",
        "/_/wabbit/local/live",
        Who::User,
        generate(universe, rng, 5, 1, 100),
        news,
    ));
}
