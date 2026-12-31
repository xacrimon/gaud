//! The graph on a system's card on the live map, with its pilots over the last day.

use crate::App;
use crate::fmt;
use gaud::{Html, component, html};
pub use shared::routes::wabbit::pilot_graph::*;

/// Renders the graph. `counts` must cover the `SHOWN` before `now`, oldest first.
#[component]
pub fn render(cx: &App, counts: &[Counted], now: i64) -> Html {
    if counts.len() < 2 {
        return html!(cx, p class="mt-1.5 text-ink-muted" { "no graph yet" });
    }

    let most = counts
        .iter()
        .map(|one| one.in_space.max(one.docked))
        .max()
        .unwrap_or(0);
    let most_shown = fmt::number(most.into());

    html!(cx,
        div class="mt-1.5" {
            div class="flex gap-3 text-ink-muted" {
                @key("in space", "bg-in-space")
                @key("docked", "bg-docked")
                span class="ml-auto" { "max " (most_shown) }
            }
            svg class="mt-1 block h-14 w-full border-b border-line-strong"
                preserveAspectRatio="none"
                viewBox={ "0 0 " (WIDTH) " " (HEIGHT) }
                role="img"
                aria-label={ "pilots over the last day, at most " (most_shown) } {
                @line(counts, |one| one.docked, now, most, "stroke-docked")
                @line(counts, |one| one.in_space, now, most, "stroke-in-space")
            }
            div class="flex justify-between text-ink-muted" {
                span { "24h ago" }
                @if !counts.iter().all(|one| one.exact) {
                    span { "partly averages" }
                }
                span { "now" }
            }
        }
    )
}

#[component]
fn line(
    cx: &App,
    counts: &[Counted],
    count: fn(&Counted) -> u32,
    now: i64,
    most: u32,
    colour: &str,
) -> Html {
    html!(cx,
        path.fill-none.(colour)
            d=(path(counts, count, now, most))
            stroke-width="1.5"
            stroke-linejoin="round"
            // The graph is stretched to the width of the card, but the stroke shouldn't be.
            vector-effect="non-scaling-stroke" {}
    )
}

#[component]
fn key(cx: &App, name: &str, colour: &str) -> Html {
    html!(cx,
        span class="flex items-center gap-1.5" {
            span."h-0.5 w-3".(colour) {}
            (name)
        }
    )
}
