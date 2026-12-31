//! The admin page for the proxies skynet may use and the lists they are fetched from.

use super::frame;
use super::{addresses, listing};
use crate::{App, components, fmt};
use gaud::{Html, component, html, text};
pub use shared::routes::wabbit::proxy_list::*;

pub fn show<'a>(cx: &'a App, data: &'a Proxies) -> Html<'a> {
    html!(cx, @frame::page(&data.frame) { @render(&data.added, &data.lists) })
}

pub fn proxy_refused<'a>(cx: &'a App, data: &'a Proxies) -> Html<'a> {
    html!(cx, @listed(&data.added, data.problem))
}

pub fn list_refused<'a>(cx: &'a App, data: &'a Proxies) -> Html<'a> {
    html!(cx, @lists_listed(&data.lists, data.problem))
}

#[component]
fn render(cx: &App, added: &[Added], lists: &[ProxyList]) -> Html {
    html!(cx,
        @components::section_head("proxies") { @components::note { "skynet tries these first" } }
        @listing::add_form(&listing::AddForm {
            post: addresses::PROXIES,
            target: "skynet-proxies",
            name: "url",
            title: "socks5 proxy",
            placeholder: "socks5://user:password@host:1080",
            max_length: MAX_PROXY,
            submit: "add",
            on_failure: "Could not add that proxy.",
            problems: &[422],
        })
        @listed(added, None)
        @components::section_head("proxy lists") { @components::note { "fetched every hour" } }
        @listing::add_form(&listing::AddForm {
            post: addresses::PROXY_LISTS,
            target: "skynet-proxy-lists",
            name: "url",
            title: "link to a list",
            placeholder: "https://.../socks5.txt",
            max_length: MAX_URL,
            submit: "add",
            on_failure: "Could not add that list.",
            problems: &[422],
        })
        @lists_listed(lists, None)
    )
}

/// Renders the manually added proxies. `problem` is the reason one couldn't be added.
#[component]
fn listed(cx: &App, added: &[Added], problem: Option<&str>) -> Html {
    html!(cx,
        div id="skynet-proxies" {
            @listing::problem(problem)
            @if added.is_empty() {
                @components::empty("No proxies yet.")
            } @else {
                @listing::table_of(&["proxy", "added", ""]) {
                    @for one in added { @row(one) }
                }
            }
        }
    )
}

#[component]
fn row(cx: &App, one: &Added) -> Html {
    html!(cx,
        @listing::row {
            @listing::name { (one.shown) }
            @listing::cell { (fmt::timestamp(one.added_at)) " by " (one.added_by) }
            @listing::last {
                @listing::action(
                    "remove",
                    text!(<addresses::PROXIES> "/" (one.id) "/remove"),
                    "skynet-proxies",
                    Some(text!("Remove the proxy " (one.shown) "?")),
                )
            }
        }
    )
}

/// Renders the proxy lists. `problem` is the reason one couldn't be added.
#[component]
fn lists_listed(cx: &App, lists: &[ProxyList], problem: Option<&str>) -> Html {
    html!(cx,
        div id="skynet-proxy-lists" {
            @listing::problem(problem)
            @if lists.is_empty() {
                @components::empty("No lists yet.")
            } @else {
                @listing::table_of(&["list", "proxies", "fetched", ""]) {
                    @for one in lists { @list_row(one) }
                }
            }
        }
    )
}

#[component]
fn list_row(cx: &App, one: &ProxyList) -> Html {
    html!(cx,
        @listing::row {
            @listing::name {
                (one.url)
                span class="block text-ink-muted" {
                    "added " (fmt::timestamp(one.added_at)) " by " (one.added_by)
                }
                @if let Some(error) = &one.error {
                    span class="block text-loss" { "last try failed: " (error) }
                }
            }
            @listing::cell { (fmt::number(one.size)) }
            @listing::cell {
                @if let Some(fetched_at) = one.fetched_at {
                    (fmt::timestamp(fetched_at))
                } @else {
                    "never"
                }
            }
            @listing::last {
                @listing::action(
                    "remove",
                    text!(<addresses::PROXY_LISTS> "/" (one.id) "/remove"),
                    "skynet-proxy-lists",
                    Some(text!("Remove " (one.url) " and all proxies from it?")),
                )
            }
        }
    )
}
