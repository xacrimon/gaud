//! The live map page, which has the search box, legend, list and card around the map itself.
//!
//! `live_map.js` draws the map. The page passes it a config with the URLs, the fields of each
//! layer in the stream, and which rows of a layer each row of the legend applies to.

use super::addresses;
use super::frame::{self, Frame};
use super::marks::{self, Band};
use super::pilot_graph::{self, Counted};
use crate::components::LABEL;
use crate::data::{NOW, Rng, Universe};
use crate::{App, Page, Who, fmt};
use gaud::{Html, component, html};

/// A kind of data about systems that the stream sends.
#[derive(Clone, Copy)]
enum Layer {
    Cynos,
    Interference,
    Pilots,
    Activity,
}

impl Layer {
    fn name(self) -> &'static str {
        match self {
            Layer::Cynos => "cynos",
            Layer::Interference => "interference",
            Layer::Pilots => "pilots",
            Layer::Activity => "activity",
        }
    }
}

// The names of the overlays, which are the rows of the legend. The scripts decide how to draw
// one based on its name. An interference band is the overlay with its name.
const FIELDS: &str = "fields";
const GENERATORS: &str = "generators";

/// The config as JSON, which never changes.
const CONFIG: &str = concat!(
    r#"{"star_map":"/api/wabbit/star_map","live":"/api/wabbit/live","#,
    r#""card":"/_/wabbit/map/system?id=","history":"/wabbit/history?places=%23","#,
    r#""system":"/system/","heard":"heard","layers":{"#,
    r#""cynos":["id","level","since","since_known"],"#,
    r#""generators":["id","level","since","since_known"],"#,
    r#""interference":["id","level","since","since_known"],"#,
    r#""pilots":["id","in_space","in_space_exact","docked","docked_exact"],"#,
    r#""activity":["id","jumps","ship_kills","pod_kills","npc_kills"]},"overlays":["#,
    r#"{"name":"fields","layer":"cynos","level":null,"named":true},"#,
    r#"{"name":"generators","layer":"generators","level":null,"named":false},"#,
    r#"{"name":"low","layer":"interference","level":1,"named":false},"#,
    r#"{"name":"medium","layer":"interference","level":2,"named":false},"#,
    r#"{"name":"high","layer":"interference","level":3,"named":false}],"#,
    r#""bands":["low","medium","high"]}"#,
);

/// A value that the map can colour systems by.
struct Measure {
    layer: Layer,
    /// The field of a row in the layer.
    field: &'static str,
    name: &'static str,
    /// Systems with this many or more get the brightest colour.
    most: u32,
}

const MEASURES: [Measure; 5] = [
    Measure {
        layer: Layer::Pilots,
        field: "in_space",
        name: "pilots in space",
        most: 500,
    },
    Measure {
        layer: Layer::Pilots,
        field: "docked",
        name: "pilots docked",
        most: 500,
    },
    Measure {
        layer: Layer::Activity,
        field: "jumps",
        name: "jumps, last hour",
        most: 1000,
    },
    Measure {
        layer: Layer::Activity,
        field: "ship_kills",
        name: "ships killed, last hour",
        most: 50,
    },
    Measure {
        layer: Layer::Activity,
        field: "npc_kills",
        name: "npcs killed, last hour",
        most: 2000,
    },
];

const PANEL: &str = "border border-line-strong bg-surface/90 font-mono text-xs";

fn map_page<'a>(cx: &'a App, frame: &'a Frame) -> Html<'a> {
    html!(cx, @frame::page(frame) { @render(cx.asset("live_map.js")) })
}

/// What local looked like when the card of a system was asked for.
enum Local {
    /// The system is watched, and has this many pilots in local.
    Live(u64),
    /// When it was last watched.
    LastWatched(i64),
}

struct OnMap {
    system_id: u64,
    /// `None` if the system was never watched.
    local: Option<Local>,
    counts: Vec<Counted>,
}

/// Renders the part of a system's card with local and the graph of pilots over the last day.
fn system_on_map<'a>(cx: &'a App, found: &'a OnMap) -> Html<'a> {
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
                a class="text-ink-strong hover:text-accent" href=(href) {
                    (fmt::number(*count)) " in local"
                }
            }
            Local::LastWatched(at) => p {
                a class="text-ink-strong hover:text-accent" href=(href) { "local" }
                span class="text-ink-muted" { ", last seen " (fmt::timestamp(*at)) }
            }
        }
    )
}

/// Renders the page. The script at `script_url` draws the map and fills the empty elements.
#[component]
fn render(cx: &App, script_url: &str) -> Html {
    html!(cx,
        section class="relative min-h-128 flex-1 overflow-hidden" id="live-map" data-config=<CONFIG> {
            canvas class="absolute inset-0 size-full cursor-grab touch-none active:cursor-grabbing"
                data-stars {}
            // The names are drawn on a separate canvas on top of the map.
            canvas class="pointer-events-none absolute inset-0 size-full" data-names {}
            @card()
            div class="pointer-events-none absolute inset-y-3 left-3 flex w-64 flex-col items-start \
                       gap-3 *:pointer-events-auto" {
                @finder()
                @legend()
                @measures()
                @lit_fields()
            }
            p class={ <PANEL> " absolute top-1/2 left-1/2 -translate-1/2 px-3 py-2 text-ink-strong" }
                data-message { "loading the map" }
        }
        script type="module" src=(script_url) {}
    )
}

