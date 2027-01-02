//! The form fields for the pilot count of a rule.

use super::filter_fields;
use super::filters::Mistakes;
use crate::App;
use crate::components::FIELD;
use gaud::{Attrs, Html, component, html, text};
pub use shared::routes::wabbit::count_fields::*;

/// Renders the fields with the values in `typed` and any mistakes below them.
///
/// `id` is used as a prefix for the ids of the fields.
#[component]
pub fn render(cx: &App, typed: &TypedCount, mistakes: &Mistakes, id: &str) -> Html {
    html!(cx,
        @filter_fields::row {
            @number[.w-32 placeholder="not counted"](
                id, mistakes, "pilots_counted", "minimum pilots", &typed.pilots_counted,
            )
            @let of = text!((id) "-of");
            @filter_fields::labelled(of, "that", mistakes.get("of"), false) {
                select.<FIELD>.flex-none #(of) name="of" {
                    @for (one, value, text) in OF {
                        option value=(value) selected[one == typed.of] { (text) }
                    }
                }
            }
            @number[.w-20 placeholder="2"](id, mistakes, "minutes", "minutes", &typed.minutes)
            @let together = text!((id) "-together");
            @filter_fields::labelled(together, "counting", mistakes.get("together"), false) {
                select.<FIELD>.flex-none #(together) name="together" {
                    @for (one, value, text) in TOGETHER {
                        option value=(value) selected[one == typed.together] { (text) }
                    }
                }
            }
        }
    )
}

/// Renders a field for a number. `form` is used as a prefix for its id.
#[component]
fn number(
    cx: &App,
    attrs: Attrs,
    form: &str,
    mistakes: &Mistakes,
    name: &str,
    title: &str,
    value: &str,
) -> Html {
    let mistake = mistakes.get(name);

    html!(cx,
        @let id = text!((form) "-" (name));
        @filter_fields::labelled(id, title, mistake, false) {
            input.<FIELD>.flex-none #(id)
                type="text"
                inputmode="numeric"
                name=(name)
                value=(value)
                ..attrs
                maxlength=(MAX_TYPED)
                autocomplete="off"
                aria-invalid="true"[mistake.is_some()];
        }
    )
}
