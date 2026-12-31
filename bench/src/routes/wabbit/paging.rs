//! Query parameters and links for long lists, which have a period and pages.

use crate::App;
use crate::components::{CHIP, CHIP_CHOICE, CHIP_CHOSEN, FIELD, LABEL, SUBMIT};
use crate::fmt;
use gaud::{Html, component, html};

/// The period to limit a list to, in EVE time. Both are values of a `datetime-local` input,
/// which may be empty.
#[derive(Clone, Default, Debug)]
pub struct Period {
    pub since: String,
    pub until: String,
}

/// A page of a long list, which starts after the last entry of the previous page.
#[derive(Clone, Default, Debug)]
pub struct Scrolled {
    pub period: Period,
    /// The key of that entry. Empty for the first page.
    pub before: String,
}

fn quoted(value: &str, out: &mut String) {
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'_' | b'.' | b'-' | b'~' => {
                out.push(byte as char)
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
}

/// Returns `path` with the fields as its query string. Empty fields are left out.
pub fn link(path: &str, fields: &[(&str, &str)]) -> String {
    let mut out = path.to_owned();
    let mut between = '?';
    for (name, value) in fields {
        if value.is_empty() {
            continue;
        }
        out.push(between);
        out.push_str(name);
        out.push('=');
        quoted(value, &mut out);
        between = '&';
    }
    out
}

#[component]
pub fn choice(cx: &App, text: &str, href: &str, chosen: bool, title: Option<&str>) -> Html {
    html!(cx,
        a.<CHIP>.<CHIP_CHOSEN>[chosen].<CHIP_CHOICE>[!chosen].text-center
            href=(href)
            aria-current=[chosen.then_some("true")]
            aria-label=[title] { (text) }
    )
}

/// Renders the scroller again below the list.
#[component]
pub fn foot(cx: &App, scroller: Option<&Html>) -> Html {
    html!(cx,
        @if let Some(scroller) = &scroller {
            div class="flex justify-end px-4 py-2" { (scroller) }
        }
    )
}

/// Renders links to the first page and the next page, for those that are given.
pub fn scroller<'a>(
    cx: &'a App,
    newest: Option<String>,
    older: Option<String>,
) -> Option<Html<'a>> {
    if newest.is_none() && older.is_none() {
        return None;
    }

    Some(html!(cx,
        div class="flex gap-1" {
            @if let Some(newest) = &newest {
                @choice("newest", newest, false, None)
            }
            @if let Some(older) = &older {
                @choice(">", older, false, Some("older"))
            }
        }
    ))
}

/// Renders a form row with the period fields, the submit button and links to common periods.
///
/// `to` returns the URL of the list for a period, given its start and end.
#[component]
pub fn period_row(cx: &App, asked: &Period, to: &(dyn Fn(&str, &str) -> String + Sync)) -> Html {
    let hour = fmt::local_input(cx.now - 3600);
    let today = fmt::local_input(cx.now - cx.now.rem_euclid(86_400));
    let fields = [
        ("from", "from, EVE time", &asked.since),
        ("until", "until", &asked.until),
    ];

    html!(cx,
        div class="flex flex-wrap items-end gap-x-3 gap-y-2.5" {
            @for (name, title, value) in fields {
                label class="flex flex-col gap-1" {
                    span class=<LABEL> { (title) }
                    input class={ <FIELD> " flex-none scheme-dark" }
                        type="datetime-local"
                        name=(name)
                        value=(value);
                }
            }
            button class=<SUBMIT> type="submit" { "show" }
            div class="ml-auto flex flex-wrap gap-1" {
                @choice("last hour", &to(&hour, ""), false, None)
                @choice("today", &to(&today, ""), false, None)
                @choice("always", &to("", ""), asked.since.is_empty() && asked.until.is_empty(), None)
            }
        }
    )
}
