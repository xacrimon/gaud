//! Building blocks for the short lists of wabbit: the form that adds an entry, the table, and
//! the button on each row.

use crate::App;
use crate::components::{FIELD, LABEL, SUBMIT};
use gaud::{Html, Node, component, html};

pub const CELL: &str = "px-4 py-1.5 text-left font-mono text-xs";

/// Renders a form whose response replaces `target`.
///
/// `problems` are the error statuses whose response should be swapped in as well, since it
/// contains the reason. `reset` clears the form on success.
#[component]
pub fn posting(
    cx: &App,
    post: &str,
    target: &str,
    class: Option<&str>,
    problems: &[u16],
    reset: bool,
    content: &Html,
) -> Html {
    html!(cx,
        form class=[class]
            "hx-on::after:request"=[reset.then_some("if (ctx.response.status < 400) this.reset()")]
            // The name of an attribute can't be made up while rendering, so these are the
            // statuses that the forms of the section answer with.
            hx-status:409=[problems.contains(&409).then_some("swap:outerHTML")]
            hx-status:422=[problems.contains(&422).then_some("swap:outerHTML")]
            hx-status:502=[problems.contains(&502).then_some("swap:outerHTML")]
            hx-post=(post)
            hx-target=(target)
            hx-swap="outerHTML" { (content) }
    )
}

/// Renders the message a form shows if it fails and the response has no reason in it.
#[component]
pub fn failure(cx: &App, why: &str) -> Html {
    html!(cx,
        template data-failure {
            p class="px-4 py-3 font-mono text-xs text-loss" { (why) }
        }
    )
}

/// The classes of a form above a list.
pub const ADDING: &str = "flex flex-col gap-1.5 border-b border-line px-4 py-3";

/// A form with a single text field that adds an entry to the list in `target`.
pub struct AddForm<'a> {
    pub post: &'a str,
    pub target: &'a str,
    pub name: &'a str,
    pub title: &'a str,
    pub placeholder: &'a str,
    pub max_length: u32,
    pub submit: &'a str,
    /// See `failure`.
    pub on_failure: &'a str,
    /// See `posting`.
    pub problems: &'a [u16],
}

#[component]
pub fn add_form(cx: &App, form: &AddForm<'_>) -> Html {
    let id = format!("{}-{}", form.target.trim_start_matches('#'), form.name);

    html!(cx,
        @posting(form.post, form.target, Some(ADDING), form.problems, true) {
            @failure(form.on_failure)
            label class=<LABEL> for=(id) { (form.title) }
            div class="flex max-w-md gap-1.5" {
                input class=<FIELD>
                    id=(id)
                    type="text"
                    name=(form.name)
                    placeholder=(form.placeholder)
                    maxlength=(form.max_length)
                    pattern=r".*\S.*"
                    autocomplete="off"
                    required;
                button class=<SUBMIT> type="submit" { (form.submit) }
            }
        }
    )
}

/// Renders the reason an entry couldn't be added, which is shown above the list.
#[component]
pub fn problem(cx: &App, why: Option<&str>) -> Html {
    html!(cx,
        @if let Some(why) = why {
            p class="border-b border-line px-4 py-3 font-mono text-xs text-loss" { (why) }
        }
    )
}

#[component]
pub fn table_of(cx: &App, headings: &[&str], rows: &Html) -> Html {
    html!(cx,
        table class="w-full" {
            thead {
                tr class="border-b border-line" {
                    @for heading in headings {
                        th class={ "px-4 py-1.5 text-left " <LABEL> } { (heading) }
                    }
                }
            }
            tbody { (rows) }
        }
    )
}

/// Renders a table row, with the action in the last cell.
#[component]
pub fn row(cx: &App, name: Node, cells: &[Node], action: Option<&Html>) -> Html {
    html!(cx,
        tr class="border-b border-line-soft" {
            td class={ <CELL> " wrap-anywhere text-ink-strong" } { (name) }
            @for cell in cells {
                td class={ <CELL> " text-ink-muted" } { (cell) }
            }
            @if let Some(action) = &action {
                td class="px-4 py-1.5 text-right" { (action) }
            }
        }
    )
}

/// Renders a button that posts and replaces `target` with the response.
///
/// If `confirm` is given, the user is asked to confirm it first.
#[component]
pub fn action(cx: &App, name: &str, post: &str, target: &str, confirm: Option<&str>) -> Html {
    html!(cx,
        button."font-mono text-xs text-ink-muted"."hover:text-accent"[confirm.is_none()]."hover:text-loss"[confirm.is_some()]
            type="button"
            hx-post=(post)
            hx-target=(target)
            hx-swap="outerHTML"
            hx-confirm=[confirm] { (name) }
    )
}
