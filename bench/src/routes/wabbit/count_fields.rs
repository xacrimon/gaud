//! The form fields for the pilot count of a rule.

use super::filter_fields;
use super::filters::Mistakes;
use crate::App;
use crate::components::FIELD;
use gaud::{Html, component, html};

const MAX_TYPED: u32 = 20;

/// What is counted. The form posts these values.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Of {
    Moved,
    InLocal,
    OnGrid,
}

/// Whether pilots are counted all together or per alliance or corporation.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Together {
    All,
    Group,
}

const OF: [(Of, &str, &str); 3] = [
    (Of::Moved, "moved", "arrive or leave within"),
    (Of::InLocal, "in_local", "are in local at once"),
    (Of::OnGrid, "on_grid", "are on a grid at once"),
];
const TOGETHER: [(Together, &str, &str); 2] = [
    (Together::All, "all", "everyone together"),
    (Together::Group, "group", "one alliance or corporation"),
];

/// A count as submitted by the form.
#[derive(Clone, Debug)]
pub struct TypedCount {
    /// The number of pilots. Empty if the rule has no count.
    pub pilots_counted: String,
    pub of: Of,
    /// Only used for `Of::Moved`.
    pub minutes: String,
    pub together: Together,
}

impl Default for TypedCount {
    fn default() -> Self {
        TypedCount {
            pilots_counted: String::new(),
            of: Of::Moved,
            minutes: "2".to_owned(),
            together: Together::All,
        }
    }
}

/// Renders the fields with the values in `typed` and any mistakes below them.
///
/// `id` is used as a prefix for the ids of the fields.
#[component]
pub fn render(cx: &App, typed: &TypedCount, mistakes: &Mistakes, id: &str) -> Html {
    html!(cx,
        @filter_fields::row() {
            @filter_fields::labelled(&format!("{id}-pilots_counted"), "minimum pilots", mistakes.get("pilots_counted"), false) {
                @number(id, mistakes, "pilots_counted", &typed.pilots_counted, "not counted", "w-32")
            }
            @filter_fields::labelled(&format!("{id}-of"), "that", mistakes.get("of"), false) {
                select class={ (FIELD) " flex-none" } id={ (id) "-of" } name="of" {
                    @for (one, value, text) in OF {
                        option value=(value) selected[one == typed.of] { (text) }
                    }
                }
            }
            @filter_fields::labelled(&format!("{id}-minutes"), "minutes", mistakes.get("minutes"), false) {
                @number(id, mistakes, "minutes", &typed.minutes, "2", "w-20")
            }
            @filter_fields::labelled(&format!("{id}-together"), "counting", mistakes.get("together"), false) {
                select class={ (FIELD) " flex-none" } id={ (id) "-together" } name="together" {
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
        input.(FIELD).flex-none.(width)
            id={ (id) "-" (name) }
            type="text"
            inputmode="numeric"
            name=(name)
            value=(value)
            placeholder=(placeholder)
            maxlength=(MAX_TYPED)
            autocomplete="off"
            aria-invalid=[mistakes.get(name).map(|_| "true")];
    )
}
