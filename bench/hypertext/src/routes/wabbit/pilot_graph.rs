//! The graph on a system's card on the live map, with its pilots over the last day.

use crate::fmt;
use crate::prelude::*;
pub use shared::routes::wabbit::pilot_graph::*;

/// Renders the graph. `counts` must cover the `SHOWN` before `now`, oldest first.
#[component]
pub fn pilot_graph<'a>(counts: &'a [Counted], now: i64) -> impl Renderable {
    let most = counts
        .iter()
        .map(|one| one.in_space.max(one.docked))
        .max()
        .unwrap_or(0);
    let most_shown = fmt::number(most.into());

    maud! {
        @if counts.len() < 2 {
            p class="mt-1.5 text-ink-muted" { "no graph yet" }
        } @else {
            div class="mt-1.5" {
                div class="flex gap-3 text-ink-muted" {
                    Key name="in space" colour="bg-in-space";
                    Key name="docked" colour="bg-docked";
                    span class="ml-auto" { "max " (most_shown) }
                }
                svg class="mt-1 block h-14 w-full border-b border-line-strong"
                    preserveAspectRatio="none"
                    viewBox={ "0 0 " (WIDTH as u32) " " (HEIGHT as u32) }
                    role="img"
                    aria-label={ "pilots over the last day, at most " (most_shown) } {
                    Line counts=counts count=(|one| one.docked) now=now most=most colour="stroke-docked";
                    Line counts=counts count=(|one| one.in_space) now=now most=most colour="stroke-in-space";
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
}

#[component]
fn line<'a>(
    counts: &'a [Counted],
    count: fn(&Counted) -> u32,
    now: i64,
    most: u32,
    colour: &'static str,
) -> impl Renderable {
    maud! {
        path.fill-none.(colour)
            d=(path(counts, count, now, most))
            stroke-width="1.5"
            stroke-linejoin="round"
            // The graph is stretched to the width of the card, but the stroke shouldn't be.
            vector-effect="non-scaling-stroke" {}
    }
}

#[component]
fn key(name: &'static str, colour: &'static str) -> impl Renderable {
    maud! {
        span class="flex items-center gap-1.5" {
            span."h-0.5 w-3".(colour) {}
            (name)
        }
    }
}
