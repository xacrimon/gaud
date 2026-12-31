//! The page with current and previously watched grids, and the characters without an order.

use super::{addresses, frame, listing};
use crate::components::{self, FIELD, LABEL, SUBMIT};
use crate::fmt::Timestamp;
use maud::{Html, html};
use shared::App;
pub use shared::routes::wabbit::grid_list::*;

pub fn show(app: &App, shown: &Grids) -> Html {
    let note = html! { "who comes and goes at a structure, seen by a character docked in it" };
    let link = format!("/_{}/live", addresses::GRIDS);

    frame::page(
        app,
        &shown.frame,
        html! {
            (components::section_head("grids", Some(note), None))
            (frame::live(&link, listed(shown)))
        },
    )
}

/// Renders the parts that are kept up to date.
///
/// The form isn't one of them, since that could interrupt someone typing in it.
pub fn news(shown: &Grids) -> Html {
    html! {
        (frame::piece(WATCHED, watched(shown)))
        (frame::piece(IDLE, idle(shown)))
        (frame::piece(BEFORE, before(shown)))
    }
}

/// Renders the watched grids, the characters without an order and the previously watched grids.
///
/// This is also the answer to an order.
pub fn listed(shown: &Grids) -> Html {
    let note = html! { "when docked in a structure, they can watch its grid or fly to another" };

    html! {
        div id=(ID) {
            (listing::problem(shown.problem.as_deref()))
            (watched(shown))
            (components::section_head("characters", Some(note), None))
            @if !shown.idle.is_empty() {
                (travel(&shown.idle))
            }
            (idle(shown))
            (before(shown))
        }
    }
}

fn watched(shown: &Grids) -> Html {
    html! {
        div id=(WATCHED) {
            @if shown.watched.is_empty() {
                (components::empty("No grids are being watched."))
            } @else {
                (listing::table_of(&["structure", "watched by", "on grid", ""], html! {
                    @for one in &shown.watched { (ongoing(one)) }
                }))
            }
        }
    }
}

fn idle(shown: &Grids) -> Html {
    html! {
        div id=(IDLE) {
            @if shown.idle.is_empty() {
                (components::empty("No other characters are online."))
            } @else {
                (listing::table_of(&["name", "where", ""], html! {
                    @for one in &shown.idle { (character(one)) }
                }))
            }
        }
    }
}

fn before(shown: &Grids) -> Html {
    let rows = html! {
        @for watch in &shown.ended {
            (listing::row(html! {
                (listing::name(link(watch)))
                (listing::cell(html! {
                    @if let Some(at) = watch.ended_at { (Timestamp(at)) }
                }))
            }))
        }
    };

    html! {
        div id=(BEFORE) {
            @if !shown.ended.is_empty() {
                (components::section_head("watched before", None, None))
                (listing::table_of(&["structure", "until"], rows))
            }
        }
    }
}

pub fn link(watch: &Watch) -> Html {
    html! {
        a class="text-ink-strong hover:text-accent" href=(addresses::grid(watch.structure_id)) {
            (watch.name)
        }
    }
}

fn ongoing(one: &Ongoing) -> Html {
    let watch = &one.watch;

    listing::row(html! {
        (listing::name(link(watch)))
        (listing::cell(&watch.character_name))
        @match one.live {
            Some(count) => (listing::cell(count)),
            None => (listing::cell(why_not(one))),
        }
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
fn why_not(one: &Ongoing) -> Html {
    let Some(character) = &one.character else {
        return html! { span class="text-loss" { "not online" } };
    };
    let place = place(character);

    match &one.progress {
        Progress::Stuck(why) => html! { span class="text-loss" { "gave up " (place) ": " (why) } },
        Progress::There(None) => html! { "waiting for EVE" },
        Progress::There(Some(problem)) => html! { span class="text-loss" { (problem) } },
        Progress::NoRoute => html! { span class="text-loss" { "no route there, " (place) } },
        Progress::OnTheWay(jumps) => html! {
            "on the way, " (crate::fmt::counted(*jumps, "jump")) " left, " (place)
        },
    }
}

/// Renders the form that sends an idle character to a structure.
fn travel(idle: &[Character]) -> Html {
    let fields = html! {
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
    };

    listing::posting(
        format_args!("{}/travel", addresses::GRIDS),
        ID,
        Some(listing::ADDING),
        &[422],
        false,
        fields,
    )
}

fn character(character: &Character) -> Html {
    let docked = character
        .location
        .as_ref()
        .and_then(|location| location.docked.as_ref());
    let in_named = docked.is_some_and(|docked| docked.name.is_some());

    listing::row(html! {
        (listing::name(&character.name))
        @if character.location.is_some() {
            (listing::cell(place(character)))
        } @else {
            (listing::cell("not known yet"))
        }
        // The cell of the action is there even if it is empty.
        (listing::last(html! {
            @if in_named { (watch(character)) }
        }))
    })
}

fn watch(character: &Character) -> Html {
    let fields = html! {
        input type="hidden" name="character_id" value=(character.id);
        button class="font-mono text-xs text-ink-muted hover:text-accent" type="submit" { "watch" }
    };
    let post = format_args!("{}", addresses::GRIDS);
    listing::posting(post, ID, None, &[422], false, fields)
}
