//! The symbols for what is shown on the map, with the same shapes and colours as on the map.

use crate::App;
use gaud::{Html, component, html};

/// How strong the interference in a system is.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Band {
    Low,
    Medium,
    High,
}

impl Band {
    pub fn text(self) -> &'static str {
        match self {
            Band::Low => "low",
            Band::Medium => "medium",
            Band::High => "high",
        }
    }
}

#[component]
pub fn cyno_field(cx: &App) -> Html {
    html!(cx, span class="size-3 rounded-full border-2 border-current text-cyno" {})
}

#[component]
pub fn cyno_generator(cx: &App) -> Html {
    html!(cx, span class="size-2.5 rotate-45 border-2 border-current text-cyno-generator" {})
}

#[component]
pub fn interference(cx: &App, band: Band) -> Html {
    let colour = match band {
        Band::Low => "text-interference-low",
        Band::Medium => "text-interference-medium",
        Band::High => "text-interference-high",
    };
    html!(cx, span."size-3 rounded-full bg-current".(colour) {})
}
