//! The parts shared by all wabbit pages: the bar at the top, desktop alerts, and what keeps
//! an open page up to date.

use super::{addresses, desktop};
use crate::components::{self, HEADING};
use crate::layout;
use maud::{ToHtml, html_lazy};
use shared::App;
use shared::data::{Role, System};
pub use shared::routes::wabbit::frame::*;

/// Renders a document with `content` below the bar.
pub fn page(app: &App, frame: &Frame, content: impl ToHtml) -> impl ToHtml {
    let role = app.viewer.as_ref().and_then(|viewer| viewer.wabbit_role);

    layout::document(
        app,
        &frame.title,
        true,
        html_lazy! {
            (bar(&frame.path, role == Some(Role::Admin), &frame.subscriptions))
            @if frame.full_width { (content) } @else { (layout::column(&content)) }
            (desktop::popups(app.asset("wabbit.js")))
        },
    )
}

/// Renders the bar with links to the pages, followed by the status of desktop alerts.
fn bar(current: &str, admin: bool, subscriptions: &[bool]) -> impl ToHtml {
    html_lazy! {
        header class="flex flex-wrap items-center gap-x-6 gap-y-1 border-b border-line px-4 py-2" {
            h2 class=(HEADING) { "wabbit" }
            nav class="flex flex-wrap gap-x-4 font-mono text-xs" {
                @for (name, href) in pages(admin) {
                    a class="text-ink-strong hover:text-accent aria-[current]:text-accent"
                        href=(href)
                        aria-current=[marked(current, href)] { (name) }
                }
            }
            (desktop::status(subscriptions))
        }
    }
}

/// Renders a system with its security status and region.
///
/// The system and the region are links if `href` and `region_href` are given.
pub fn system(system: &System, href: Option<&str>, region_href: Option<&str>) -> impl ToHtml {
    html_lazy! {
        @if let Some(status) = system.security {
            (components::security(status)) " "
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
    }
}

/// Renders links to a system on the map and in the map history, followed by those in `more`.
///
/// Each link in `more` is a text and a URL.
pub fn elsewhere(system_id: u64, more: &[(&str, String)]) -> impl ToHtml {
    html_lazy! {
        a class="ml-2 hover:text-accent" href=(addresses::on_map(system_id)) { "map" }
        a class="ml-2 hover:text-accent" href=(addresses::history_of(system_id)) { "history" }
        @for (text, href) in more {
            a class="ml-2 hover:text-accent" href=(href) { (text) }
        }
    }
}

/// Renders `content` so that it is kept up to date by the stream at `link`.
///
/// We use `hx-swap="none"` since each partial in the stream has its own target.
pub fn live(link: impl ToHtml, content: impl ToHtml) -> impl ToHtml {
    html_lazy! {
        div hx-sse:connect=(link) hx-swap="none" { (content) }
    }
}

/// Renders a partial of a stream, which replaces the element with that id.
pub fn piece(id: &str, part: impl ToHtml) -> impl ToHtml {
    html_lazy! {
        hx-partial hx-target={ "#" (id) } hx-swap="outerMorph" { (part) }
    }
}
