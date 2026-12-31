//! The form fields of a filter, which rules and the history pages share, and the query of a
//! history page.

use super::filters::{Kind, MAX_TYPED, Mistakes, Source, Typed};
use crate::components::{FIELD, LABEL};
use crate::prelude::*;
pub use shared::routes::wabbit::filter_fields::*;

/// Renders the fields that apply to `sources`, with the values in `typed` and any mistakes
/// below them.
///
/// `places` is whether to include the place fields, which make no sense on the page of a
/// single place. `id` is used as a prefix for the ids of the fields.
#[component]
pub fn filter_fields<'a>(
    typed: &'a Typed,
    mistakes: &'a Mistakes,
    sources: &'a [Source],
    places: bool,
    id: &'a str,
) -> impl Renderable {
    let on_map = sources.contains(&Source::Map);
    let with_ships = sources.contains(&Source::Grid);
    let with_people = with_ships || sources.contains(&Source::Local);

    maud! {
        Kinds typed=typed sources=sources;
        @if on_map {
            FieldRow {
                Field id=id mistakes=mistakes name="at_least" title="at least" value=(&typed.at_least)
                    placeholder="3, medium";
            }
        }
        @if with_people {
            FieldRow {
                @if with_ships {
                    Field id=id mistakes=mistakes name="ships" title="ships" value=(&typed.ships)
                        placeholder="capital, black ops, Rhea";
                }
                Field id=id mistakes=mistakes name="alliances" title="of alliances" value=(&typed.alliances)
                    placeholder="Minmatar Fleet Alliance, RUST";
                Field id=id mistakes=mistakes name="corporations" title="or corporations" value=(&typed.corporations)
                    placeholder="Pator Tech School";
                Field id=id mistakes=mistakes name="pilots" title="or pilots" value=(&typed.pilots)
                    placeholder="Nova Diggem";
            }
        }
        @if sources.contains(&Source::Sites) {
            FieldRow {
                Field id=id mistakes=mistakes name="sites" title="sites named" value=(&typed.sites)
                    placeholder="World Ark Assault Flashpoint, Stellar Observation Post";
            }
        }
        @if places {
            FieldRow {
                Field id=id mistakes=mistakes name="places" title="in" value=(&typed.places)
                    placeholder="Delve, 4-HWWF, 1DQ1-A 7 ly, Jita 5 jumps";
                Field id=id mistakes=mistakes name="exclude" title="but not in systems" value=(&typed.exclude)
                    placeholder="J5A-IX";
            }
        }
    }
}

#[component]
fn field<'a>(
    id: &'a str,
    mistakes: &'a Mistakes,
    name: &'a str,
    title: &'a str,
    value: &'a str,
    placeholder: &'a str,
) -> impl Renderable {
    let mistake = mistakes.get(name);

    maud! {
        Labelled id=(attribute! { (id) "-" (name) }) title=title mistake=mistake grows=true {
            textarea class={ (FIELD) " h-auto flex-none resize-y py-1.5" }
                id={ (id) "-" (name) }
                name=(name)
                rows=1
                placeholder=(placeholder)
                maxlength=(MAX_TYPED)
                spellcheck="false"
                aria-invalid=[mistake.map(|_| "true")] { (value) }
        }
    }
}

/// Renders a checkbox for each kind of event. If none are checked, all kinds match.
#[component]
fn kinds<'a>(typed: &'a Typed, sources: &'a [Source]) -> impl Renderable {
    maud! {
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

#[component]
pub fn field_row<R: Renderable>(children: &R) -> impl Renderable {
    maud! { div class="flex flex-wrap gap-3" { (children) } }
}

/// Renders a field with its label above and any mistake below it.
///
/// `id` has to be the id of the control, which is the children. If `grows` is set, the field
/// takes up the space that is left in its row.
#[component]
pub fn labelled<'a, I: Renderable<AttributeValue>, R: Renderable>(
    id: &I,
    title: &'a str,
    mistake: Option<&'a str>,
    grows: bool,
    children: &R,
) -> impl Renderable {
    maud! {
        div class=(if grows { "flex min-w-48 flex-1 flex-col gap-1" } else { "flex flex-col gap-1" }) {
            label class=(LABEL) for=(id) { (title) }
            (children)
            @if let Some(mistake) = mistake {
                p class="font-mono text-xs text-loss" { (mistake) }
            }
        }
    }
}
