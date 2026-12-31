//! The history page of the map, which lists the changes that match a filter, newest first.
//!
//! The filter comes from the form above the list and is stored in the query string, so the
//! history of a place can be linked to by putting that place in the URL.

use super::addresses;
use super::filter_fields::{Asked, FilterFields};
use super::filters::Source;
use super::frame::{Framed, SystemName};
use super::listing::{CELL, Table};
use super::marks::{CynoField, CynoGenerator, Interference};
use super::paging::{Foot, PeriodRow, Scroller};
use crate::components::{Actions, Empty, Note, SectionHead};
use crate::data::System;
use crate::fmt;
use crate::prelude::*;
use shared::App;
pub use shared::routes::wabbit::history_list::*;

/// Renders a page of changes.
pub fn history_page(cx: &App, found: &History) -> impl Renderable {
    let (asked, changes) = (&found.asked, &found.changes);
    let scroller = Scroller::new(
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

    maud! {
        Framed cx=cx frame=(&found.frame) {
            SectionHead heading="history" {
                Note { "newest first" }
                @if let Some(scroller) = &scroller {
                    Actions { (scroller) }
                }
            }
            form class="flex flex-col gap-3 border-b border-line px-4 py-3" action=(addresses::HISTORY) {
                FilterFields typed=(&asked.typed)
                    mistakes=(&asked.mistakes)
                    sources=(&[Source::Map])
                    places=true
                    id="history";
                PeriodRow now=(cx.now) asked=(&asked.scrolled.period) to=(|since: &str, until: &str| {
                    asked.link(addresses::HISTORY, &[("from", since), ("until", until)])
                });
            }
            @if changes.is_empty() {
                Empty message=nothing;
            } @else {
                Table headings=(&["time", "system", "change"]) {
                    @for change in changes {
                        ChangeRow change=change asked=asked;
                    }
                }
            }
            Foot scroller=(scroller.as_ref());
        }
    }
}

#[component]
fn change_row<'a>(change: &'a Change, asked: &'a Asked) -> impl Renderable {
    // How long it lasted is only said about what's now gone.
    let lasted = change.at - change.since;

    maud! {
        tr class="border-b border-line-soft" {
            td class={ (CELL) " text-ink-muted md:whitespace-nowrap" } { (fmt::timestamp(change.at)) }
            td class={ (CELL) " md:whitespace-nowrap" } { SystemLink system=(&change.system) asked=asked; }
            // `w-full` makes this cell take the remaining width.
            td class={ (CELL) " w-full" } {
                div class="flex items-center gap-2.5" {
                    // If the level dropped to 0, we show a faded mark of the previous level.
                    span."flex size-4 shrink-0 items-center justify-center".opacity-35[change.now == 0] {
                        Mark kind=(change.kind) level=(if change.now > 0 { change.now } else { change.was });
                    }
                    span class="text-ink-muted" {
                        span class="text-ink-strong" {
                            (changed(change.kind, change.was, change.now, change.most))
                        }
                        @if !change.seen {
                            " " (UNSEEN)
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
    }
}

/// Renders a system and its region, which both link to the same history for that place.
#[component]
fn system_link<'a>(system: &'a System, asked: &'a Asked) -> impl Renderable {
    let there = |place: &str| asked.link(addresses::HISTORY, &[("places", place), ("exclude", "")]);
    let here = there(&format!("#{}", system.id));
    let region = system
        .region
        .as_ref()
        .map(|region| there(&format!("region #{}", region.id)));

    maud! { SystemName system=system href=(Some(&here)) region_href=(region.as_deref()); }
}

#[component]
fn mark(kind: Kind, level: u32) -> impl Renderable {
    maud! {
        @match kind {
            Kind::CynoField => CynoField;
            Kind::CynoGenerator => CynoGenerator;
            Kind::Interference => Interference band=(band(level));
        }
    }
}
