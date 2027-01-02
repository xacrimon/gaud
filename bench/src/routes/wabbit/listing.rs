//! Building blocks for the short lists of wabbit: the form that adds an entry, the table, and
//! the button on each row.

use crate::App;
use crate::components::{FIELD, LABEL, SUBMIT};
use gaud::{Attrs, Escaped, Html, LazyText, attrs, component, escaped, html, text};
pub use shared::routes::wabbit::listing::*;

pub const CELL: Escaped = escaped!("px-4 py-1.5 text-left font-mono text-xs");

/// What a form above a list looks like, for the `[ ]` of a `posting`.
pub const ADDING: Attrs<'static> = attrs!(.flex.flex-col.gap-1.5.border-b.border-line.px-4.py-3);

/// Renders a form whose response replaces the element with the ID `target`.
///
/// `problems` are the error statuses whose response should be swapped in as well, since it
/// contains the reason. `reset` clears the form on success.
#[component]
pub fn posting(
    cx: &App,
    attrs: Attrs,
    post: LazyText,
    target: &str,
    problems: &[u16],
    reset: bool,
    content: &Html,
) -> Html {
    html!(cx,
        form ..attrs
            "hx-on::after:request"="if (ctx.response.status < 400) this.reset()"[reset]
            // The name of an attribute can't be made up while rendering, so these are the
            // statuses that the forms of the section answer with.
            hx-status:409="swap:outerHTML"[problems.contains(&409)]
            hx-status:422="swap:outerHTML"[problems.contains(&422)]
            hx-status:502="swap:outerHTML"[problems.contains(&502)]
            hx-post=(post)
            hx-target={ "#" (target) }
            hx-swap="outerHTML" { (content) }
    )
}

/// Renders the message a form shows if it fails and the response has no reason in it.
#[component]
pub fn failure(cx: &App, why: &str) -> Html {
    html!(cx,
        template data-failure {
            p.px-4.py-3.font-mono.text-xs.text-loss { (why) }
        }
    )
}

#[component]
pub fn add_form(cx: &App, form: &AddForm<'_>) -> Html {
    html!(cx,
        @let id = text!((form.target) "-" (form.name));
        @posting[..ADDING](&form.post, form.target, form.problems, true) {
            @failure(form.on_failure)
            label.<LABEL> for=(id) { (form.title) }
            div.flex.max-w-md.gap-1.5 {
                input.<FIELD> #(id)
                    type="text"
                    name=(form.name)
                    placeholder=(form.placeholder)
                    maxlength=(form.max_length)
                    pattern=r".*\S.*"
                    autocomplete="off"
                    required;
                button.<SUBMIT> type="submit" { (form.submit) }
            }
        }
    )
}

/// Renders the reason an entry couldn't be added, which is shown above the list.
#[component]
pub fn problem(cx: &App, why: Option<&str>) -> Html {
    html!(cx,
        @if let Some(why) = why {
            p.border-b.border-line.px-4.py-3.font-mono.text-xs.text-loss { (why) }
        }
    )
}

#[component]
pub fn table_of(cx: &App, headings: &[&str], rows: &Html) -> Html {
    html!(cx,
        table.w-full {
            thead {
                tr.border-b.border-line {
                    @for heading in headings {
                        th.px-4.py-1.5.text-left.<LABEL> { (heading) }
                    }
                }
            }
            tbody { (rows) }
        }
    )
}

/// Renders a table row, which is made of a `name`, then `cell`s, then
/// possibly a `last` one.
#[component]
pub fn row(cx: &App, cells: &Html) -> Html {
    html!(cx, tr.border-b.border-line-soft { (cells) })
}

/// Renders the first cell of a `row`, which says what the row is about.
#[component]
pub fn name(cx: &App, name: &Html) -> Html {
    html!(cx, td.<CELL>.wrap-anywhere.text-ink-strong { (name) })
}

#[component]
pub fn cell(cx: &App, attrs: Attrs, content: &Html) -> Html {
    html!(cx, td.<CELL>.text-ink-muted ..attrs { (content) })
}

/// Renders the cell at the end of a `row` that its `action` is in.
#[component]
pub fn last(cx: &App, action: &Html) -> Html {
    html!(cx, td.px-4.py-1.5.text-right { (action) })
}

/// Renders a button that posts and replaces `target` with the response.
///
/// If `confirm` is given, the user is asked to confirm it first.
#[component]
pub fn action(
    cx: &App,
    name: &str,
    post: LazyText,
    target: &str,
    confirm: Option<LazyText>,
) -> Html {
    html!(cx,
        button.font-mono.text-xs.text-ink-muted
            .@if confirm.is_none() { "hover:text-accent" } @else { "hover:text-loss" }
            type="button"
            hx-post=(post)
            hx-target={ "#" (target) }
            hx-swap="outerHTML"
            hx-confirm=[confirm] { (name) }
    )
}
