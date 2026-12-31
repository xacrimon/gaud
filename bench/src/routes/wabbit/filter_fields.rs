//! The form fields of a filter, which rules and the history pages share, and the query of a
//! history page.

use super::filters::{self, Kind, MAX_TYPED, Mistakes, Source, Typed};
use super::paging::{self, Scrolled};
use crate::App;
use crate::components::{FIELD, LABEL};
use gaud::{Html, LazyText, component, html};

/// The query of a history page, which has a filter, a period and a page.
#[derive(Clone, Default, Debug)]
pub struct Asked {
    pub scrolled: Scrolled,
    pub typed: Typed,
    /// The error message for each invalid field of `typed`.
    pub mistakes: Mistakes,
}

impl Asked {
    /// Returns the URL of the first page with the same filter and period at `path`, with the
    /// fields in `other` replaced.
    pub fn link(&self, path: &str, other: &[(&str, &str)]) -> String {
        let typed = &self.typed;
        let period = &self.scrolled.period;
        let mut fields = vec![
            ("at_least", typed.at_least.as_str()),
            ("ships", &typed.ships),
            ("alliances", &typed.alliances),
            ("corporations", &typed.corporations),
            ("pilots", &typed.pilots),
            ("places", &typed.places),
            ("exclude", &typed.exclude),
            ("sites", &typed.sites),
            ("from", &period.since),
            ("until", &period.until),
        ];
        for kind in typed.kinds.iter().rev() {
            fields.insert(0, ("kinds", kind.value()));
        }
        for (name, value) in other {
            match fields.iter_mut().find(|(field, _)| field == name) {
                Some(field) => field.1 = value,
                None => fields.push((name, value)),
            }
        }
        paging::link(path, &fields)
    }

    pub fn is_everything(&self) -> bool {
        self.link("", &[]).is_empty()
    }
}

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
                @field(id, mistakes, "at_least", "at least", &typed.at_least, "3, medium")
            }
        }
        @if with_ships || with_people {
            @row {
                @if with_ships {
                    @field(id, mistakes, "ships", "ships", &typed.ships, "capital, black ops, Rhea")
                }
                @field(id, mistakes, "alliances", "of alliances", &typed.alliances, "Minmatar Fleet Alliance, RUST")
                @field(id, mistakes, "corporations", "or corporations", &typed.corporations, "Pator Tech School")
                @field(id, mistakes, "pilots", "or pilots", &typed.pilots, "Nova Diggem")
            }
        }
        @if sources.contains(&Source::Sites) {
            @row {
                @field(id, mistakes, "sites", "sites named", &typed.sites,
                    "World Ark Assault Flashpoint, Stellar Observation Post")
            }
        }
        @if places {
            @row {
                @field(id, mistakes, "places", "in", &typed.places, "Delve, 4-HWWF, 1DQ1-A 7 ly, Jita 5 jumps")
                @field(id, mistakes, "exclude", "but not in systems", &typed.exclude, "J5A-IX")
            }
        }
    )
}

#[component]
fn field(
    cx: &App,
    id: &str,
    mistakes: &Mistakes,
    name: &str,
    title: &str,
    value: &str,
    placeholder: &str,
) -> Html {
    let id = format!("{id}-{name}");
    let mistake = mistakes.get(name);

    html!(cx,
        @labelled(&id, title, mistake, true) {
            textarea class={ <FIELD> " h-auto flex-none resize-y py-1.5" }
                id=(id)
                name=(name)
                rows=1
                placeholder=(placeholder)
                maxlength=(MAX_TYPED)
                spellcheck="false"
                aria-invalid=[mistake.map(|_| "true")] { (value) }
        }
    )
}

/// Renders a checkbox for each kind of event. If none are checked, all kinds match.
#[component]
fn kinds(cx: &App, typed: &Typed, sources: &[Source]) -> Html {
    html!(cx,
        div class="flex flex-col gap-1.5" {
            @for source in Source::EVERY.into_iter().filter(|source| sources.contains(source)) {
                div class="flex flex-wrap items-baseline gap-x-4 gap-y-1" {
                    span class={ <LABEL> " w-16" } {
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
    )
}

#[component]
pub fn row(cx: &App, fields: &Html) -> Html {
    html!(cx, div class="flex flex-wrap gap-3" { (fields) })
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
        div class=(if grows { "flex min-w-48 flex-1 flex-col gap-1" } else { "flex flex-col gap-1" }) {
            label class=<LABEL> for=(id) { (title) }
            (control)
            @if let Some(mistake) = mistake {
                p class="font-mono text-xs text-loss" { (mistake) }
            }
        }
    )
}

/// Makes up a filter with a few fields filled in, for the pages that show one.
pub fn example(kinds: &[filters::Kind]) -> Typed {
    Typed {
        kinds: kinds.to_vec(),
        alliances: "Cobalt Federation, Jade <Pact>".to_owned(),
        places: "Ashen Reach, Belcor 5 jumps".to_owned(),
        ..Typed::default()
    }
}
