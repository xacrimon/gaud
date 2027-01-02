//! The form fields for the pilot count of a rule.

use super::filter_fields;
use super::filters::Mistakes;
use crate::App;
use crate::components::FIELD;
use gaud::{Html, component, html, text};
pub use shared::routes::wabbit::count_fields::*;

/// Renders the fields with the values in `typed` and any mistakes below them.
///
/// `id` is used as a prefix for the ids of the fields.
#[component]
pub fn render(cx: &App, typed: &TypedCount, mistakes: &Mistakes, id: &str) -> Html {
    html!(cx,
        @filter_fields::row {
            @filter_fields::labelled(text!((id) "-pilots_counted"), "minimum pilots", mistakes.get("pilots_counted"), false) {
                @number(id, mistakes, "pilots_counted", &typed.pilots_counted, "not counted", "w-32")
            }
            @filter_fields::labelled(text!((id) "-of"), "that", mistakes.get("of"), false) {
                select class={ <FIELD> " flex-none" } id={ (id) "-of" } name="of" {
                    @for (one, value, text) in OF {
                        option value=(value) selected[one == typed.of] { (text) }
                    }
                }
            }
            @filter_fields::labelled(text!((id) "-minutes"), "minutes", mistakes.get("minutes"), false) {
                @number(id, mistakes, "minutes", &typed.minutes, "2", "w-20")
            }
            @filter_fields::labelled(text!((id) "-together"), "counting", mistakes.get("together"), false) {
                select class={ <FIELD> " flex-none" } id={ (id) "-together" } name="together" {
                    @for (one, value, text) in TOGETHER {
                        option value=(value) selected[one == typed.together] { (text) }
                    }
                }
            }
        }
    )
}

#[component]
fn number(
    cx: &App,
    id: &str,
    mistakes: &Mistakes,
    name: &str,
    value: &str,
    placeholder: &str,
    width: &str,
) -> Html {
    html!(cx,
        input.<FIELD>.flex-none.(width)
            id={ (id) "-" (name) }
            type="text"
            inputmode="numeric"
            name=(name)
            value=(value)
            placeholder=(placeholder)
            maxlength=(MAX_TYPED)
            autocomplete="off"
            aria-invalid="true"[mistakes.get(name).is_some()];
    )
}
