//! The form fields for the pilot count of a rule.

use super::filter_fields::{self, Field};
use super::filters::Mistakes;
use crate::components::FIELD;
use maud::{ToHtml, html_lazy};
pub use shared::routes::wabbit::count_fields::*;

/// Renders the fields with the values in `typed` and any mistakes below them.
///
/// `id` is used as a prefix for the ids of the fields.
pub fn render(typed: &TypedCount, mistakes: &Mistakes, id: &str) -> impl ToHtml {
    let field = move |name, title| Field::new(id, name, title, mistakes);

    filter_fields::row(html_lazy! {
        (number(
            field("pilots_counted", "minimum pilots"),
            &typed.pilots_counted,
            "not counted",
            "w-32",
        ))
        (select(
            field("of", "that"),
            OF.map(|(one, value, text)| (value, text, one == typed.of)),
        ))
        (number(field("minutes", "minutes"), &typed.minutes, "2", "w-20"))
        (select(
            field("together", "counting"),
            TOGETHER.map(|(one, value, text)| (value, text, one == typed.together)),
        ))
    })
}

fn number(field: Field, value: &str, placeholder: &str, width: &str) -> impl ToHtml {
    html_lazy! {
        @let field = &field;
        (field.render(false, html_lazy! {
            input.(FIELD).flex-none.(width)
                id=(field.id)
                type="text"
                inputmode="numeric"
                name=(field.name)
                value=(value)
                placeholder=(placeholder)
                maxlength=(MAX_TYPED)
                autocomplete="off"
                aria-invalid=[field.mistake.map(|_| "true")];
        }))
    }
}

/// Renders a choice between `options`, each with its value, its text and whether it's chosen.
fn select<const N: usize>(field: Field, options: [(&str, &str, bool); N]) -> impl ToHtml {
    html_lazy! {
        @let field = &field;
        (field.render(false, html_lazy! {
            select.(FIELD).flex-none id=(field.id) name=(field.name) {
                @for (value, text, chosen) in options {
                    option value=(value) selected[chosen] { (text) }
                }
            }
        }))
    }
}
