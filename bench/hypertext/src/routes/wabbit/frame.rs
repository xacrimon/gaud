//! The parts shared by all wabbit pages: the bar at the top, desktop alerts, and what keeps
//! an open page up to date.

use super::addresses;
use super::desktop::{Popups, Status};
use crate::components::{HEADING, Security};
use crate::data::{Role, System};
use crate::layout::{Column, Document};
use crate::prelude::*;
use shared::App;
pub use shared::routes::wabbit::frame::*;

/// Renders a document with the children below the bar.
#[component]
pub fn framed<'a, R: Renderable>(cx: &'a App, frame: &'a Frame, children: &R) -> impl Renderable {
    let admin = cx.viewer.as_ref().and_then(|viewer| viewer.wabbit_role) == Some(Role::Admin);

    maud! {
        Document cx=cx page_title=(&frame.title) full_width=true {
            Bar admin=admin current=(&frame.path) subscriptions=(&frame.subscriptions);
            @if frame.full_width {
                (children)
            } @else {
                Column { (children) }
            }
            Popups script_url=(cx.asset("wabbit.js"));
        }
    }
}

/// Renders the bar with links to the pages, followed by the status of desktop alerts.
#[component]
fn bar<'a>(admin: bool, current: &'a str, subscriptions: &'a [bool]) -> impl Renderable {
    maud! {
        header class="flex flex-wrap items-center gap-x-6 gap-y-1 border-b border-line px-4 py-2" {
            h2 class=(HEADING) { "wabbit" }
            nav class="flex flex-wrap gap-x-4 font-mono text-xs" {
                @for (name, href) in pages(admin) {
                    a class="text-ink-strong hover:text-accent aria-[current]:text-accent"
                        href=(href)
                        aria-current=[marked(current, href)] { (name) }
                }
            }
            Status subscriptions=subscriptions;
        }
    }
}

/// Renders a system with its security status and region.
///
/// The system and the region are links if `href` and `region_href` are given.
#[component]
pub fn system_name<'a>(
    system: &'a System,
    href: Option<&'a str>,
    region_href: Option<&'a str>,
) -> impl Renderable {
    maud! {
        @if let Some(status) = system.security {
            Security status=status; " "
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
#[component]
pub fn elsewhere<'a>(system_id: u64, more: &'a [(&'a str, String)]) -> impl Renderable {
    maud! {
        a class="ml-2 hover:text-accent" href=(addresses::on_map(system_id)) { "map" }
        a class="ml-2 hover:text-accent" href=(addresses::history_of(system_id)) { "history" }
        @for (text, href) in more {
            a class="ml-2 hover:text-accent" href=(href) { (text) }
        }
    }
}

/// Renders the children so that they are kept up to date by the stream at `link`.
///
/// We use `hx-swap="none"` since each partial in the stream has its own target.
#[component]
pub fn live<L: Renderable<AttributeValue>, R: Renderable>(
    link: &L,
    children: &R,
) -> impl Renderable {
    maud! { div hx-sse:connect=(link) hx-swap="none" { (children) } }
}

/// Renders a partial of a stream, which replaces the element with that id.
#[component]
pub fn piece<'a, R: Renderable>(id: &'a str, children: &R) -> impl Renderable {
    maud! { hx-partial hx-target={ "#" (id) } hx-swap="outerMorph" { (children) } }
}
