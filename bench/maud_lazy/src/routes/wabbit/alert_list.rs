//! The page with alerts from the rulesets a user subscribes to, newest first.

use super::filters::Source;
use super::listing::{self, CELL};
use super::{addresses, frame, paging};
use crate::components;
use crate::fmt::Timestamp;
use maud::{ToHtml, html_lazy};
use shared::App;
pub use shared::routes::wabbit::alert_list::*;

pub fn alerts_page(app: &App, alerts: &Alerts) -> impl ToHtml {
    let (found, asked) = (&alerts.found, &alerts.asked);
    let period = &asked.period;
    let scroller = paging::scroller(
        (!asked.before.is_empty()).then(|| link(&period.since, &period.until, "")),
        alerts
            .older
            .map(|older| link(&period.since, &period.until, &older.to_string())),
    );
    let nothing = if period.since.is_empty() && period.until.is_empty() {
        "No alerts yet. Alerts from the rulesets you subscribe to show up here."
    } else {
        "No alerts in this period."
    };

    frame::page(
        app,
        &alerts.frame,
        html_lazy! {
            // The scroller is both above and below the list.
            @let scroller = scroller.as_ref();
            (components::section_head("alerts", html_lazy! {
                (components::note("from the rulesets you subscribe to, newest first"))
                (components::actions(scroller))
            }))
            form class="border-b border-line px-4 py-3" action=(addresses::ALERTS) {
                (paging::period_row(app.now, period, |since, until| link(since, until, "")))
            }
            @if found.is_empty() {
                (components::empty(nothing))
            } @else {
                (listing::table_of(&["time", "alert", ""], html_lazy! {
                    @for told in found { (row(told)) }
                }))
            }
            (paging::foot(scroller))
        },
    )
}

const LINK: &str = "text-ink-muted hover:text-accent";

fn row(told: &Told) -> impl ToHtml {
    html_lazy! {
        tr class="border-b border-line-soft" {
            td class={ (CELL) " text-ink-muted md:whitespace-nowrap" } { (Timestamp(told.at)) }
            // `w-full` makes this cell take the remaining width.
            td class={ (CELL) " w-full wrap-anywhere text-ink-strong" } {
                (told.text)
                span class="block text-ink-muted" { (told.ruleset) ": " (told.rule) }
            }
            td class="px-4 py-1.5 text-right font-mono text-xs whitespace-nowrap" {
                a class=(LINK) href=(told.about) { (source_name(told.source)) }
                " "
                @if told.source == Source::Map {
                    a.(LINK).ml-2 href=(addresses::history_of(told.system_id)) { "history" }
                }
            }
        }
    }
}
