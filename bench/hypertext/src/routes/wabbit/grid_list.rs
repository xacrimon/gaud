//! The page with current and previously watched grids, and the characters without an order.

use super::addresses;
use super::frame::{Framed, Live, Piece};
use super::listing::{ADDING, Action, Cell, Failure, Last, Name, Posting, Problem, Row, Table};
use crate::components::{Empty, FIELD, LABEL, Note, SUBMIT, SectionHead};
use crate::fmt;
use crate::prelude::*;
use shared::App;
pub use shared::routes::wabbit::grid_list::*;

pub fn show(cx: &App, shown: &Grids) -> impl Renderable {
    maud! {
        Framed cx=cx frame=(&shown.frame) {
            SectionHead heading="grids" {
                Note { "who comes and goes at a structure, seen by a character docked in it" }
            }
            Live link=(attribute! { "/_" (addresses::GRIDS) "/live" }) { GridList shown=shown; }
        }
    }
}

/// Renders the parts that are kept up to date.
///
/// The form isn't one of them, since that could interrupt someone typing in it.
pub fn news(shown: &Grids) -> impl Renderable {
    maud! {
        Piece id=WATCHED { WatchedGrids shown=shown; }
        Piece id=IDLE { IdleCharacters shown=shown; }
        Piece id=BEFORE { WatchedBefore shown=shown; }
    }
}

/// The answer to an order, which is the list again.
pub fn ordered(shown: &Grids) -> impl Renderable {
    maud! { GridList shown=shown; }
}

/// Renders the watched grids, the characters without an order and the previously watched grids.
#[component]
fn grid_list<'a>(shown: &'a Grids) -> impl Renderable {
    maud! {
        div id=(ID) {
            Problem why=(shown.problem.as_deref());
            WatchedGrids shown=shown;
            SectionHead heading="characters" {
                Note { "when docked in a structure, they can watch its grid or fly to another" }
            }
            @if !shown.idle.is_empty() {
                Travel idle=(&shown.idle);
            }
            IdleCharacters shown=shown;
            WatchedBefore shown=shown;
        }
    }
}

#[component]
fn watched_grids<'a>(shown: &'a Grids) -> impl Renderable {
    maud! {
        div id=(WATCHED) {
            @if shown.watched.is_empty() {
                Empty message="No grids are being watched.";
            } @else {
                Table headings=(&["structure", "watched by", "on grid", ""]) {
                    @for one in &shown.watched {
                        OngoingRow one=one;
                    }
                }
            }
        }
    }
}

#[component]
fn idle_characters<'a>(shown: &'a Grids) -> impl Renderable {
    maud! {
        div id=(IDLE) {
            @if shown.idle.is_empty() {
                Empty message="No other characters are online.";
            } @else {
                Table headings=(&["name", "where", ""]) {
                    @for one in &shown.idle {
                        CharacterRow character=one;
                    }
                }
            }
        }
    }
}

#[component]
fn watched_before<'a>(shown: &'a Grids) -> impl Renderable {
    maud! {
        div id=(BEFORE) {
            @if !shown.ended.is_empty() {
                SectionHead heading="watched before" {}
                Table headings=(&["structure", "until"]) {
                    @for watch in &shown.ended {
                        Row {
                            Name { GridLink watch=watch; }
                            Cell { (watch.ended_at.map(fmt::timestamp)) }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn grid_link<'a>(watch: &'a Watch) -> impl Renderable {
    maud! {
        a class="text-ink-strong hover:text-accent" href=(addresses::grid(watch.structure_id)) {
            (watch.name)
        }
    }
}

#[component]
fn ongoing_row<'a>(one: &'a Ongoing) -> impl Renderable {
    let watch = &one.watch;
    maud! {
        Row {
            Name { GridLink watch=watch; }
            Cell { (watch.character_name) }
            Cell {
                @if let Some(count) = one.live {
                    (count)
                } @else {
                    WhyNot one=one;
                }
            }
            Last {
                Action name="stop"
                    post=(attribute! { (addresses::grid(watch.structure_id)) "/stop" })
                    target=ID
                    confirm=(Some(attribute! {
                        "Stop watching " (watch.name) "? If " (watch.character_name)
                        " is on the way there, it will still finish the trip and dock."
                    }));
            }
        }
    }
}

/// Renders the reason a grid isn't being watched even though there is an order for it.
#[component]
fn why_not<'a>(one: &'a Ongoing) -> impl Renderable {
    maud! {
        @if let Some(character) = &one.character {
            @match &one.progress {
                Progress::Stuck(why) => span class="text-loss" { "gave up " (place(character)) ": " (why) }
                Progress::There(None) => "waiting for EVE",
                Progress::There(Some(problem)) => span class="text-loss" { (problem) }
                Progress::NoRoute => span class="text-loss" { "no route there, " (place(character)) }
                Progress::OnTheWay(jumps) => {
                    "on the way, " (fmt::counted(*jumps, "jump")) " left, " (place(character))
                }
            }
        } @else {
            span class="text-loss" { "not online" }
        }
    }
}

/// Renders the form that sends an idle character to a structure.
#[component]
fn travel<'a>(idle: &'a [Character]) -> impl Renderable {
    maud! {
        Posting post=(attribute! { (addresses::GRIDS) "/travel" })
            target=ID
            class=(Some(ADDING))
            problems=(&[422])
            reset=false {
            Failure why="Could not send that character.";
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
}

#[component]
fn character_row<'a>(character: &'a Character) -> impl Renderable {
    let docked = character
        .location
        .as_ref()
        .and_then(|location| location.docked.as_ref());

    maud! {
        Row {
            Name { (character.name) }
            Cell {
                @if character.location.is_some() {
                    (place(character))
                } @else {
                    "not known yet"
                }
            }
            // The cell of the action is there even if it is empty.
            Last {
                @if docked.is_some_and(|docked| docked.name.is_some()) {
                    WatchForm character_id=(character.id);
                }
            }
        }
    }
}

#[component]
fn watch_form(character_id: u64) -> impl Renderable {
    maud! {
        Posting post=(addresses::GRIDS) target=ID class=(None) problems=(&[422]) reset=false {
            input type="hidden" name="character_id" value=(character_id);
            button class="font-mono text-xs text-ink-muted hover:text-accent" type="submit" { "watch" }
        }
    }
}
