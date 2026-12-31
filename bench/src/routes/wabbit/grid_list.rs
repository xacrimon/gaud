//! The page with current and previously watched grids, and the characters without an order.

use super::{addresses, frame, listing};
use crate::components::{self, FIELD, LABEL, SUBMIT};
use crate::{App, fmt};
use gaud::{Html, component, html, text};
pub use shared::routes::wabbit::grid_list::*;

pub fn show<'a>(cx: &'a App, shown: &'a Grids) -> Html<'a> {
    html!(cx,
        @frame::page(&shown.frame) {
            @components::section_head("grids") {
                @components::note { "who comes and goes at a structure, seen by a character docked in it" }
            }
            @frame::live(text!("/_" <addresses::GRIDS> "/live")) { @listed(shown) }
        }
    )
}

/// Renders the parts that are kept up to date.
///
/// The form isn't one of them, since that could interrupt someone typing in it.
pub fn news<'a>(cx: &'a App, shown: &'a Grids) -> Html<'a> {
    html!(cx,
        @frame::piece(WATCHED) { @watched(shown) }
        @frame::piece(IDLE) { @idle(shown) }
        @frame::piece(BEFORE) { @before(shown) }
    )
}

/// The answer to an order, which is the list again.
pub fn ordered<'a>(cx: &'a App, shown: &'a Grids) -> Html<'a> {
    html!(cx, @listed(shown))
}

/// Renders the watched grids, the characters without an order and the previously watched grids.
#[component]
fn listed(cx: &App, shown: &Grids) -> Html {
    html!(cx,
        div id=<ID> {
            @listing::problem(shown.problem.as_deref())
            @watched(shown)
            @components::section_head("characters") {
                @components::note { "when docked in a structure, they can watch its grid or fly to another" }
            }
            @if !shown.idle.is_empty() {
                @travel(&shown.idle)
            }
            @idle(shown)
            @before(shown)
        }
    )
}

#[component]
fn watched(cx: &App, shown: &Grids) -> Html {
    html!(cx,
        div id=<WATCHED> {
            @if shown.watched.is_empty() {
                @components::empty("No grids are being watched.")
            } @else {
                @listing::table_of(&["structure", "watched by", "on grid", ""]) {
                    @for one in &shown.watched {
                        @ongoing(one)
                    }
                }
            }
        }
    )
}

#[component]
fn idle(cx: &App, shown: &Grids) -> Html {
    html!(cx,
        div id=<IDLE> {
            @if shown.idle.is_empty() {
                @components::empty("No other characters are online.")
            } @else {
                @listing::table_of(&["name", "where", ""]) {
                    @for one in &shown.idle {
                        @character(one)
                    }
                }
            }
        }
    )
}

#[component]
fn before(cx: &App, shown: &Grids) -> Html {
    html!(cx,
        div id=<BEFORE> {
            @if !shown.ended.is_empty() {
                @components::section_head("watched before") {}
                @listing::table_of(&["structure", "until"]) {
                    @for watch in &shown.ended {
                        @listing::row {
                            @listing::name { @link(watch) }
                            @listing::cell { @if let Some(at) = watch.ended_at { (fmt::timestamp(at)) } }
                        }
                    }
                }
            }
        }
    )
}

#[component]
pub fn link(cx: &App, watch: &Watch) -> Html {
    html!(cx,
        a class="text-ink-strong hover:text-accent" href=(addresses::grid(watch.structure_id)) {
            (watch.name)
        }
    )
}

#[component]
fn ongoing(cx: &App, one: &Ongoing) -> Html {
    let watch = &one.watch;
    html!(cx,
        @listing::row {
            @listing::name { @link(watch) }
            @listing::cell { (watch.character_name) }
            @listing::cell {
                @match one.live {
                    Some(count) => (count),
                    None => @why_not(one),
                }
            }
            @listing::last {
                @listing::action(
                    "stop",
                    text!((addresses::grid(watch.structure_id)) "/stop"),
                    ID,
                    Some(text!(
                        "Stop watching " (watch.name) "? If " (watch.character_name)
                        " is on the way there, it will still finish the trip and dock."
                    )),
                )
            }
        }
    )
}

/// Renders the reason a grid isn't being watched even though there is an order for it.
#[component]
fn why_not(cx: &App, one: &Ongoing) -> Html {
    let Some(character) = &one.character else {
        return html!(cx, span class="text-loss" { "not online" });
    };
    let place = place(character);

    match &one.progress {
        Progress::Stuck(why) => html!(cx, span class="text-loss" { "gave up " (place) ": " (why) }),
        Progress::There(None) => html!(cx, "waiting for EVE"),
        Progress::There(Some(problem)) => html!(cx, span class="text-loss" { (problem) }),
        Progress::NoRoute => html!(cx, span class="text-loss" { "no route there, " (place) }),
        Progress::OnTheWay(jumps) => html!(cx,
            "on the way, " (jumps) @if *jumps == 1 { " jump" } @else { " jumps" } " left, " (place)
        ),
    }
}

/// Renders the form that sends an idle character to a structure.
#[component]
fn travel(cx: &App, idle: &[Character]) -> Html {
    html!(cx,
        @listing::posting(
            text!(<addresses::GRIDS> "/travel"),
            ID,
            Some(listing::ADDING),
            &[422],
            false,
        ) {
            @listing::failure("Could not send that character.")
            label class=<LABEL> for="structure" { "send to a structure" }
            div class="flex max-w-2xl flex-wrap gap-1.5" {
                select class="h-[30px] border border-line-strong bg-bg px-2 font-mono text-xs"
                    name="character_id"
                    aria-label="character" {
                    @for character in idle {
                        option value=(character.id) { (character.name) }
                    }
                }
                input class=<FIELD>
                    id="structure"
                    type="text"
                    name="structure"
                    placeholder="structure id, or a link copied from the game"
                    maxlength=(MAX_STRUCTURE)
                    autocomplete="off"
                    required;
                button class=<SUBMIT> type="submit" { "go" }
            }
            p class="font-mono text-xs text-ink-muted" {
                "The character leaves its ship behind and flies there in its capsule, through high "
                "security space where possible. It may get killed on the way."
            }
        }
    )
}

#[component]
fn character(cx: &App, character: &Character) -> Html {
    let (place, docked) = match &character.location {
        None => ("not known yet".to_owned(), false),
        Some(location) => (
            place(character),
            matches!(location.docked, Some(Docked { name: Some(_) })),
        ),
    };

    // The cell of the action is there even if it is empty.
    html!(cx,
        @listing::row {
            @listing::name { (character.name) }
            @listing::cell { (place) }
            @listing::last {
                @if docked {
                    @watch(character)
                }
            }
        }
    )
}

#[component]
fn watch(cx: &App, character: &Character) -> Html {
    html!(cx,
        @listing::posting(&addresses::GRIDS, ID, None, &[422], false) {
            input type="hidden" name="character_id" value=(character.id);
            button class="font-mono text-xs text-ink-muted hover:text-accent" type="submit" { "watch" }
        }
    )
}
