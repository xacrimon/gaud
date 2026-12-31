//! The graph on a system's card on the live map, with its pilots over the last day.

use crate::App;
use crate::fmt;
use gaud::{Html, component, html};
use std::fmt::Write;

/// How far back the graph goes, in seconds.
pub const SHOWN: i64 = 86_400;

const WIDTH: f64 = 260.0;
const HEIGHT: f64 = 56.0;
// Counts further apart than this aren't connected by a line.
const GAP: i64 = 600;

/// The pilots in a system at one count.
pub struct Counted {
    pub at: i64,
    pub in_space: u32,
    pub docked: u32,
    /// False if either number is an estimate.
    pub exact: bool,
}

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

fn path(counts: &[Counted], count: fn(&Counted) -> u32, now: i64, most: u32) -> String {
    let mut steps = String::new();
    let mut before: Option<i64> = None;

    for one in counts {
        let x = WIDTH * (1.0 - (now - one.at) as f64 / SHOWN as f64);
        // We leave some space at the top and bottom so that the stroke isn't cut off.
        let y = HEIGHT - 1.0 - (HEIGHT - 2.0) * f64::from(count(one)) / f64::from(most.max(1));
        let joined = before.is_some_and(|before| one.at - before <= GAP);
        write!(steps, "{}{x:.1} {y:.1}", if joined { 'L' } else { 'M' }).unwrap();
        before = Some(one.at);
    }

    steps
}
