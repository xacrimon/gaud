//! The document shell around every page.

use crate::components::{AllianceLink, CorporationLink, Icon, IconImage};
use crate::data::Viewer;
use crate::fmt;
use crate::prelude::*;
use shared::App;

/// Renders a full HTML document, with the content in the page column unless
/// `full_width` is set.
#[component]
pub fn document<'a, R: Renderable>(
    cx: &'a App,
    page_title: &'a str,
    full_width: bool,
    children: &R,
) -> impl Renderable {
    maud! {
        !DOCTYPE
        html lang="en" {
            head {
                meta charset="UTF-8";
                meta name="viewport" content="width=device-width, initial-scale=1.0";
                link rel="stylesheet" href=(cx.asset("index.css"));
                // We don't swap in error responses since they are full documents or come from
                // the proxy. Requests time out after 15 seconds.
                meta name="htmx-config"
                    content=r#"{"noSwap":[204,304,"4xx","5xx"],"defaultTimeout":15000}"#;
                script type="module" src=(cx.asset("site.js")) {}
                @if cx.debug {
                    script type="module" src=(cx.asset("autoreload.js")) {}
                }
                title { (page_title) " | etel" }
            }
            body class="flex min-h-screen flex-col" {
                Header cx=cx;
                // Going back and forward only swaps this element, so the header is left as it is.
                main class="flex flex-1 flex-col" hx-history-elt {
                    @if full_width {
                        (children)
                    } @else {
                        Column { (children) }
                    }
                }
                Footer version=(cx.version);
            }
        }
    }
}

#[component]
pub fn column<R: Renderable>(children: &R) -> impl Renderable {
    maud! { div class="page-column flex-1 border-x border-line" { (children) } }
}

#[component]
fn header<'a>(cx: &'a App) -> impl Renderable {
    maud! {
        header class="flex flex-wrap items-center gap-x-6 gap-y-2 border-b border-line bg-surface \
                      px-4 py-1.5 [anchor-name:--header] md:grid md:header-columns" {
            div class="flex items-center gap-6" {
                a class="font-mono text-[17px] font-semibold text-accent" href="/" { "etel_" }
                // Neither of these pages exists yet, so both link to the home page.
                nav class="flex gap-4" {
                    a class="text-ink-strong hover:text-accent" href="/" { "Explore" }
                    a class="text-ink-strong hover:text-accent" href="/" { "Tracker" }
                }
            }
            // This isn't a form since there's no search page to submit to. htmx sends the value.
            div class="group relative w-full max-w-xl flex-[1_1_20rem]" {
                label class="flex h-[30px] items-baseline gap-2 border border-line-strong bg-bg px-2.5 \
                             leading-[28px] focus-within:border-accent" {
                    span class="font-mono text-[13px] font-medium text-ink-muted" { "find" }
                    input class="min-w-0 flex-1 bg-transparent font-mono text-[13px] text-ink-strong \
                                 placeholder:text-ink-muted focus:outline-none"
                        id="nav-search"
                        type="search"
                        name="q"
                        placeholder="pilot, corporation, alliance, ship, system, id"
                        autocomplete="off"
                        hx-get="/_/search/results"
                        hx-trigger="input changed delay:250ms, search"
                        hx-target="#nav-search-results"
                        // A new query aborts the previous request if it's still running.
                        hx-sync="this:replace";
                    span class="self-center border border-line-strong px-1.5 font-mono text-[11px] \
                                leading-normal text-ink-muted"
                        aria-hidden="true" { "/" }
                }
                // Only visible while the search box has focus.
                div class="absolute left-0 right-0 top-full z-50 hidden group-focus-within:block"
                    id="nav-search-results" {}
            }
            div class="ml-auto flex items-center gap-4 font-mono text-xs md:justify-self-end" {
                span class="text-ink-muted" { "alpha preview" }
                @if let Some(viewer) = &cx.viewer {
                    Account viewer=viewer;
                } @else if cx.login {
                    a class="text-accent hover:text-accent-strong" href="/login" { "log in" }
                }
                // EVE time. This is the initial value, which the script then keeps up to date.
                time class="text-ink-strong" id="eve-clock" { (fmt::clock(cx.now)) " UTC" }
            }
        }
    }
}

const MENU_ITEM: &str =
    "block w-full px-3 py-2 text-ink-strong hover:bg-surface-alt hover:text-accent";

#[component]
fn account<'a>(viewer: &'a Viewer) -> impl Renderable {
    maud! {
        // The browser closes a popover on Escape or a click outside of it, so this needs no
        // script. It's placed below the header and aligned with the right edge of the button.
        button class="group flex items-center gap-2 text-ink-strong [anchor-name:--account]"
            type="button"
            popovertarget="account-menu" {
            IconImage icon=(Icon::character(viewer.character_id)) px=20;
            (viewer.name)
            svg class="text-ink-muted group-hover:text-accent"
                width=14
                height=14
                viewBox="0 0 14 14"
                aria-hidden="true" {
                path d="M1 3h12M1 7h12M1 11h12" stroke="currentColor" stroke-width="1.5" {}
            }
        }
        div class="m-0 min-w-45 max-w-80 border border-line-strong bg-surface p-0 font-mono \
                   text-xs [inset:auto] [top:anchor(--header_bottom)] \
                   [right:anchor(--account_right)]"
            id="account-menu"
            popover {
            Card viewer=viewer;
            div class="border-t border-line" {
                @if viewer.wabbit_role.is_some() {
                    a class=(MENU_ITEM) href="/wabbit" { "wabbit" }
                }
                a class=(MENU_ITEM) href="/preferences" { "preferences" }
                form method="post" action="/logout" {
                    button class={ (MENU_ITEM) " text-left" } type="submit" { "log out" }
                }
            }
        }
        span class="h-4.5 w-px bg-line-strong" {}
    }
}

/// Renders the viewer's portrait, name, corporation and alliance, with links to their pages.
#[component]
fn card<'a>(viewer: &'a Viewer) -> impl Renderable {
    let id = viewer.character_id;
    maud! {
        div class="flex items-center gap-3 p-3" {
            a href={ "/character/" (id) } { IconImage icon=(Icon::character(id)) px=64; }
            div class="flex min-w-0 flex-col gap-1.5" {
                a class="truncate text-[13px] font-semibold text-ink-strong hover:text-accent"
                    href={ "/character/" (id) } { (viewer.name) }
                @if let Some(corporation) = &viewer.corporation {
                    CorporationLink corporation=corporation;
                }
                @if let Some(alliance) = &viewer.alliance {
                    AllianceLink alliance=alliance;
                }
            }
        }
    }
}

#[component]
fn footer(version: &'static str) -> impl Renderable {
    maud! {
        footer class="flex justify-between border-t border-line px-4 py-2 font-mono text-xs text-ink-muted" {
            span { "etel" }
            span { (version) }
        }
    }
}
