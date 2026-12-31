//! The parts shared by all wabbit pages: the bar at the top, desktop alerts, and what keeps
//! an open page up to date.

use super::{addresses, desktop};
use crate::components::{self, HEADING};
use crate::data::{Role, System};
use crate::{App, layout};
use gaud::{Html, LazyText, component, html};

const PAGES: [(&str, &str); 8] = [
    ("live map", addresses::MAP),
    ("history", addresses::HISTORY),
    ("alerts", addresses::ALERTS),
    ("rulesets", addresses::RULESETS),
    ("grids", addresses::GRIDS),
    ("local", addresses::LOCAL),
    ("sites", addresses::SITES),
    ("skynet clients", addresses::CLIENTS),
];
const ADMIN_PAGES: [(&str, &str); 2] =
    [("proxies", addresses::PROXIES), ("users", addresses::USERS)];

/// What the frame of a page needs to know about the request.
pub struct Frame {
    pub title: String,
    /// The path of the request.
    pub path: String,
    /// An entry for each ruleset the viewer subscribes to, which is true if they want sound.
    pub subscriptions: Vec<bool>,
    /// Leaves out the page column.
    pub full_width: bool,
}

impl Frame {
    pub fn new(title: impl Into<String>, path: impl Into<String>) -> Self {
        Frame {
            title: title.into(),
            path: path.into(),
            subscriptions: vec![false, true, false],
            full_width: false,
        }
    }
}

/// Renders a document with `content` below the bar.
#[component]
pub fn page(cx: &App, frame: &Frame, content: &Html) -> Html {
    html!(cx,
        @layout::document(&frame.title, true) {
            @bar(&frame.path, &frame.subscriptions)
            @if frame.full_width {
                (content)
            } @else {
                @layout::column(content)
            }
            @desktop::popups(cx.asset("wabbit.js"))
        }
    )
}

/// Renders the bar with links to the pages, followed by the status of desktop alerts.
#[component]
fn bar(cx: &App, current: &str, subscriptions: &[bool]) -> Html {
    let admin = cx.viewer.as_ref().and_then(|viewer| viewer.wabbit_role) == Some(Role::Admin);
    let pages = PAGES
        .iter()
        .chain(ADMIN_PAGES.iter().filter(move |_| admin));
    // The link is also marked as current on subpages.
    let marked = move |href: &str| {
        if current == href {
            Some("page")
        } else if current
            .strip_prefix(href)
            .is_some_and(|rest| rest.starts_with('/'))
        {
            Some("true")
        } else {
            None
        }
    };

    html!(cx,
        header class="flex flex-wrap items-center gap-x-6 gap-y-1 border-b border-line px-4 py-2" {
            h2 class=<HEADING> { "wabbit" }
            nav class="flex flex-wrap gap-x-4 font-mono text-xs" {
                @for (name, href) in pages.clone() {
                    a class="text-ink-strong hover:text-accent aria-[current]:text-accent"
                        href=(href)
                        aria-current=[marked(href)] { (name) }
                }
            }
            @desktop::status(subscriptions)
        }
    )
}

/// Renders a system with its security status and region.
///
/// The system and the region are links if `href` and `region_href` are given.
#[component]
pub fn system(cx: &App, system: &System, href: Option<&str>, region_href: Option<&str>) -> Html {
    html!(cx,
        @if let Some(status) = system.security {
            @components::security(status) " "
        }
        @if let Some(href) = href {
            a class="text-ink-strong hover:text-accent" href=(href) { (system.name) }
        } @else {
            (system.name)
        }
        @if let Some(region) = &system.region {
            " "
            @if let Some(href) = region_href {
                a class="text-ink-muted hover:text-accent" href=(href) { (region.name) }
            } @else {
                span class="text-ink-muted" { (region.name) }
            }
        }
    )
}

/// Renders links to a system on the map and in the map history, followed by those in `more`.
///
/// Each link in `more` is a text and a URL.
#[component]
pub fn elsewhere(cx: &App, system_id: u64, more: &[(&str, String)]) -> Html {
    html!(cx,
        a class="ml-2 hover:text-accent" href=(addresses::on_map(system_id)) { "map" }
        a class="ml-2 hover:text-accent" href=(addresses::history_of(system_id)) { "history" }
        @for (text, href) in more {
            a class="ml-2 hover:text-accent" href=(href) { (text) }
        }
    )
}

/// Renders `content` so that it is kept up to date by the stream at `link`.
///
/// We use `hx-swap="none"` since each partial in the stream has its own target.
#[component]
pub fn live(cx: &App, link: LazyText, content: &Html) -> Html {
    html!(cx, div hx-sse:connect=(link) hx-swap="none" { (content) })
}

/// Renders a partial of a stream, which replaces the element with that id.
#[component]
pub fn piece(cx: &App, id: &str, part: &Html) -> Html {
    html!(cx, hx-partial hx-target={ "#" (id) } hx-swap="outerMorph" { (part) })
}
