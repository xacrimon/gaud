//! The form fields of a filter, which rules and the history pages share, and the query of a
//! history page.

use super::filters::{Kind, MAX_TYPED, Mistakes, Source, Typed};
use crate::components::{FIELD, LABEL};
use maud::{ToHtml, html_lazy};
pub use shared::routes::wabbit::filter_fields::*;

/// Renders the fields that apply to `sources`, with the values in `typed` and any mistakes
/// below them.
///
/// `places` is whether to include the place fields, which make no sense on the page of a
/// single place. `id` is used as a prefix for the ids of the fields.
pub fn render(
    typed: &Typed,
    mistakes: &Mistakes,
    sources: &[Source],
    places: bool,
    id: &str,
) -> impl ToHtml {
    let on_map = sources.contains(&Source::Map);
    let with_ships = sources.contains(&Source::Grid);
    let with_people = with_ships || sources.contains(&Source::Local);
    let field = move |name, title| Field::new(id, name, title, mistakes);

    html_lazy! {
        (kinds(typed, sources))
        @if on_map {
            (row(text_area(field("at_least", "at least"), &typed.at_least, "3, medium")))
        }
        @if with_people {
            (row(html_lazy! {
                @if with_ships {
                    (text_area(field("ships", "ships"), &typed.ships, "capital, black ops, Rhea"))
                }
                (text_area(
                    field("alliances", "of alliances"),
                    &typed.alliances,
                    "Minmatar Fleet Alliance, RUST",
                ))
                (text_area(
                    field("corporations", "or corporations"),
                    &typed.corporations,
                    "Pator Tech School",
                ))
                (text_area(field("pilots", "or pilots"), &typed.pilots, "Nova Diggem"))
            }))
        }
        @if sources.contains(&Source::Sites) {
            (row(text_area(
                field("sites", "sites named"),
                &typed.sites,
                "World Ark Assault Flashpoint, Stellar Observation Post",
            )))
        }
        @if places {
            (row(html_lazy! {
                (text_area(
                    field("places", "in"),
                    &typed.places,
                    "Delve, 4-HWWF, 1DQ1-A 7 ly, Jita 5 jumps",
                ))
                (text_area(field("exclude", "but not in systems"), &typed.exclude, "J5A-IX"))
            }))
        }
    }
}

fn text_area(field: Field, value: &str, placeholder: &str) -> impl ToHtml {
    html_lazy! {
        @let field = &field;
        (field.render(true, html_lazy! {
            textarea class={ (FIELD) " h-auto flex-none resize-y py-1.5" }
                id=(field.id)
                name=(field.name)
                rows="1"
                placeholder=(placeholder)
                maxlength=(MAX_TYPED)
                spellcheck="false"
                aria-invalid=[field.mistake.map(|_| "true")] { (value) }
        }))
    }
}

/// Renders a checkbox for each kind of event. If none are checked, all kinds match.
fn kinds(typed: &Typed, sources: &[Source]) -> impl ToHtml {
    html_lazy! {
        div class="flex flex-col gap-1.5" {
            @for source in Source::EVERY.into_iter().filter(|source| sources.contains(source)) {
                div class="flex flex-wrap items-baseline gap-x-4 gap-y-1" {
                    span class={ (LABEL) " w-16" } {
                        @if sources.len() > 1 { (source.place()) } @else { "what" }
                    }
                    @for kind in Kind::EVERY.into_iter().filter(|kind| kind.source() == source) {
                        label class="flex items-center gap-1.5 font-mono text-xs text-ink" {
                            input class="accent-accent"
                                type="checkbox"
                                name="kinds"
                                value=(kind.value())
                                checked[typed.kinds.contains(&kind)];
                            (kind.words())
                        }
                    }
                }
            }
        }
    }
}

pub fn row(fields: impl ToHtml) -> impl ToHtml {
    html_lazy! {
        div class="flex flex-wrap gap-3" { (fields) }
    }
}

/// What surrounds the control of a form, which are its label and any mistake in it.
pub struct Field<'a> {
    /// The id that the control has to have.
    pub id: String,
    pub name: &'a str,
    pub title: &'a str,
    pub mistake: Option<&'a str>,
}

impl<'a> Field<'a> {
    /// `form` is used as a prefix for the id.
    pub fn new(form: &str, name: &'a str, title: &'a str, mistakes: &'a Mistakes) -> Self {
        Field {
            id: format!("{form}-{name}"),
            name,
            title,
            mistake: mistakes.get(name),
        }
    }

    /// Renders the field with its label above and any mistake below `control`.
    ///
    /// If `grows` is set, it takes up the space that is left in its row.
    pub fn render(&self, grows: bool, control: impl ToHtml) -> impl ToHtml {
        let class = if grows {
            "flex min-w-48 flex-1 flex-col gap-1"
        } else {
            "flex flex-col gap-1"
        };

        html_lazy! {
            div class=(class) {
                label class=(LABEL) for=(self.id) { (self.title) }
                (control)
                @if let Some(mistake) = self.mistake {
                    p class="font-mono text-xs text-loss" { (mistake) }
                }
            }
        }
    }
}
