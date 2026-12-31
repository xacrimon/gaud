//! The graph on a system's card on the live map, with its pilots over the last day.

use crate::fmt::Number;
use maud::{ToHtml, html_lazy};
pub use shared::routes::wabbit::pilot_graph::*;

/// Renders the graph. `counts` must cover the `SHOWN` before `now`, oldest first.
pub fn render(counts: &[Counted], now: i64) -> impl ToHtml {
    html_lazy! {
        @if counts.len() < 2 {
            p class="mt-1.5 text-ink-muted" { "no graph yet" }
        } @else {
            (graph(counts, now))
        }
    }
}

fn graph(counts: &[Counted], now: i64) -> impl ToHtml {
    let most = counts
        .iter()
        .map(|one| one.in_space.max(one.docked))
        .max()
        .unwrap_or(0);

    html_lazy! {
        div class="mt-1.5" {
            div class="flex gap-3 text-ink-muted" {
                (key("in space", "bg-in-space"))
                (key("docked", "bg-docked"))
                span class="ml-auto" { "max " (Number(most.into())) }
            }
            svg class="mt-1 block h-14 w-full border-b border-line-strong"
                preserveAspectRatio="none"
                viewBox={ "0 0 " (WIDTH) " " (HEIGHT) }
                role="img"
                aria-label={ "pilots over the last day, at most " (Number(most.into())) } {
                (line(&path(counts, |one| one.docked, now, most), "stroke-docked"))
                (line(&path(counts, |one| one.in_space, now, most), "stroke-in-space"))
            }
            div class="flex justify-between text-ink-muted" {
                span { "24h ago" }
                @if !counts.iter().all(|one| one.exact) {
                    span { "partly averages" }
                }
                span { "now" }
            }
        }
    }
}

fn line(path: &str, colour: &str) -> impl ToHtml {
    html_lazy! {
        path.fill-none.(colour)
            d=(path)
            stroke-width="1.5"
            stroke-linejoin="round"
            // The graph is stretched to the width of the card, but the stroke shouldn't be.
            vector-effect="non-scaling-stroke" {}
    }
}

fn key(name: &str, colour: &str) -> impl ToHtml {
    html_lazy! {
        span class="flex items-center gap-1.5" {
            span class={ "h-0.5 w-3 " (colour) } {}
            (name)
        }
    }
}
