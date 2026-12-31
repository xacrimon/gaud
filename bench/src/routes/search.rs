//! The search dropdown in the page header.

use crate::components::{self, Icon};
use crate::data::{Rng, Universe};
use crate::{App, Page, Who};
use gaud::{Html, component, html};

const RESULT_ICON: u32 = 32;

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Killmail,
    Character,
    Corporation,
    Alliance,
    Faction,
    Ship,
    Group,
    System,
    Region,
}

impl Kind {
    fn text(self) -> &'static str {
        match self {
            Kind::Killmail => "killmail",
            Kind::Character => "character",
            Kind::Corporation => "corporation",
            Kind::Alliance => "alliance",
            Kind::Faction => "faction",
            Kind::Ship => "ship",
            Kind::Group => "group",
            Kind::System => "system",
            Kind::Region => "region",
        }
    }

    /// Returns the first path segment of the page for a result.
    fn path(self) -> &'static str {
        match self {
            Kind::Killmail => "kill",
            kind => kind.text(),
        }
    }
}

pub struct Item {
    id: u64,
    kind: Kind,
    name: String,
    /// Set for an alliance or corporation that no longer exists.
    closed: bool,
}

pub struct Search {
    query: String,
    items: Vec<Item>,
}

const FRAME: &str = "border border-line-strong bg-surface shadow-[0_12px_24px_rgba(0,0,0,.6)]";

/// Renders the contents of the dropdown, which are empty for an empty query.
fn result_list<'a>(cx: &'a App, search: &'a Search) -> Html<'a> {
    let query = search.query.trim();
    if query.is_empty() {
        return html!(cx,);
    }

    let valid = |c: char| c.is_ascii_alphanumeric() || " -'.".contains(c);
    if !query.chars().all(valid) {
        return html!(cx,
            div class={ <FRAME> " px-2.5 py-1.5 text-ink-muted" } {
                "Names only contain letters, digits, spaces and - ' ."
            }
        );
    }

    if search.items.is_empty() {
        return html!(cx, div class={ <FRAME> " px-2.5 py-1.5 text-ink-muted" } { "No matches." });
    }

    html!(cx,
        ul class=<FRAME> {
            @for (index, item) in search.items.iter().enumerate() {
                li class="border-b border-line-soft last:border-0" {
                    // Enter opens the active row. It starts as the first one, and the script
                    // moves it with the arrow keys and the mouse.
                    a class="flex items-center gap-2.5 px-2.5 py-1 data-active:bg-line"
                        href={ "/" (item.kind.path()) "/" (item.id) }
                        data-active[index == 0] {
                        @picture(item)
                        span class="min-w-0 grow truncate font-medium text-ink-strong" { (item.name) }
                        @if item.closed {
                            @if item.kind == Kind::Character {
                                @components::deleted_tag()
                            } @else {
                                @components::closed_tag()
                            }
                        }
                        span class="font-mono text-[11px] text-ink-muted" { (item.kind.text()) }
                    }
                }
            }
        }
    )
}

#[component]
fn picture(cx: &App, item: &Item) -> Html {
    html!(cx,
        @match item.kind {
            Kind::Character => @components::icon(Icon::character(item.id), RESULT_ICON),
            // Faction logos are served from the corporation image route.
            Kind::Corporation | Kind::Faction => {
                @components::icon(Icon::corporation(item.id), RESULT_ICON)
            }
            Kind::Alliance => @components::icon(Icon::alliance(item.id), RESULT_ICON),
            Kind::Ship => @components::icon(Icon::of_type(item.id), RESULT_ICON),
            _ => @components::blank(RESULT_ICON),
        }
    )
}

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let rng = &mut Rng::new(100);
    let mut items = vec![
        Item {
            id: universe.ships[7].named.id,
            kind: Kind::Ship,
            name: universe.ships[7].named.name.clone(),
            closed: false,
        },
        Item {
            id: universe.systems[40].id,
            kind: Kind::System,
            name: universe.systems[40].name.clone(),
            closed: false,
        },
        Item {
            id: universe.ships[7].group.id,
            kind: Kind::Group,
            name: universe.ships[7].group.name.clone(),
            closed: false,
        },
    ];
    for at in 0..4 {
        let pilot = universe.pilot(rng);
        items.push(Item {
            id: pilot.character.id,
            kind: Kind::Character,
            name: pilot.character.name.clone(),
            closed: at == 3,
        });
    }
    for at in 0..2 {
        let corporation = universe.corporation(rng);
        items.push(Item {
            id: corporation.named.id,
            kind: Kind::Corporation,
            name: corporation.named.name.clone(),
            closed: at == 1,
        });
    }
    items.push(Item {
        id: universe.alliances[4].id,
        kind: Kind::Alliance,
        name: universe.alliances[4].name.clone(),
        closed: false,
    });

    let found = Search {
        query: "ha".to_owned(),
        items,
    };
    let nothing = Search {
        query: "zzyzx".to_owned(),
        items: Vec::new(),
    };
    let route = "/_/search/results";
    pages.push(Page::new(
        "search_results",
        route,
        Who::Anonymous,
        found,
        result_list,
    ));
    pages.push(Page::new(
        "search_without_matches",
        route,
        Who::Anonymous,
        nothing,
        result_list,
    ));
}
