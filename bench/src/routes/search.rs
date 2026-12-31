//! The search dropdown in the page header.

use crate::App;
use crate::components::{self, Icon};
use gaud::{Escaped, Html, component, escaped, html};
pub use shared::routes::search::*;

const RESULT_ICON: u32 = 32;

const FRAME: Escaped =
    escaped!("border border-line-strong bg-surface shadow-[0_12px_24px_rgba(0,0,0,.6)]");

/// Renders the contents of the dropdown, which are empty for an empty query.
pub fn result_list<'a>(cx: &'a App, search: &'a Search) -> Html<'a> {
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
                            @components::gone_tag(match item.kind {
                                Kind::Character => "deleted",
                                _ => "closed",
                            })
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
