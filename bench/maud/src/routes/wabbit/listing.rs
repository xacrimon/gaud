//! Building blocks for the short lists of wabbit: the form that adds an entry, the table, and
//! the button on each row.

use crate::components::{FIELD, LABEL, SUBMIT};
use maud::{Html, ToHtml, html};
pub use shared::routes::wabbit::listing::*;
use std::fmt::Arguments;

/// Renders a form whose response replaces the element with the ID `target`.
///
/// `problems` are the error statuses whose response should be swapped in as well, since it
/// contains the reason. `reset` clears the form on success.
pub fn posting(
    post: Arguments<'_>,
    target: &str,
    class: Option<&str>,
    problems: &[u16],
    reset: bool,
    content: Html,
) -> Html {
    let swap = |status| problems.contains(&status).then_some("swap:outerHTML");

    html! {
        form class=[class]
            hx-on::after:request=[reset.then_some("if (ctx.response.status < 400) this.reset()")]
            // The name of an attribute can't be made up while rendering, so these are the
            // statuses that the forms of the section answer with.
            hx-status:409=[swap(409)]
            hx-status:422=[swap(422)]
            hx-status:502=[swap(502)]
            hx-post=(post)
            hx-target={ "#" (target) }
            hx-swap="outerHTML" { (content) }
    }
}

/// Renders the message a form shows if it fails and the response has no reason in it.
pub fn failure(why: &str) -> Html {
    html! {
        template data-failure {
            p class="px-4 py-3 font-mono text-xs text-loss" { (why) }
        }
    }
}

pub fn add_form(form: &AddForm<'_>) -> Html {
    let id = format!("{}-{}", form.target, form.name);
    let fields = html! {
        (failure(form.on_failure))
        label class=(LABEL) for=(id) { (form.title) }
        div class="flex max-w-md gap-1.5" {
            input class=(FIELD)
                id=(id)
                type="text"
                name=(form.name)
                placeholder=(form.placeholder)
                maxlength=(form.max_length)
                pattern=r".*\S.*"
                autocomplete="off"
                required;
            button class=(SUBMIT) type="submit" { (form.submit) }
        }
    };

    let post = format_args!("{}", form.post);
    posting(post, form.target, Some(ADDING), form.problems, true, fields)
}

/// Renders the reason an entry couldn't be added, which is shown above the list.
pub fn problem(why: Option<&str>) -> Html {
    html! {
        @if let Some(why) = why {
            p class="border-b border-line px-4 py-3 font-mono text-xs text-loss" { (why) }
        }
    }
}

pub fn table_of(headings: &[&str], rows: Html) -> Html {
    html! {
        table class="w-full" {
            thead {
                tr class="border-b border-line" {
                    @for heading in headings {
                        th class={ "px-4 py-1.5 text-left " (LABEL) } { (heading) }
                    }
                }
            }
            tbody { (rows) }
        }
    }
}

/// Renders a table row, which is made of a `name`, then `cell`s, then
/// possibly a `last` one.
pub fn row(cells: Html) -> Html {
    html! {
        tr class="border-b border-line-soft" { (cells) }
    }
}

/// Renders the first cell of a `row`, which says what the row is about.
pub fn name(name: impl ToHtml) -> Html {
    html! {
        td class={ (CELL) " wrap-anywhere text-ink-strong" } { (name) }
    }
}

pub fn cell(content: impl ToHtml) -> Html {
    html! {
        td class={ (CELL) " text-ink-muted" } { (content) }
    }
}

/// Renders the cell at the end of a `row` that its `action` is in.
pub fn last(action: Html) -> Html {
    html! {
        td class="px-4 py-1.5 text-right" { (action) }
    }
}

/// Renders a button that posts and replaces `target` with the response.
///
/// If `confirm` is given, the user is asked to confirm it first.
pub fn action(
    name: &str,
    post: Arguments<'_>,
    target: &str,
    confirm: Option<Arguments<'_>>,
) -> Html {
    let hover = match confirm {
        None => "hover:text-accent",
        Some(_) => "hover:text-loss",
    };

    html! {
        button class={ "font-mono text-xs text-ink-muted " (hover) }
            type="button"
            hx-post=(post)
            hx-target={ "#" (target) }
            hx-swap="outerHTML"
            hx-confirm=[confirm] { (name) }
    }
}
