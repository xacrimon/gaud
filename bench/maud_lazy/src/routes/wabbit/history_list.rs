//! The history page of the map, which lists the changes that match a filter, newest first.
//!
//! The filter comes from the form above the list and is stored in the query string, so the
//! history of a place can be linked to by putting that place in the URL.

use super::filter_fields::{self, Asked};
use super::filters::Source;
use super::listing::{self, CELL};
use super::{addresses, frame, marks, paging};
use crate::components;
use crate::fmt::{self, Timestamp};
use maud::{ToHtml, html_lazy};
use shared::App;
use shared::data::System;
pub use shared::routes::wabbit::history_list::*;

pub fn history_page(app: &App, found: &History) -> impl ToHtml {
    let (asked, changes) = (&found.asked, &found.changes);
    let scroller = paging::scroller(
        (!asked.scrolled.before.is_empty()).then(|| asked.link(addresses::HISTORY, &[])),
        found
            .older
            .as_ref()
            .map(|older| asked.link(addresses::HISTORY, &[("before", older)])),
    );
    let nothing = if !asked.mistakes.0.is_empty() {
        "The filter has errors, see above."
    } else if asked.is_everything() {
        "Nothing has changed since skynet started watching."
    } else {
        "No changes match the filter."
    };

    frame::page(
        app,
        &found.frame,
        html_lazy! {
            // The scroller is both above and below the list.
            @let scroller = scroller.as_ref();
            (components::section_head("history", html_lazy! {
                (components::note("newest first"))
                (components::actions(scroller))
            }))
            form class="flex flex-col gap-3 border-b border-line px-4 py-3" action=(addresses::HISTORY) {
                (filter_fields::render(&asked.typed, &asked.mistakes, &[Source::Map], true, "history"))
                (paging::period_row(app.now, &asked.scrolled.period, |since, until| {
                    asked.link(addresses::HISTORY, &[("from", since), ("until", until)])
                }))
            }
            @if changes.is_empty() {
                (components::empty(nothing))
            } @else {
                (listing::table_of(&["time", "system", "change"], html_lazy! {
                    @for change in changes { (row(change, asked)) }
                }))
            }
            (paging::foot(scroller))
        },
    )
}

fn row(change: &Change, asked: &Asked) -> impl ToHtml {
    let gone = change.now == 0;
    // How long it lasted is only said about what's now gone.
    let lasted = change.at - change.since;
    // If the level dropped to 0, we show a faded mark of the previous level.
    let level = if gone { change.was } else { change.now };

    html_lazy! {
        tr class="border-b border-line-soft" {
            td class={ (CELL) " text-ink-muted md:whitespace-nowrap" } { (Timestamp(change.at)) }
            td class={ (CELL) " md:whitespace-nowrap" } { (system(&change.system, asked)) }
            // `w-full` makes this cell take the remaining width.
            td class={ (CELL) " w-full" } {
                div class="flex items-center gap-2.5" {
                    span.flex.size-4.shrink-0.items-center.justify-center.opacity-35[gone] {
                        (mark(change.kind, level))
                    }
                    span class="text-ink-muted" {
                        span class="text-ink-strong" {
                            (changed(change.kind, change.was, change.now, change.most))
                        }
                        @if !change.seen {
                            " " (UNSEEN)
                        } @else if gone {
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
    }
}

/// Renders a system and its region, which both link to the same history for that place.
fn system(system: &System, asked: &Asked) -> impl ToHtml {
    let there = |place: &str| asked.link(addresses::HISTORY, &[("places", place), ("exclude", "")]);
    let here = there(&format!("#{}", system.id));
    let region = system
        .region
        .as_ref()
        .map(|region| there(&format!("region #{}", region.id)));

    html_lazy! {
        (frame::system(system, Some(&here), region.as_deref()))
    }
}

fn mark(kind: Kind, level: u32) -> impl ToHtml {
    html_lazy! {
        @match kind {
            Kind::CynoField => (marks::CYNO_FIELD),
            Kind::CynoGenerator => (marks::CYNO_GENERATOR),
            Kind::Interference => (marks::interference(band(level))),
        }
    }
}
