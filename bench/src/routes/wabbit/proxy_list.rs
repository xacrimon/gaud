//! The admin page for the proxies skynet may use and the lists they are fetched from.

use super::frame::{self, Frame};
use super::{addresses, listing};
use crate::data::{NOW, Rng, Universe};
use crate::{App, Page, Who, components, fmt};
use gaud::{Html, component, html};

const MAX_PROXY: u32 = 500;
const MAX_URL: u32 = 2000;

/// A proxy added by an admin.
struct Added {
    id: u64,
    /// The proxy without its password.
    shown: String,
    /// The name of the admin's character.
    added_by: String,
    added_at: i64,
}

struct ProxyList {
    id: u64,
    url: String,
    added_by: String,
    added_at: i64,
    /// The number of proxies at the last successful fetch.
    size: u64,
    /// `None` until the first successful fetch.
    fetched_at: Option<i64>,
    /// Why the last fetch failed.
    error: Option<String>,
}

pub struct Proxies {
    frame: Frame,
    added: Vec<Added>,
    lists: Vec<ProxyList>,
    /// The reason a proxy or a list couldn't be added.
    problem: Option<&'static str>,
}

fn show<'a>(cx: &'a App, data: &'a Proxies) -> Html<'a> {
    html!(cx, @frame::page(&data.frame) { @render(&data.added, &data.lists) })
}

fn proxy_refused<'a>(cx: &'a App, data: &'a Proxies) -> Html<'a> {
    html!(cx, @listed(&data.added, data.problem))
}

fn list_refused<'a>(cx: &'a App, data: &'a Proxies) -> Html<'a> {
    html!(cx, @lists_listed(&data.lists, data.problem))
}

#[component]
fn render(cx: &App, added: &[Added], lists: &[ProxyList]) -> Html {
    html!(cx,
        @components::section_head("proxies", Some("skynet tries these first"), None)
        @listing::add_form(&listing::AddForm {
            post: addresses::PROXIES,
            target: "#skynet-proxies",
            name: "url",
            title: "socks5 proxy",
            placeholder: "socks5://user:password@host:1080",
            max_length: MAX_PROXY,
            submit: "add",
            on_failure: "Could not add that proxy.",
            problems: &[422],
        })
        @listed(added, None)
        @components::section_head("proxy lists", Some("fetched every hour"), None)
        @listing::add_form(&listing::AddForm {
            post: addresses::PROXY_LISTS,
            target: "#skynet-proxy-lists",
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
        @listing::row(
            &html!(cx, (one.shown)),
            &[html!(cx, (fmt::timestamp(one.added_at)) " by " (one.added_by))],
            Some(&html!(cx,
                @listing::action(
                    "remove",
                    &format!("{}/{}/remove", addresses::PROXIES, one.id),
                    "#skynet-proxies",
                    Some(&format!("Remove the proxy {}?", one.shown)),
                )
            )),
        )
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
        @listing::row(
            &html!(cx,
                (one.url)
                span class="block text-ink-muted" {
                    "added " (fmt::timestamp(one.added_at)) " by " (one.added_by)
                }
                @if let Some(error) = &one.error {
                    span class="block text-loss" { "last try failed: " (error) }
                }
            ),
            &[
                html!(cx, (fmt::number(one.size))),
                html!(cx,
                    @if let Some(fetched_at) = one.fetched_at {
                        (fmt::timestamp(fetched_at))
                    } @else {
                        "never"
                    }
                ),
            ],
            Some(&html!(cx,
                @listing::action(
                    "remove",
                    &format!("{}/{}/remove", addresses::PROXY_LISTS, one.id),
                    "#skynet-proxy-lists",
                    Some(&format!("Remove {} and all proxies from it?", one.url)),
                )
            )),
        )
    )
}

const LISTS: [&str; 5] = [
    "https://lists.example/proxies/socks5.txt",
    "https://raw.example/some-user/proxy-list/main/socks5.txt",
    "https://proxy.example/api/v2/export?protocol=socks5&anonymity=elite&format=text",
    "http://free.example/socks5_checked.txt",
    "https://cdn.example/lists/2026/socks5-all.txt?sort=speed&country=<any>",
];
const ERRORS: [&str; 3] = [
    "the server answered with 503 Service Unavailable",
    "timed out after 30 seconds",
    "the response is not a list of proxies: \"<!DOCTYPE html>\"",
];

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let admins = [41, 58, 75].map(|at: usize| universe.pilots[at].character.name.as_str());
    let proxies = |seed, count: u64, lists: usize, problem| {
        let rng = &mut Rng::new(seed);
        let added = (0..count)
            .map(|at| {
                let host = match at % 4 {
                    0 => format!(
                        "proxy-{}.example:{}",
                        rng.range(1, 90),
                        rng.range(1024, 9999)
                    ),
                    _ => format!(
                        "10.{}.{}.{}:1080",
                        rng.range(0, 255),
                        rng.range(0, 255),
                        rng.range(1, 254)
                    ),
                };
                Added {
                    id: 12 + at * 3,
                    shown: if at % 3 == 0 {
                        format!("user{}@{host}", rng.range(1, 400))
                    } else {
                        host
                    },
                    added_by: (*rng.pick(&admins)).to_owned(),
                    added_at: NOW - rng.range(3_600, 200 * 86_400) as i64,
                }
            })
            .collect();
        let lists = LISTS[..lists]
            .iter()
            .enumerate()
            .map(|(at, url)| ProxyList {
                id: 2 + at as u64,
                url: (*url).to_owned(),
                added_by: (*rng.pick(&admins)).to_owned(),
                added_at: NOW - rng.range(86_400, 200 * 86_400) as i64,
                size: if at == 3 { 0 } else { rng.range(40, 9_000) },
                fetched_at: (at != 3).then(|| NOW - rng.range(60, 3_600) as i64),
                error: (at % 2 == 1).then(|| (*rng.pick(&ERRORS)).to_owned()),
            })
            .collect();
        Proxies {
            frame: Frame::new("Proxies", addresses::PROXIES),
            added,
            lists,
            problem,
        }
    };

    let route = "/wabbit/proxies";
    pages.push(Page::new(
        "wabbit_proxies",
        route,
        Who::Admin,
        proxies(270, 14, 5, None),
        show,
    ));
    pages.push(Page::new(
        "wabbit_proxies_none",
        route,
        Who::Admin,
        proxies(271, 0, 0, None),
        show,
    ));
    pages.push(Page::new(
        "wabbit_proxies_not_a_proxy",
        "POST /wabbit/proxies",
        Who::Admin,
        proxies(
            272,
            6,
            0,
            Some("That is not a SOCKS5 proxy. Use socks5://user:password@host:port or host:port."),
        ),
        proxy_refused,
    ));
    pages.push(Page::new(
        "wabbit_proxy_lists_already_added",
        "POST /wabbit/proxies/lists",
        Who::Admin,
        proxies(273, 0, 4, Some("That list has already been added.")),
        list_refused,
    ));
}
