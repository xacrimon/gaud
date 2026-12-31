//! The live map page, which has the search box, legend, list and card around the map itself.
//!
//! `live_map.js` draws the map. The page passes it a config with the URLs, the fields of each
//! layer in the stream, and which rows of a layer each row of the legend applies to.

use super::addresses;
use super::frame::{Frame, Framed};
use super::marks::{Band, CynoField, CynoGenerator, Interference};
use super::pilot_graph::PilotGraph;
use crate::components::LABEL;
use crate::fmt;
use crate::prelude::*;
use shared::App;
pub use shared::routes::wabbit::map_view::*;

const PANEL: &str = "border border-line-strong bg-surface/90 font-mono text-xs";

pub fn map_page(cx: &App, frame: &Frame) -> impl Renderable {
    maud! { Framed cx=cx frame=frame { LiveMap script_url=(cx.asset("live_map.js")); } }
}

/// Renders the part of a system's card with local and the graph of pilots over the last day.
pub fn system_on_map(cx: &App, found: &OnMap) -> impl Renderable {
    maud! {
        @if let Some(local) = &found.local {
            InLocal system_id=(found.system_id) local=local;
        }
        PilotGraph counts=(&found.counts) now=(cx.now);
    }
}

/// Renders how many pilots are in local, or when the system was last watched if it isn't
/// right now, for the card of a system.
#[component]
fn in_local<'a>(system_id: u64, local: &'a Local) -> impl Renderable {
    let href = addresses::local(system_id);

    maud! {
        @match local {
            Local::Live(count) => p {
                a class="text-ink-strong hover:text-accent" href=(href) {
                    (fmt::number(*count)) " in local"
                }
            }
            Local::LastWatched(at) => p {
                a class="text-ink-strong hover:text-accent" href=(href) { "local" }
                span class="text-ink-muted" { ", last seen " (fmt::timestamp(*at)) }
            }
        }
    }
}

/// Renders the page. The script at `script_url` draws the map and fills the empty elements.
#[component]
fn live_map(script_url: &'static str) -> impl Renderable {
    maud! {
        section class="relative min-h-128 flex-1 overflow-hidden" id="live-map" data-config=(CONFIG) {
            canvas class="absolute inset-0 size-full cursor-grab touch-none active:cursor-grabbing"
                data-stars {}
            // The names are drawn on a separate canvas on top of the map.
            canvas class="pointer-events-none absolute inset-0 size-full" data-names {}
            Card;
            div class="pointer-events-none absolute inset-y-3 left-3 flex w-64 flex-col items-start \
                       gap-3 *:pointer-events-auto" {
                Finder;
                Legend;
                Measures;
                LitFields;
            }
            p class={ (PANEL) " absolute top-1/2 left-1/2 -translate-1/2 px-3 py-2 text-ink-strong" }
                data-message { "loading the map" }
        }
        script type="module" src=(script_url) {}
    }
}

/// Renders the search box for systems and regions. The script lists the matches below it.
#[component]
fn finder() -> impl Renderable {
    maud! {
        div class="relative z-10 w-full" {
            input class={
                    (PANEL) " h-8 w-full px-3 text-ink-strong placeholder:text-ink-muted \
                    focus:border-accent focus:outline-none"
                }
                type="text"
                role="combobox"
                aria-label="go to a system or region"
                aria-controls="found-places"
                aria-expanded="false"
                aria-autocomplete="list"
                placeholder="go to system or region"
                autocomplete="off"
                spellcheck="false"
                data-find;
            ul class="absolute inset-x-0 top-full border border-t-0 border-line-strong bg-surface py-1 \
                      font-mono text-xs"
                id="found-places"
                role="listbox"
                hidden
                data-found {
                template {
                    li class="flex cursor-pointer items-baseline gap-2 px-3 py-0.5 aria-selected:bg-line"
                        role="option" {
                        span class="text-ink-strong" data-name {}
                        span class="min-w-0 grow truncate text-ink-muted" data-region {}
                    }
                }
            }
        }
    }
}

/// Renders the legend.
///
/// Each overlay has a checkbox to hide it and the number of systems it applies to, and each
/// layer shows how old its data is.
#[component]
fn legend() -> impl Renderable {
    maud! {
        div class={ (PANEL) " w-full" } {
            LayerRows layer=(Layer::Cynos) {
                Overlay overlay=FIELDS name="cyno fields" shown=true { CynoField; }
                Overlay overlay=GENERATORS name="cyno generators" shown=false { CynoGenerator; }
            }
            LayerRows layer=(Layer::Interference) {
                @for band in [Band::High, Band::Medium, Band::Low] {
                    Overlay overlay=(band.text()) name=(band.text()) shown=true { Interference band=band; }
                }
            }
        }
    }
}