/// Renders the search box for systems and regions. The script lists the matches below it.
#[component]
fn finder(cx: &App) -> Html {
    html!(cx,
        div class="relative z-10 w-full" {
            input class={
                    <PANEL> " h-8 w-full px-3 text-ink-strong placeholder:text-ink-muted \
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
    )
}

/// Renders the legend.
///
/// Each overlay has a checkbox to hide it and the number of systems it applies to, and each
/// layer shows how old its data is.
#[component]
fn legend(cx: &App) -> Html {
    html!(cx,
        div class={ <PANEL> " w-full" } {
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
        div class={ <PANEL> " w-full px-3 py-2" } {
            label class="mb-1.5 flex justify-between gap-3" for="measure" {
                span class=<LABEL> { "color systems by" }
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
    )
}

#[component]
fn layer(cx: &App, layer: Layer, rows: &Html) -> Html {
    html!(cx,
        div class="border-b border-line px-3 py-2 last:border-0" {
            div class="mb-1 flex justify-between gap-3" {
                span class=<LABEL> { (layer.name()) }
                span class="text-ink-muted data-old:text-loss" data-age=(layer.name()) { "no data yet" }
            }
            (rows)
        }
    )
}

// The script reads the colour of the overlay from the swatch.
#[component]
fn row(cx: &App, overlay: &str, name: &str, shown: bool, swatch: &Html) -> Html {
    html!(cx,
        label class="group flex cursor-pointer items-center gap-2.5 py-0.5" {
            input class="peer sr-only" type="checkbox" checked[shown] data-overlay=(overlay);
            span class="flex size-4 items-center justify-center opacity-25 peer-checked:opacity-100 \
                        peer-focus-visible:outline peer-focus-visible:outline-accent"
                data-swatch=(overlay) { (swatch) }
            span class="grow text-ink-muted group-hover:text-accent peer-checked:text-ink-strong" {
                (name)
            }
            span class="text-ink-muted" data-count=(overlay) {}
        }
    )
}

/// Renders the list of systems with a lit cyno field. Clicking one moves the map to it.
#[component]
fn lit_fields(cx: &App) -> Html {
    html!(cx,
        div class={ <PANEL> " flex min-h-0 w-full flex-col max-md:hidden" } hidden data-lit {
            div class={ "border-b border-line px-3 py-2 " <LABEL> } { "lit fields" }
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
    )
}

/// Renders the card for the system that is hovered or selected.
#[component]
fn card(cx: &App) -> Html {
    html!(cx,
        div class={
                <PANEL> " group pointer-events-none absolute top-0 left-0 z-10 px-3 py-2 \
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
    )
}

/// Makes up the counts of a day, which EVE takes every 3 minutes.
fn counts(rng: &mut Rng, now: i64) -> Vec<Counted> {
    let mut found = Vec::new();
    let (mut in_space, mut docked) = (rng.range(5, 400) as i64, rng.range(20, 900) as i64);
    let mut at = now - pilot_graph::SHOWN + rng.range(0, 180) as i64;

    while at <= now {
        in_space = (in_space + rng.range(0, 21) as i64 - 10).max(0);
        docked = (docked + rng.range(0, 31) as i64 - 15).max(0);
        // Some counts are missing, which leaves a gap in the graph if it's enough of them.
        if rng.chance(1) {
            at += 180 * rng.range(2, 12) as i64;
        }
        found.push(Counted {
            at,
            in_space: in_space as u32,
            docked: docked as u32,
            exact: !rng.chance(4),
        });
        at += 180;
    }

    found
}

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let rng = &mut Rng::new(200);
    let mut frame = Frame::new("Live map", addresses::MAP);
    frame.full_width = true;
    pages.push(Page::new(
        "wabbit_map",
        "/wabbit/map",
        Who::User,
        frame,
        map_page,
    ));

    let route = "/_/wabbit/map/system";
    let watched = OnMap {
        system_id: universe.system(rng).id,
        local: Some(Local::Live(rng.range(900, 2400))),
        counts: counts(rng, NOW),
    };
    pages.push(Page::new(
        "wabbit_map_system",
        route,
        Who::User,
        watched,
        system_on_map,
    ));
    let once = OnMap {
        system_id: universe.system(rng).id,
        local: Some(Local::LastWatched(NOW - rng.range(3600, 900_000) as i64)),
        counts: Vec::new(),
    };
    pages.push(Page::new(
        "wabbit_map_system_without_graph",
        route,
        Who::User,
        once,
        system_on_map,
    ));
}
