//! The symbols for what is shown on the map, with the same shapes and colours as on the map.

use crate::App;
use gaud::{Html, component, html};
pub use shared::routes::wabbit::marks::*;

// An element with nothing but names and an empty body is also a valid expression, which rustfmt
// would format as a bunch of subtractions.
#[rustfmt::skip]
#[component]
pub fn cyno_field(cx: &App) -> Html {
    html!(cx, span.size-3.rounded-full.border-2.border-current.text-cyno {})
}

#[rustfmt::skip]
#[component]
pub fn cyno_generator(cx: &App) -> Html {
    html!(cx, span.size-2.5.rotate-45.border-2.border-current.text-cyno-generator {})
}

#[component]
pub fn interference(cx: &App, band: Band) -> Html {
    let colour = match band {
        Band::Low => "text-interference-low",
        Band::Medium => "text-interference-medium",
        Band::High => "text-interference-high",
    };
    html!(cx, span.size-3.rounded-full.bg-current.(colour) {})
}
