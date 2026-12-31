//! The symbols for what is shown on the map, with the same shapes and colours as on the map.

use maud::{Html, ToHtml, html, html_lazy};
pub use shared::routes::wabbit::marks::*;

pub const CYNO_FIELD: Html = html! {
    span class="size-3 rounded-full border-2 border-current text-cyno" {}
};

pub const CYNO_GENERATOR: Html = html! {
    span class="size-2.5 rotate-45 border-2 border-current text-cyno-generator" {}
};

pub fn interference(band: Band) -> impl ToHtml {
    let colour = match band {
        Band::Low => "text-interference-low",
        Band::Medium => "text-interference-medium",
        Band::High => "text-interference-high",
    };
    html_lazy! {
        span class={ "size-3 rounded-full bg-current " (colour) } {}
    }
}
