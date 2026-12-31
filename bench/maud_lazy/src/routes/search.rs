//! The search dropdown in the page header.

use crate::components::{self, Icon};
use maud::{ToHtml, html_lazy};
pub use shared::routes::search::*;

const RESULT_ICON: u32 = 32;

const FRAME: &str = "border border-line-strong bg-surface shadow-[0_12px_24px_rgba(0,0,0,.6)]";

/// Renders the contents of the dropdown, which are empty for an empty query.
pub fn result_list(search: &Search) -> impl ToHtml {
    let query = search.query.trim();
    let valid = |c: char| c.is_ascii_alphanumeric() || " -'.".contains(c);

    html_lazy! {
        @if query.is_empty() {
        } @else if !query.chars().all(valid) {
            (message("Names only contain letters, digits, spaces and - ' ."))
        } @else if search.items.is_empty() {
            (message("No matches."))
        } @else {
            ul class=(FRAME) {
                @for (index, item) in search.items.iter().enumerate() {
                    li class="border-b border-line-soft last:border-0" { (result(item, index == 0)) }
                }
            }
        }
    }
}

fn message(text: &str) -> impl ToHtml {
    html_lazy! {
        div class={ (FRAME) " px-2.5 py-1.5 text-ink-muted" } { (text) }
    }
}

/// Renders a result.
///
/// Enter opens the active one. It starts as the first one, and the script moves it with the
/// arrow keys and the mouse.
fn result(item: &Item, active: bool) -> impl ToHtml {
    html_lazy! {
        a class="flex items-center gap-2.5 px-2.5 py-1 data-active:bg-line"
            href={ "/" (item.kind.path()) "/" (item.id) }
            data-active[active] {
            (picture(item))
            span class="min-w-0 grow truncate font-medium text-ink-strong" { (item.name) }
            @if item.closed {
                (components::gone_tag(match item.kind {
                    Kind::Character => "deleted",
                    _ => "closed",
                }))
            }
            span class="font-mono text-[11px] text-ink-muted" { (item.kind.text()) }
        }
    }
}

fn picture(item: &Item) -> impl ToHtml {
    let icon = match item.kind {
        Kind::Character => Some(Icon::character(item.id)),
        // Faction logos are served from the corporation image route.
        Kind::Corporation | Kind::Faction => Some(Icon::corporation(item.id)),
        Kind::Alliance => Some(Icon::alliance(item.id)),
        Kind::Ship => Some(Icon::of_type(item.id)),
        _ => None,
    };
    html_lazy! {
        @match icon {
            Some(icon) => (components::icon(icon, RESULT_ICON)),
            None => (components::blank(RESULT_ICON)),
        }
    }
}
