//! The live map page, which has the search box, legend, list and card around the map itself.
//!
//! `live_map.js` draws the map. The page passes it a config with the URLs, the fields of each
//! layer in the stream, and which rows of a layer each row of the legend applies to.

use super::addresses;
use super::frame::{self, Frame};
use super::marks::{self, Band};
use super::pilot_graph;
use crate::components::LABEL;
use crate::{App, fmt};
use gaud::{Escaped, Html, component, escaped, html};
pub use shared::routes::wabbit::map_view::*;

const PANEL: Escaped = escaped!("border border-line-strong bg-surface/90 font-mono text-xs");

pub fn map_page<'a>(cx: &'a App, frame: &'a Frame) -> Html<'a> {
    html!(cx, @frame::page(frame) { @render(cx.asset("live_map.js")) })
}

/// Renders the part of a system's card with local and the graph of pilots over the last day.
pub fn system_on_map<'a>(cx: &'a App, found: &'a OnMap) -> Html<'a> {
    html!(cx,
        @if let Some(local) = &found.local {
            @in_local(found.system_id, local)
        }
        @pilot_graph::render(&found.counts, cx.now)
    )
}

/// Renders how many pilots are in local, or when the system was last watched if it isn't
/// right now, for the card of a system.
#[component]
fn in_local(cx: &App, system_id: u64, local: &Local) -> Html {
    let href = addresses::local(system_id);

    html!(cx,
        @match local {
            Local::Live(count) => p {
                a.text-ink-strong."hover:text-accent" href=(href) {
                    (fmt::number(*count)) " in local"
                }
            }
            Local::LastWatched(at) => p {
                a.text-ink-strong."hover:text-accent" href=(href) { "local" }
                span.text-ink-muted { ", last seen " (fmt::timestamp(*at)) }
            }
        }
    )
}

/// Renders the page. The script at `script_url` draws the map and fills the empty elements.
#[component]
fn render(cx: &App, script_url: &str) -> Html {
    html!(cx,
        section.relative.min-h-128.flex-1.overflow-hidden #live-map data-config=(CONFIG) {
            canvas.absolute.inset-0.size-full.cursor-grab.touch-none."active:cursor-grabbing"
                data-stars {}
            // The names are drawn on a separate canvas on top of the map.
            canvas.pointer-events-none.absolute.inset-0.size-full data-names {}
            @card()
            div.pointer-events-none.absolute.inset-y-3.left-3.flex.w-64.flex-col.items-start.gap-3
                ."*:pointer-events-auto" {
                @finder()
                @legend()
                @measures()
                @lit_fields()
            }
            p.<PANEL>.absolute."top-1/2"."left-1/2"."-translate-1/2".px-3.py-2.text-ink-strong
                data-message { "loading the map" }
        }
        script type="module" src=(script_url) {}
    )
}

/// Renders the search box for systems and regions. The script lists the matches below it.
#[component]
fn finder(cx: &App) -> Html {
    html!(cx,
        div.relative.z-10.w-full {
            input.<PANEL>.h-8.w-full.px-3.text-ink-strong."placeholder:text-ink-muted"
                ."focus:border-accent"."focus:outline-none"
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
            ul.absolute.inset-x-0.top-full.border.border-t-0.border-line-strong.bg-surface.py-1
                .font-mono.text-xs #found-places
                role="listbox"
                hidden
                data-found {
                template {
                    li.flex.cursor-pointer.items-baseline.gap-2.px-3.py-0.5."aria-selected:bg-line"
                        role="option" {
                        span.text-ink-strong data-name {}
                        span.min-w-0.grow.truncate.text-ink-muted data-region {}
                    }
                }
            }
        }
    )
}

/// Renders the legend.
///
/// Each overlay has a checkbox to hide it and the number of systems it applies to, and each
/// layer shows how old its data is.
#[component]
fn legend(cx: &App) -> Html {
    html!(cx,
        div.<PANEL>.w-full {
            @layer(Layer::Cynos) {
                @row(FIELDS, "cyno fields", true) { @marks::cyno_field() }
                @row(GENERATORS, "cyno generators", false) { @marks::cyno_generator() }
            }
            @layer(Layer::Interference) {
                @for band in [Band::High, Band::Medium, Band::Low] {
                    @row(band.text(), band.text(), true) { @marks::interference(band) }
                }
            }
        }
    )
}

