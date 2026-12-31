//! The history page of the map, which lists the changes that match a filter, newest first.
//!
//! The filter comes from the form above the list and is stored in the query string, so the
//! history of a place can be linked to by putting that place in the URL.

use super::filter_fields::{self, Asked};
use super::filters::Source;
use super::frame;
use super::listing::{self, CELL};
use super::marks;
use super::{addresses, paging};
use crate::data::System;
use crate::{App, components, fmt};
use gaud::{Html, component, html};
pub use shared::routes::wabbit::history_list::*;

pub fn history_page<'a>(cx: &'a App, found: &'a History) -> Html<'a> {
    html!(cx,
        @frame::page(&found.frame) {
            @render(&found.asked, &found.changes, found.older.as_deref())
        }
    )
}

/// Renders a page of changes. `older` is the key of the last one, if there are more pages.
#[component]
fn render(cx: &App, asked: &Asked, changes: &[Change], older: Option<&str>) -> Html {
    let scroller = paging::scroller(
        cx,
        (!asked.scrolled.before.is_empty()).then(|| asked.link(addresses::HISTORY, &[])),
        older.map(|older| asked.link(addresses::HISTORY, &[("before", older)])),
    );
    let nothing = if !asked.mistakes.0.is_empty() {
        "The filter has errors, see above."
    } else if asked.is_everything() {
        "Nothing has changed since skynet started watching."
    } else {
        "No changes match the filter."
    };

    html!(cx,
        @components::section_head("history") {
            @components::note { "newest first" }
            @components::actions(scroller.as_ref())
        }
        form class="flex flex-col gap-3 border-b border-line px-4 py-3" action=<addresses::HISTORY> {
            @filter_fields::render(&asked.typed, &asked.mistakes, &[Source::Map], true, "history")
            @paging::period_row(&asked.scrolled.period, &|since, until| {
                asked.link(addresses::HISTORY, &[("from", since), ("until", until)])
            })
        }
        @if changes.is_empty() {
            @components::empty(nothing)
        } @else {
            @listing::table_of(&["time", "system", "change"]) {
                @for change in changes {
                    @row(change, asked)
                }
            }
        }
        @paging::foot(scroller.as_ref())
    )
}

#[component]
fn row(cx: &App, change: &Change, asked: &Asked) -> Html {
    // How long it lasted is only said about what's now gone.
    let lasted = change.at - change.since;

    html!(cx,
        tr class="border-b border-line-soft" {
            td class={ <CELL> " text-ink-muted md:whitespace-nowrap" } { (fmt::timestamp(change.at)) }
            td class={ <CELL> " md:whitespace-nowrap" } { @system(&change.system, asked) }
            // `w-full` makes this cell take the remaining width.
            td class={ <CELL> " w-full" } {
                div class="flex items-center gap-2.5" {
                    // If the level dropped to 0, we show a faded mark of the previous level.
                    span."flex size-4 shrink-0 items-center justify-center".opacity-35[change.now == 0] {
                        @mark(change.kind, if change.now > 0 { change.now } else { change.was })
                    }
                    span class="text-ink-muted" {
                        span class="text-ink-strong" {
                            (changed(change.kind, change.was, change.now, change.most))
                        }
                        @if !change.seen {
                            " " <UNSEEN>
                        } @else if change.now == 0 {
                            @if lasted >= 60 {
                                " after " (fmt::stay(lasted, change.since_known))
                            } @else if change.since_known {
                                " " (fmt::stay(lasted, true))
                            }
                        }
                    }
                }
            }
        }
    )
}

/// Renders a system and its region, which both link to the same history for that place.
#[component]
fn system(cx: &App, system: &System, asked: &Asked) -> Html {
    let there = |place: &str| asked.link(addresses::HISTORY, &[("places", place), ("exclude", "")]);
    let here = there(&format!("#{}", system.id));
    let region = system
        .region
        .as_ref()
        .map(|region| there(&format!("region #{}", region.id)));

    html!(cx, @frame::system(system, Some(&here), region.as_deref()))
}

#[component]
fn mark(cx: &App, kind: Kind, level: u32) -> Html {
    html!(cx,
        @match kind {
            Kind::CynoField => @marks::cyno_field(),
            Kind::CynoGenerator => @marks::cyno_generator(),
            Kind::Interference => @marks::interference(band(level)),
        }
    )
}