/// Renders the selection of what systems are coloured by, with the scale and the age of the
/// data.
#[component]
fn measures() -> impl Renderable {
    maud! {
        div class={ (PANEL) " w-full px-3 py-2" } {
            label class="mb-1.5 flex justify-between gap-3" for="measure" {
                span class=(LABEL) { "color systems by" }
                span class="text-ink-muted data-old:text-loss" data-measured {}
            }
            select class="h-7 w-full border border-line-strong bg-bg px-1.5 text-ink-strong \
                          focus:border-accent focus:outline-none"
                id="measure"
                autocomplete="off"
                data-measure {
                option value="" { "nothing" }
                @for measure in &MEASURES {
                    option value=(measure.field) data-layer=(measure.layer.name()) data-most=(measure.most) {
                        (measure.name)
                    }
                }
            }
            div class="mt-2 flex items-center gap-2 text-ink-muted" hidden data-scale {
                "1"
                span class="h-1.5 grow bg-linear-to-r from-measure-least to-measure-most" {}
                span data-scale-most {}
            }
        }
    }
}

#[component]
fn layer_rows<R: Renderable>(layer: Layer, children: &R) -> impl Renderable {
    maud! {
        div class="border-b border-line px-3 py-2 last:border-0" {
            div class="mb-1 flex justify-between gap-3" {
                span class=(LABEL) { (layer.name()) }
                span class="text-ink-muted data-old:text-loss" data-age=(layer.name()) { "no data yet" }
            }
            (children)
        }
    }
}

/// Renders the row of an overlay, with its swatch as the children. The script reads the
/// colour of the overlay from that.
#[component]
fn overlay<R: Renderable>(
    overlay: &'static str,
    name: &'static str,
    shown: bool,
    children: &R,
) -> impl Renderable {
    maud! {
        label class="group flex cursor-pointer items-center gap-2.5 py-0.5" {
            input class="peer sr-only" type="checkbox" checked[shown] data-overlay=(overlay);
            span class="flex size-4 items-center justify-center opacity-25 peer-checked:opacity-100 \
                        peer-focus-visible:outline peer-focus-visible:outline-accent"
                data-swatch=(overlay) { (children) }
            span class="grow text-ink-muted group-hover:text-accent peer-checked:text-ink-strong" {
                (name)
            }
            span class="text-ink-muted" data-count=(overlay) {}
        }
    }
}

/// Renders the list of systems with a lit cyno field. Clicking one moves the map to it.
#[component]
fn lit_fields() -> impl Renderable {
    maud! {
        div class={ (PANEL) " flex min-h-0 w-full flex-col max-md:hidden" } hidden data-lit {
            div class={ "border-b border-line px-3 py-2 " (LABEL) } { "lit fields" }
            ul class="min-h-0 overflow-y-auto py-1" {}
            template {
                li {
                    button class="flex w-full items-baseline gap-2 px-3 py-0.5 text-left hover:bg-line \
                                  focus-visible:bg-line focus-visible:outline-none"
                        type="button" {
                        span class="whitespace-nowrap text-ink-strong" data-name {}
                        span class="min-w-0 grow truncate text-ink-muted" data-region {}
                        span class="text-ink-muted" data-fields {}
                        span class="whitespace-nowrap text-ink-muted" data-up {}
                    }
                }
            }
        }
    }
}

/// Renders the card for the system that is hovered or selected.
#[component]
fn card() -> impl Renderable {
    maud! {
        div class={
                (PANEL) " group pointer-events-none absolute top-0 left-0 z-10 px-3 py-2 \
                whitespace-nowrap data-chosen:pointer-events-auto"
            }
            hidden
            data-card {
            div class="flex items-baseline gap-2" {
                span class="font-medium" data-security {}
                a class="font-semibold text-ink-strong hover:text-accent" data-name {}
                span class="text-ink-muted" data-region {}
            }
            p data-fields {}
            p data-generator { "cyno generator" }
            p data-interference {}
            p data-pilots {}
            p data-jumps {}
            p data-kills {}
            // The script fills this with the response of `system_on_map` when a system is selected.
            div class="hidden w-68 group-data-chosen:block" data-graph {}
            // The link is only shown for a selected system, since the card can't be clicked on hover.
            p class="hidden group-data-chosen:block" {
                a class="text-ink-muted hover:text-accent" data-history { "history" }
            }
        }
    }
}