/// Renders the selection of what systems are coloured by, with the scale and the age of the
/// data.
#[component]
fn measures(cx: &App) -> Html {
    html!(cx,
        div.<PANEL>.w-full.px-3.py-2 {
            label.mb-1.5.flex.justify-between.gap-3 for="measure" {
                span.<LABEL> { "color systems by" }
                span.text-ink-muted."data-old:text-loss" data-measured {}
            }
            select.h-7.w-full.border.border-line-strong.bg-bg.px-1.5.text-ink-strong
                ."focus:border-accent"."focus:outline-none" #measure
                autocomplete="off"
                data-measure {
                option value="" { "nothing" }
                @for measure in &MEASURES {
                    option value=(measure.field) data-layer=(measure.layer.name()) data-most=(measure.most) {
                        (measure.name)
                    }
                }
            }
            div.mt-2.flex.items-center.gap-2.text-ink-muted hidden data-scale {
                "1"
                span.h-1.5.grow.bg-linear-to-r.from-measure-least.to-measure-most {}
                span data-scale-most {}
            }
        }
    )
}

#[component]
fn layer(cx: &App, layer: Layer, rows: &Html) -> Html {
    html!(cx,
        div.border-b.border-line.px-3.py-2."last:border-0" {
            div.mb-1.flex.justify-between.gap-3 {
                span.<LABEL> { (layer.name()) }
                span.text-ink-muted."data-old:text-loss" data-age=(layer.name()) { "no data yet" }
            }
            (rows)
        }
    )
}

// The script reads the colour of the overlay from the swatch.
#[component]
fn row(cx: &App, overlay: &str, name: &str, shown: bool, swatch: &Html) -> Html {
    html!(cx,
        label.group.flex.cursor-pointer.items-center.gap-2.5.py-0.5 {
            input.peer.sr-only type="checkbox" checked[shown] data-overlay=(overlay);
            span.flex.size-4.items-center.justify-center.opacity-25."peer-checked:opacity-100"
                ."peer-focus-visible:outline"."peer-focus-visible:outline-accent"
                data-swatch=(overlay) { (swatch) }
            span.grow.text-ink-muted."group-hover:text-accent"."peer-checked:text-ink-strong" {
                (name)
            }
            span.text-ink-muted data-count=(overlay) {}
        }
    )
}

/// Renders the list of systems with a lit cyno field. Clicking one moves the map to it.
#[component]
fn lit_fields(cx: &App) -> Html {
    html!(cx,
        div.<PANEL>.flex.min-h-0.w-full.flex-col."max-md:hidden" hidden data-lit {
            div.border-b.border-line.px-3.py-2.<LABEL> { "lit fields" }
            ul.min-h-0.overflow-y-auto.py-1 {}
            template {
                li {
                    button.flex.w-full.items-baseline.gap-2.px-3.py-0.5.text-left."hover:bg-line"
                        ."focus-visible:bg-line"."focus-visible:outline-none" type="button" {
                        span.whitespace-nowrap.text-ink-strong data-name {}
                        span.min-w-0.grow.truncate.text-ink-muted data-region {}
                        span.text-ink-muted data-fields {}
                        span.whitespace-nowrap.text-ink-muted data-up {}
                    }
                }
            }
        }
    )
}

/// Renders the card for the system that is hovered or selected.
#[component]
fn card(cx: &App) -> Html {
    html!(cx,
        div.<PANEL>.group.pointer-events-none.absolute.top-0.left-0.z-10.px-3.py-2.whitespace-nowrap
            ."data-chosen:pointer-events-auto" hidden data-card {
            div.flex.items-baseline.gap-2 {
                span.font-medium data-security {}
                a.font-semibold.text-ink-strong."hover:text-accent" data-name {}
                span.text-ink-muted data-region {}
            }
            p data-fields {}
            p data-generator { "cyno generator" }
            p data-interference {}
            p data-pilots {}
            p data-jumps {}
            p data-kills {}
            // The script fills this with the response of `system_on_map` when a system is selected.
            div.hidden.w-68."group-data-chosen:block" data-graph {}
            // The link is only shown for a selected system, since the card can't be clicked on hover.
            p.hidden."group-data-chosen:block" {
                a.text-ink-muted."hover:text-accent" data-history { "history" }
            }
        }
    )
}
