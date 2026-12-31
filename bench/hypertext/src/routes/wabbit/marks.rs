//! The symbols for what is shown on the map, with the same shapes and colours as on the map.

use crate::prelude::*;
pub use shared::routes::wabbit::marks::*;

#[component]
pub fn cyno_field() -> impl Renderable {
    maud! { span class="size-3 rounded-full border-2 border-current text-cyno" {} }
}

#[component]
pub fn cyno_generator() -> impl Renderable {
    maud! { span class="size-2.5 rotate-45 border-2 border-current text-cyno-generator" {} }
}

#[component]
pub fn interference(band: Band) -> impl Renderable {
    let colour = match band {
        Band::Low => "text-interference-low",
        Band::Medium => "text-interference-medium",
        Band::High => "text-interference-high",
    };
    maud! { span."size-3 rounded-full bg-current".(colour) {} }
}
