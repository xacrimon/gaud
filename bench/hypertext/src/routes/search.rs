//! The search dropdown in the page header.

use crate::components::{Blank, GoneTag, Icon, IconImage};
use crate::prelude::*;
pub use shared::routes::search::*;

const RESULT_ICON: u32 = 32;

const FRAME: &str = "border border-line-strong bg-surface shadow-[0_12px_24px_rgba(0,0,0,.6)]";

/// Renders the contents of the dropdown, which are empty for an empty query.
pub fn result_list(search: &Search) -> impl Renderable {
    let query = search.query.trim();
    let valid = |c: char| c.is_ascii_alphanumeric() || " -'.".contains(c);

    maud! {
        @if !query.chars().all(valid) {
            Message { "Names only contain letters, digits, spaces and - ' ." }
        } @else if !query.is_empty() && search.items.is_empty() {
            Message { "No matches." }
        } @else if !query.is_empty() {
            ul class=(FRAME) {
                @for (index, item) in search.items.iter().enumerate() {
                    li class="border-b border-line-soft last:border-0" {
                        // Enter opens the active row. It starts as the first one, and the script
                        // moves it with the arrow keys and the mouse.
                        a class="flex items-center gap-2.5 px-2.5 py-1 data-active:bg-line"
                            href={ "/" (item.kind.path()) "/" (item.id) }
                            data-active[index == 0] {
                            Picture item=item;
                            span class="min-w-0 grow truncate font-medium text-ink-strong" { (item.name) }
                            @if item.closed {
                                GoneTag how=(if item.kind == Kind::Character { "deleted" } else { "closed" });
                            }
                            span class="font-mono text-[11px] text-ink-muted" { (item.kind.text()) }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn message<R: Renderable>(children: &R) -> impl Renderable {
    maud! { div class={ (FRAME) " px-2.5 py-1.5 text-ink-muted" } { (children) } }
}

#[component]
fn picture<'a>(item: &'a Item) -> impl Renderable {
    let icon = match item.kind {
        Kind::Character => Some(Icon::character(item.id)),
        // Faction logos are served from the corporation image route.
        Kind::Corporation | Kind::Faction => Some(Icon::corporation(item.id)),
        Kind::Alliance => Some(Icon::alliance(item.id)),
        Kind::Ship => Some(Icon::of_type(item.id)),
        _ => None,
    };
    maud! {
        @if let Some(icon) = icon {
            IconImage icon=icon px=RESULT_ICON;
        } @else {
            Blank px=RESULT_ICON;
        }
    }
}
