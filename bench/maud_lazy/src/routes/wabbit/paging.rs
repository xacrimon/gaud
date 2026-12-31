//! Query parameters and links for long lists, which have a period and pages.

use crate::components::{CHIP, CHIP_CHOICE, CHIP_CHOSEN, FIELD, LABEL, SUBMIT};
use crate::fmt;
use maud::{ToHtml, html_lazy};
pub use shared::routes::wabbit::paging::*;

pub fn choice(text: &str, href: &str, chosen: bool, title: Option<&str>) -> impl ToHtml {
    let state = if chosen { CHIP_CHOSEN } else { CHIP_CHOICE };
    html_lazy! {
        a.(CHIP).(state).text-center
            href=(href)
            aria-current=[chosen.then_some("true")]
            aria-label=[title] { (text) }
    }
}

/// Renders the scroller again below the list.
pub fn foot(scroller: Option<impl ToHtml>) -> impl ToHtml {
    html_lazy! {
        @if let Some(scroller) = &scroller {
            div class="flex justify-end px-4 py-2" { (scroller) }
        }
    }
}

/// Renders links to the first page and the next page, for those that are given.
pub fn scroller(newest: Option<String>, older: Option<String>) -> Option<impl ToHtml> {
    if newest.is_none() && older.is_none() {
        return None;
    }

    Some(html_lazy! {
        div class="flex gap-1" {
            @if let Some(newest) = &newest { (choice("newest", newest, false, None)) }
            @if let Some(older) = &older { (choice(">", older, false, Some("older"))) }
        }
    })
}

/// Renders a form row with the period fields, the submit button and links to common periods.
///
/// `to` returns the URL of the list for a period, given its start and end.
pub fn period_row(now: i64, asked: &Period, to: impl Fn(&str, &str) -> String) -> impl ToHtml {
    let hour = fmt::local_input(now - 3600);
    let today = fmt::local_input(now - now.rem_euclid(86_400));
    let always = asked.since.is_empty() && asked.until.is_empty();
    let fields = [
        ("from", "from, EVE time", &asked.since),
        ("until", "until", &asked.until),
    ];

    html_lazy! {
        div class="flex flex-wrap items-end gap-x-3 gap-y-2.5" {
            @for (name, title, value) in fields {
                label class="flex flex-col gap-1" {
                    span class=(LABEL) { (title) }
                    input class={ (FIELD) " flex-none scheme-dark" }
                        type="datetime-local"
                        name=(name)
                        value=(value);
                }
            }
            button class=(SUBMIT) type="submit" { "show" }
            div class="ml-auto flex flex-wrap gap-1" {
                (choice("last hour", &to(&hour, ""), false, None))
                (choice("today", &to(&today, ""), false, None))
                (choice("always", &to("", ""), always, None))
            }
        }
    }
}
