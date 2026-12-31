//! The form fields for the pilot count of a rule.

use super::filter_fields::{FieldRow, Labelled};
use super::filters::Mistakes;
use crate::components::FIELD;
use crate::prelude::*;
pub use shared::routes::wabbit::count_fields::*;

/// Renders the fields with the values in `typed` and any mistakes below them.
///
/// `id` is used as a prefix for the ids of the fields.
#[component]
pub fn count_fields<'a>(
    typed: &'a TypedCount,
    mistakes: &'a Mistakes,
    id: &'a str,
) -> impl Renderable {
    maud! {
        FieldRow {
            Labelled id=(attribute! { (id) "-pilots_counted" })
                title="minimum pilots"
                mistake=(mistakes.get("pilots_counted"))
                grows=false {
                Number id=id mistakes=mistakes name="pilots_counted" value=(&typed.pilots_counted)
                    placeholder="not counted" width="w-32";
            }
            Labelled id=(attribute! { (id) "-of" }) title="that" mistake=(mistakes.get("of")) grows=false {
                select class={ (FIELD) " flex-none" } id={ (id) "-of" } name="of" {
                    @for (one, value, text) in OF {
                        option value=(value) selected[one == typed.of] { (text) }
                    }
                }
            }
            Labelled id=(attribute! { (id) "-minutes" }) title="minutes" mistake=(mistakes.get("minutes")) grows=false {
                Number id=id mistakes=mistakes name="minutes" value=(&typed.minutes) placeholder="2" width="w-20";
            }
            Labelled id=(attribute! { (id) "-together" }) title="counting" mistake=(mistakes.get("together")) grows=false {
                select class={ (FIELD) " flex-none" } id={ (id) "-together" } name="together" {
                    @for (one, value, text) in TOGETHER {
                        option value=(value) selected[one == typed.together] { (text) }
                    }
                }
            }
        }
    }
}

#[component]
fn number<'a>(
    id: &'a str,
    mistakes: &'a Mistakes,
    name: &'a str,
    value: &'a str,
    placeholder: &'a str,
    width: &'a str,
) -> impl Renderable {
    maud! {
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
    }
}
