//! The page with alerts from the rulesets a user subscribes to, newest first.

use super::addresses;
use super::filters::Source;
use super::frame::Framed;
use super::listing::{CELL, Table};
use super::paging::{Foot, PeriodRow, Scroller};
use crate::components::{Actions, Empty, Note, SectionHead};
use crate::fmt;
use crate::prelude::*;
use shared::App;
pub use shared::routes::wabbit::alert_list::*;

/// Renders a page of alerts.
pub fn alerts_page(cx: &App, alerts: &Alerts) -> impl Renderable {
    let (found, period) = (&alerts.found, &alerts.asked.period);
    let scroller = Scroller::new(
        (!alerts.asked.before.is_empty()).then(|| link(&period.since, &period.until, "")),
        alerts
            .older
            .map(|older| link(&period.since, &period.until, &older.to_string())),
    );
    let nothing = if period.since.is_empty() && period.until.is_empty() {
        "No alerts yet. Alerts from the rulesets you subscribe to show up here."
    } else {
        "No alerts in this period."
    };

    maud! {
        Framed cx=cx frame=(&alerts.frame) {
            SectionHead heading="alerts" {
                Note { "from the rulesets you subscribe to, newest first" }
                @if let Some(scroller) = &scroller {
                    Actions { (scroller) }
                }
            }
            form class="border-b border-line px-4 py-3" action=(addresses::ALERTS) {
                PeriodRow now=(cx.now) asked=period to=(|since: &str, until: &str| link(since, until, ""));
            }
            @if found.is_empty() {
                Empty message=nothing;
            } @else {
                Table headings=(&["time", "alert", ""]) {
                    @for told in found {
                        AlertRow told=told;
                    }
                }
            }
            Foot scroller=(scroller.as_ref());
        }
    }
}

const LINK: &str = "text-ink-muted hover:text-accent";

#[component]
fn alert_row<'a>(told: &'a Told) -> impl Renderable {
    maud! {
        tr class="border-b border-line-soft" {
            td class={ (CELL) " text-ink-muted md:whitespace-nowrap" } { (fmt::timestamp(told.at)) }
            // `w-full` makes this cell take the remaining width.
            td class={ (CELL) " w-full wrap-anywhere text-ink-strong" } {
                (told.text)
                span class="block text-ink-muted" { (told.ruleset) ": " (told.rule) }
            }
            td class="px-4 py-1.5 text-right font-mono text-xs whitespace-nowrap" {
                a class=(LINK) href=(told.about) { (source_name(told.source)) }
                " "
                @if told.source == Source::Map {
                    a class={ (LINK) " ml-2" } href=(addresses::history_of(told.system_id)) { "history" }
                }
            }
        }
    }
}
