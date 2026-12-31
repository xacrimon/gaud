//! The page with current and previously watched grids, and the characters without an order.

use super::{addresses, frame, listing};
use crate::components::{self, FIELD, LABEL, SUBMIT};
use crate::fmt::{Timestamp, counted};
use maud::{ToHtml, html_lazy};
use shared::App;
pub use shared::routes::wabbit::grid_list::*;

pub fn show(app: &App, shown: &Grids) -> impl ToHtml {
    frame::page(
        app,
        &shown.frame,
        html_lazy! {
            (components::section_head("grids", components::note(
                "who comes and goes at a structure, seen by a character docked in it",
            )))
            (frame::live(format_args!("/_{}/live", addresses::GRIDS), listed(shown)))
        },
    )
}

/// Renders the parts that are kept up to date.
///
/// The form isn't one of them, since that could interrupt someone typing in it.
pub fn news(shown: &Grids) -> impl ToHtml {
    html_lazy! {
        (frame::piece(WATCHED, watched(shown)))
        (frame::piece(IDLE, idle(shown)))
        (frame::piece(BEFORE, before(shown)))
    }
}

/// Renders the watched grids, the characters without an order and the previously watched grids.
///
/// This is also the answer to an order.
pub fn listed(shown: &Grids) -> impl ToHtml {
    html_lazy! {
        div id=(ID) {
            (listing::problem(shown.problem.as_deref()))
            (watched(shown))
            (components::section_head("characters", components::note(
                "when docked in a structure, they can watch its grid or fly to another",
            )))
            @if !shown.idle.is_empty() {
                (travel(&shown.idle))
            }
            (idle(shown))
            (before(shown))
        }
    }
}

fn watched(shown: &Grids) -> impl ToHtml {
    html_lazy! {
        div id=(WATCHED) {
            @if shown.watched.is_empty() {
                (components::empty("No grids are being watched."))
            } @else {
                (listing::table_of(&["structure", "watched by", "on grid", ""], html_lazy! {
                    @for one in &shown.watched { (ongoing(one)) }
                }))
            }
        }
    }
}

fn idle(shown: &Grids) -> impl ToHtml {
    html_lazy! {
        div id=(IDLE) {
            @if shown.idle.is_empty() {
                (components::empty("No other characters are online."))
            } @else {
                (listing::table_of(&["name", "where", ""], html_lazy! {
                    @for one in &shown.idle { (character(one)) }
                }))
            }
        }
    }
}

fn before(shown: &Grids) -> impl ToHtml {
    html_lazy! {
        div id=(BEFORE) {
            @if !shown.ended.is_empty() {
                (components::section_head("watched before", ""))
                (listing::table_of(&["structure", "until"], html_lazy! {
                    @for watch in &shown.ended {
                        (listing::row(html_lazy! {
                            (listing::name(link(watch)))
                            (listing::cell(html_lazy! {
                                @if let Some(at) = watch.ended_at { (Timestamp(at)) }
                            }))
                        }))
                    }
                }))
            }
        }
    }
}

pub fn link(watch: &Watch) -> impl ToHtml {
    html_lazy! {
        a class="text-ink-strong hover:text-accent" href=(addresses::grid(watch.structure_id)) {
            (watch.name)
        }
    }
}

fn ongoing(one: &Ongoing) -> impl ToHtml {
    let watch = &one.watch;

    listing::row(html_lazy! {
        (listing::name(link(watch)))
        (listing::cell(&watch.character_name))
        (listing::cell(html_lazy! {
            @match one.live {
                Some(count) => (count),
                None => (why_not(one)),
            }
        }))
        (listing::last(listing::action(
            "stop",
            format_args!("{}/stop", addresses::grid(watch.structure_id)),
            ID,
            Some(format_args!(
                "Stop watching {}? If {} is on the way there, it will still finish the trip and dock.",
                watch.name, watch.character_name,
            )),
        )))
    })
}

/// Renders the reason a grid isn't being watched even though there is an order for it.
fn why_not(one: &Ongoing) -> impl ToHtml {
    html_lazy! {
        @if let Some(character) = &one.character {
            @let place = place(character);
            @match &one.progress {
                Progress::Stuck(why) => span class="text-loss" { "gave up " (place) ": " (why) }
                Progress::There(None) => "waiting for EVE",
                Progress::There(Some(problem)) => span class="text-loss" { (problem) }
                Progress::NoRoute => span class="text-loss" { "no route there, " (place) }
                Progress::OnTheWay(jumps) => {
                    "on the way, " (counted(*jumps, "jump")) " left, " (place)
                }
            }
        } @else {
            span class="text-loss" { "not online" }
        }
    }
}

/// Renders the form that sends an idle character to a structure.
fn travel(idle: &[Character]) -> impl ToHtml {
    html_lazy! {
        (listing::posting(
            format_args!("{}/travel", addresses::GRIDS),
            ID,
            Some(listing::ADDING),
            &[422],
            false,
            travel_fields(idle),
        ))
    }
}

fn travel_fields(idle: &[Character]) -> impl ToHtml {
    html_lazy! {
        (listing::failure("Could not send that character."))
        label class=(LABEL) for="structure" { "send to a structure" }
        div class="flex max-w-2xl flex-wrap gap-1.5" {
            select class="h-[30px] border border-line-strong bg-bg px-2 font-mono text-xs"
                name="character_id"
                aria-label="character" {
                @for character in idle {
                    option value=(character.id) { (character.name) }
                }
            }
            input class=(FIELD)
                id="structure"
                type="text"
                name="structure"
                placeholder="structure id, or a link copied from the game"
                maxlength=(MAX_STRUCTURE)
                autocomplete="off"
                required;
            button class=(SUBMIT) type="submit" { "go" }
        }
        p class="font-mono text-xs text-ink-muted" {
            "The character leaves its ship behind and flies there in its capsule, through high "
            "security space where possible. It may get killed on the way."
        }
    }
}

fn character(character: &Character) -> impl ToHtml {
    let docked = character
        .location
        .as_ref()
        .and_then(|location| location.docked.as_ref());
    let in_named = docked.is_some_and(|docked| docked.name.is_some());

    listing::row(html_lazy! {
        (listing::name(&character.name))
        (listing::cell(html_lazy! {
            @if character.location.is_some() { (place(character)) } @else { "not known yet" }
        }))
        // The cell of the action is there even if it is empty.
        (listing::last(html_lazy! {
            @if in_named { (watch(character)) }
        }))
    })
}

fn watch(character: &Character) -> impl ToHtml {
    html_lazy! {
        (listing::posting(format_args!("{}", addresses::GRIDS), ID, None, &[422], false, html_lazy! {
            input type="hidden" name="character_id" value=(character.id);
            button class="font-mono text-xs text-ink-muted hover:text-accent" type="submit" { "watch" }
        }))
    }
}
