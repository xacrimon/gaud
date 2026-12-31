//! The admin page for the proxies skynet may use and the lists they are fetched from.

use super::{addresses, frame, listing};
use crate::components;
use crate::fmt::{Number, Timestamp};
use maud::{ToHtml, html_lazy};
use shared::App;
pub use shared::routes::wabbit::proxy_list::*;

pub fn show(app: &App, data: &Proxies) -> impl ToHtml {
    frame::page(
        app,
        &data.frame,
        html_lazy! {
            (components::section_head("proxies", components::note("skynet tries these first")))
            (listing::add_form(&listing::AddForm {
                post: addresses::PROXIES,
                target: "skynet-proxies",
                name: "url",
                title: "socks5 proxy",
                placeholder: "socks5://user:password@host:1080",
                max_length: MAX_PROXY,
                submit: "add",
                on_failure: "Could not add that proxy.",
                problems: &[422],
            }))
            (listed(&data.added, None))
            (components::section_head("proxy lists", components::note("fetched every hour")))
            (listing::add_form(&listing::AddForm {
                post: addresses::PROXY_LISTS,
                target: "skynet-proxy-lists",
                name: "url",
                title: "link to a list",
                placeholder: "https://.../socks5.txt",
                max_length: MAX_URL,
                submit: "add",
                on_failure: "Could not add that list.",
                problems: &[422],
            }))
            (lists_listed(&data.lists, None))
        },
    )
}

pub fn proxy_refused(data: &Proxies) -> impl ToHtml {
    listed(&data.added, data.problem)
}

pub fn list_refused(data: &Proxies) -> impl ToHtml {
    lists_listed(&data.lists, data.problem)
}

/// Renders the manually added proxies. `problem` is the reason one couldn't be added.
fn listed(added: &[Added], problem: Option<&str>) -> impl ToHtml {
    html_lazy! {
        div id="skynet-proxies" {
            (listing::problem(problem))
            @if added.is_empty() {
                (components::empty("No proxies yet."))
            } @else {
                (listing::table_of(&["proxy", "added", ""], html_lazy! {
                    @for one in added { (row(one)) }
                }))
            }
        }
    }
}

fn row(one: &Added) -> impl ToHtml {
    listing::row(html_lazy! {
        (listing::name(&one.shown))
        (listing::cell(html_lazy! { (Timestamp(one.added_at)) " by " (one.added_by) }))
        (listing::last(listing::action(
            "remove",
            format_args!("{}/{}/remove", addresses::PROXIES, one.id),
            "skynet-proxies",
            Some(format_args!("Remove the proxy {}?", one.shown)),
        )))
    })
}

/// Renders the proxy lists. `problem` is the reason one couldn't be added.
fn lists_listed(lists: &[ProxyList], problem: Option<&str>) -> impl ToHtml {
    html_lazy! {
        div id="skynet-proxy-lists" {
            (listing::problem(problem))
            @if lists.is_empty() {
                (components::empty("No lists yet."))
            } @else {
                (listing::table_of(&["list", "proxies", "fetched", ""], html_lazy! {
                    @for one in lists { (list_row(one)) }
                }))
            }
        }
    }
}

fn list_row(one: &ProxyList) -> impl ToHtml {
    listing::row(html_lazy! {
        (listing::name(html_lazy! {
            (one.url)
            span class="block text-ink-muted" {
                "added " (Timestamp(one.added_at)) " by " (one.added_by)
            }
            @if let Some(error) = &one.error {
                span class="block text-loss" { "last try failed: " (error) }
            }
        }))
        (listing::cell(Number(one.size)))
        (listing::cell(html_lazy! {
            @match one.fetched_at {
                Some(fetched_at) => (Timestamp(fetched_at)),
                None => "never",
            }
        }))
        (listing::last(listing::action(
            "remove",
            format_args!("{}/{}/remove", addresses::PROXY_LISTS, one.id),
            "skynet-proxy-lists",
            Some(format_args!("Remove {} and all proxies from it?", one.url)),
        )))
    })
}
