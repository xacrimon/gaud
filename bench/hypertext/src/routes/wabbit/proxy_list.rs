//! The admin page for the proxies skynet may use and the lists they are fetched from.

use super::addresses;
use super::frame::Framed;
use super::listing::{Action, AddForm, Cell, Last, Name, Problem, Row, Table};
use crate::components::{Empty, Note, SectionHead};
use crate::fmt;
use crate::prelude::*;
use shared::App;
pub use shared::routes::wabbit::proxy_list::*;

pub fn show(cx: &App, data: &Proxies) -> impl Renderable {
    maud! {
        Framed cx=cx frame=(&data.frame) {
            SectionHead heading="proxies" { Note { "skynet tries these first" } }
            AddForm post=(addresses::PROXIES)
                target="skynet-proxies"
                name="url"
                title="socks5 proxy"
                placeholder="socks5://user:password@host:1080"
                max_length=MAX_PROXY
                submit="add"
                on_failure="Could not add that proxy."
                problems=(&[422]);
            AddedProxies added=(&data.added) problem=(None);
            SectionHead heading="proxy lists" { Note { "fetched every hour" } }
            AddForm post=(addresses::PROXY_LISTS)
                target="skynet-proxy-lists"
                name="url"
                title="link to a list"
                placeholder="https://.../socks5.txt"
                max_length=MAX_URL
                submit="add"
                on_failure="Could not add that list."
                problems=(&[422]);
            ProxyLists lists=(&data.lists) problem=(None);
        }
    }
}

pub fn proxy_refused(data: &Proxies) -> impl Renderable {
    maud! { AddedProxies added=(&data.added) problem=(data.problem); }
}

pub fn list_refused(data: &Proxies) -> impl Renderable {
    maud! { ProxyLists lists=(&data.lists) problem=(data.problem); }
}

/// Renders the manually added proxies. `problem` is the reason one couldn't be added.
#[component]
fn added_proxies<'a>(added: &'a [Added], problem: Option<&'a str>) -> impl Renderable {
    maud! {
        div id="skynet-proxies" {
            Problem why=problem;
            @if added.is_empty() {
                Empty message="No proxies yet.";
            } @else {
                Table headings=(&["proxy", "added", ""]) {
                    @for one in added { ProxyRow one=one; }
                }
            }
        }
    }
}

#[component]
fn proxy_row<'a>(one: &'a Added) -> impl Renderable {
    maud! {
        Row {
            Name { (one.shown) }
            Cell { (fmt::timestamp(one.added_at)) " by " (one.added_by) }
            Last {
                Action name="remove"
                    post=(attribute! { (addresses::PROXIES) "/" (one.id) "/remove" })
                    target="skynet-proxies"
                    confirm=(Some(attribute! { "Remove the proxy " (one.shown) "?" }));
            }
        }
    }
}

/// Renders the proxy lists. `problem` is the reason one couldn't be added.
#[component]
fn proxy_lists<'a>(lists: &'a [ProxyList], problem: Option<&'a str>) -> impl Renderable {
    maud! {
        div id="skynet-proxy-lists" {
            Problem why=problem;
            @if lists.is_empty() {
                Empty message="No lists yet.";
            } @else {
                Table headings=(&["list", "proxies", "fetched", ""]) {
                    @for one in lists { ListRow one=one; }
                }
            }
        }
    }
}

#[component]
fn list_row<'a>(one: &'a ProxyList) -> impl Renderable {
    maud! {
        Row {
            Name {
                (one.url)
                span class="block text-ink-muted" {
                    "added " (fmt::timestamp(one.added_at)) " by " (one.added_by)
                }
                @if let Some(error) = &one.error {
                    span class="block text-loss" { "last try failed: " (error) }
                }
            }
            Cell { (fmt::number(one.size)) }
            Cell {
                @if let Some(fetched_at) = one.fetched_at {
                    (fmt::timestamp(fetched_at))
                } @else {
                    "never"
                }
            }
            Last {
                Action name="remove"
                    post=(attribute! { (addresses::PROXY_LISTS) "/" (one.id) "/remove" })
                    target="skynet-proxy-lists"
                    confirm=(Some(attribute! { "Remove " (one.url) " and all proxies from it?" }));
            }
        }
    }
}
