//! The form fields of a filter, which rules and the history pages share, and the query of a
//! history page.

use super::filters::{Kind, MAX_TYPED, Mistakes, Source, Typed};
use crate::App;
use crate::components::{FIELD, LABEL};
use gaud::{Attrs, Html, LazyText, component, html, text};
pub use shared::routes::wabbit::filter_fields::*;

/// Renders the fields that apply to `sources`, with the values in `typed` and any mistakes
/// below them.
///
/// `places` is whether to include the place fields, which make no sense on the page of a
/// single place. `id` is used as a prefix for the ids of the fields.
#[component]
pub fn render(
    cx: &App,
    typed: &Typed,
    mistakes: &Mistakes,
    sources: &[Source],
    places: bool,
    id: &str,
) -> Html {
    let on_map = sources.contains(&Source::Map);
    let with_ships = sources.contains(&Source::Grid);
    let with_people = with_ships || sources.contains(&Source::Local);

    html!(cx,
        @kinds(typed, sources)
        @if on_map {
            @row {
                @field[placeholder="3, medium"](
                    id, mistakes, "at_least", "at least", &typed.at_least,
                )
            }
        }
        @if with_ships || with_people {
            @row {
                @if with_ships {
                    @field[placeholder="capital, black ops, Rhea"](
                        id, mistakes, "ships", "ships", &typed.ships,
                    )
                }
                @field[placeholder="Minmatar Fleet Alliance, RUST"](
                    id, mistakes, "alliances", "of alliances", &typed.alliances,
                )
                @field[placeholder="Pator Tech School"](
                    id, mistakes, "corporations", "or corporations", &typed.corporations,
                )
                @field[placeholder="Nova Diggem"](
                    id, mistakes, "pilots", "or pilots", &typed.pilots,
                )
            }
        }
        @if sources.contains(&Source::Sites) {
            @row {
                @field[placeholder="World Ark Assault Flashpoint, Stellar Observation Post"](
                    id, mistakes, "sites", "sites named", &typed.sites,
                )
            }
        }
        @if places {
            @row {
                @field[placeholder="Delve, 4-HWWF, 1DQ1-A 7 ly, Jita 5 jumps"](
                    id, mistakes, "places", "in", &typed.places,
                )
                @field[placeholder="J5A-IX"](
                    id, mistakes, "exclude", "but not in systems", &typed.exclude,
                )
            }
        }
    )
}

/// Renders a field for text. `form` is used as a prefix for its id.
#[component]
fn field(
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
        @labelled(id, title, mistake, true) {
            textarea.<FIELD>.h-auto.flex-none.resize-y.py-1.5 #(id)
                name=(name)
                rows=1
                ..attrs
                maxlength=(MAX_TYPED)
                spellcheck="false"
                aria-invalid="true"[mistake.is_some()] { (value) }
        }
    )
}

/// Renders a checkbox for each kind of event. If none are checked, all kinds match.
#[component]
fn kinds(cx: &App, typed: &Typed, sources: &[Source]) -> Html {
    html!(cx,
        div.flex.flex-col.gap-1.5 {
            @for source in Source::EVERY.into_iter().filter(|source| sources.contains(source)) {
                div.flex.flex-wrap.items-baseline.gap-x-4.gap-y-1 {
                    span.<LABEL>.w-16 {
                        @if sources.len() > 1 { (source.place()) } @else { "what" }
                    }
                    @for kind in Kind::EVERY.into_iter().filter(|kind| kind.source() == source) {
                        label.flex.items-center.gap-1.5.font-mono.text-xs.text-ink {
                            input.accent-accent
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
    )
}

#[component]
pub fn row(cx: &App, fields: &Html) -> Html {
    html!(cx, div.flex.flex-wrap.gap-3 { (fields) })
}

/// Renders a field with its label above and any mistake below it.
///
/// `id` has to be the id of `control`. If `grows` is set, the field takes up the space that
/// is left in its row.
#[component]
pub fn labelled(
    cx: &App,
    id: LazyText,
    title: &str,
    mistake: Option<&str>,
    grows: bool,
    control: &Html,
) -> Html {
    html!(cx,
        div.flex.flex-col.gap-1.min-w-48[grows].flex-1[grows] {
            label.<LABEL> for=(id) { (title) }
            (control)
            @if let Some(mistake) = mistake {
                p.font-mono.text-xs.text-loss { (mistake) }
            }
        }
    )
}
