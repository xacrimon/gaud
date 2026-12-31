//! Query parameters and links for long lists, which have a period and pages.

use crate::components::{CHIP, CHIP_CHOICE, CHIP_CHOSEN, FIELD, LABEL, SUBMIT};
use crate::fmt;
use crate::prelude::*;
pub use shared::routes::wabbit::paging::*;

#[component]
pub fn choice<'a, H: Renderable<AttributeValue>>(
    text: &'a str,
    href: &H,
    chosen: bool,
    title: Option<&'a str>,
) -> impl Renderable {
    maud! {
        a.(CHIP).(CHIP_CHOSEN)[chosen].(CHIP_CHOICE)[!chosen].text-center
            href=(href)
            aria-current=[chosen.then_some("true")]
            aria-label=[title] { (text) }
    }
}

/// The links to the first page and the next page.
#[derive(Renderable)]
#[maud(
    div class="flex gap-1" {
        @if let Some(newest) = &self.newest {
            Choice text="newest" href=newest chosen=false title=(None);
        }
        @if let Some(older) = &self.older {
            Choice text=">" href=older chosen=false title=(Some("older"));
        }
    }
)]
pub struct Scroller {
    newest: Option<String>,
    older: Option<String>,
}

impl Scroller {
    /// Returns `None` if there is neither.
    pub fn new(newest: Option<String>, older: Option<String>) -> Option<Self> {
        (newest.is_some() || older.is_some()).then_some(Scroller { newest, older })
    }
}

/// Renders the scroller again below the list.
#[component]
pub fn foot<'a>(scroller: Option<&'a Scroller>) -> impl Renderable {
    maud! {
        @if let Some(scroller) = scroller {
            div class="flex justify-end px-4 py-2" { (scroller) }
        }
    }
}

/// Renders a form row with the period fields, the submit button and links to common periods.
///
/// `to` returns the URL of the list for a period, given its start and end.
#[component]
pub fn period_row<'a, F: Fn(&str, &str) -> String>(
    now: i64,
    asked: &'a Period,
    to: &F,
) -> impl Renderable {
    let hour = fmt::local_input(now - 3600);
    let today = fmt::local_input(now - now.rem_euclid(86_400));
    let always = asked.since.is_empty() && asked.until.is_empty();
    let fields = [
        ("from", "from, EVE time", &asked.since),
        ("until", "until", &asked.until),
    ];

    maud! {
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
                Choice text="last hour" href=(to(&hour, "")) chosen=false title=(None);
                Choice text="today" href=(to(&today, "")) chosen=false title=(None);
                Choice text="always" href=(to("", "")) chosen=always title=(None);
            }
        }
    }
}
