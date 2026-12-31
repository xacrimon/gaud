//! The page with alerts from the rulesets a user subscribes to, newest first.

use super::addresses;
use super::filters::Source;
use super::frame;
use super::listing::{self, CELL};
use super::paging::{self, Scrolled};
use crate::{App, components, fmt};
use gaud::{Escaped, Html, component, escaped, html};
pub use shared::routes::wabbit::alert_list::*;

pub fn alerts_page<'a>(cx: &'a App, alerts: &'a Alerts) -> Html<'a> {
    html!(cx,
        @frame::page(&alerts.frame) {
            @render(&alerts.found, &alerts.asked, alerts.older)
        }
    )
}

/// Renders a page of alerts. `older` is the id the next page continues from, if there is one.
#[component]
fn render(cx: &App, found: &[Told], asked: &Scrolled, older: Option<u64>) -> Html {
    let period = &asked.period;
    let scroller = paging::scroller(
        cx,
        (!asked.before.is_empty()).then(|| link(&period.since, &period.until, "")),
        older.map(|older| link(&period.since, &period.until, &older.to_string())),
    );
    let nothing = if period.since.is_empty() && period.until.is_empty() {
        "No alerts yet. Alerts from the rulesets you subscribe to show up here."
    } else {
        "No alerts in this period."
    };

    html!(cx,
        @components::section_head("alerts") {
            @components::note { "from the rulesets you subscribe to, newest first" }
            @components::actions(scroller.as_ref())
        }
        form class="border-b border-line px-4 py-3" action=(addresses::ALERTS) {
            @paging::period_row(period, &|since, until| link(since, until, ""))
        }
        @if found.is_empty() {
            @components::empty(nothing)
        } @else {
            @listing::table_of(&["time", "alert", ""]) {
                @for told in found {
                    @row(told)
                }
            }
        }
        @paging::foot(scroller.as_ref())
    )
}

const LINK: Escaped = escaped!("text-ink-muted hover:text-accent");

#[component]
fn row(cx: &App, told: &Told) -> Html {
    html!(cx,
        tr class="border-b border-line-soft" {
            td class={ <CELL> " text-ink-muted md:whitespace-nowrap" } { (fmt::timestamp(told.at)) }
            // `w-full` makes this cell take the remaining width.
            td class={ <CELL> " w-full wrap-anywhere text-ink-strong" } {
                (told.text)
                span class="block text-ink-muted" { (told.ruleset) ": " (told.rule) }
            }
            td class="px-4 py-1.5 text-right font-mono text-xs whitespace-nowrap" {
                a class=<LINK> href=(told.about) { (source_name(told.source)) }
                " "
                @if told.source == Source::Map {
                    a class={ <LINK> " ml-2" } href=(addresses::history_of(told.system_id)) { "history" }
                }
            }
        }
    )
}
