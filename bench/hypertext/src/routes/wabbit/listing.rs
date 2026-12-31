//! Building blocks for the short lists of wabbit: the form that adds an entry, the table, and
//! the button on each row.

use crate::components::{FIELD, LABEL, SUBMIT};
use crate::prelude::*;
pub use shared::routes::wabbit::listing::{ADDING, CELL};

/// Renders a form whose response replaces the element with the ID `target`.
///
/// `problems` are the error statuses whose response should be swapped in as well, since it
/// contains the reason. `reset` clears the form on success.
#[component]
pub fn posting<'a, P: Renderable<AttributeValue>, R: Renderable>(
    post: &P,
    target: &'a str,
    class: Option<&'a str>,
    problems: &'a [u16],
    reset: bool,
    children: &R,
) -> impl Renderable {
    maud! {
        form class=[class]
            hx-on::after:request=[reset.then_some("if (ctx.response.status < 400) this.reset()")]
            // The name of an attribute can't be made up while rendering, so these are the
            // statuses that the forms of the section answer with.
            hx-status:409=[problems.contains(&409).then_some("swap:outerHTML")]
            hx-status:422=[problems.contains(&422).then_some("swap:outerHTML")]
            hx-status:502=[problems.contains(&502).then_some("swap:outerHTML")]
            hx-post=(post)
            hx-target={ "#" (target) }
            hx-swap="outerHTML" { (children) }
    }
}

/// Renders the message a form shows if it fails and the response has no reason in it.
#[component]
pub fn failure<'a>(why: &'a str) -> impl Renderable {
    maud! {
        template data-failure {
            p class="px-4 py-3 font-mono text-xs text-loss" { (why) }
        }
    }
}

/// A form with a single text field that adds an entry to the list in `target`.
#[derive(Renderable)]
#[maud(
    Posting post=(self.post) target=(self.target) class=(Some(ADDING)) problems=(self.problems) reset=true {
        Failure why=(self.on_failure);
        label class=(LABEL) for={ (self.target) "-" (self.name) } { (self.title) }
        div class="flex max-w-md gap-1.5" {
            input class=(FIELD)
                id={ (self.target) "-" (self.name) }
                type="text"
                name=(self.name)
                placeholder=(self.placeholder)
                maxlength=(self.max_length)
                pattern=r".*\S.*"
                autocomplete="off"
                required;
            button class=(SUBMIT) type="submit" { (self.submit) }
        }
    }
)]
pub struct AddForm<'a> {
    pub post: &'a str,
    pub target: &'a str,
    pub name: &'a str,
    pub title: &'a str,
    pub placeholder: &'a str,
    pub max_length: u32,
    pub submit: &'a str,
    /// See `Failure`.
    pub on_failure: &'a str,
    /// See `Posting`.
    pub problems: &'a [u16],
}

/// Renders the reason an entry couldn't be added, which is shown above the list.
#[component]
pub fn problem<'a>(why: Option<&'a str>) -> impl Renderable {
    maud! {
        @if let Some(why) = why {
            p class="border-b border-line px-4 py-3 font-mono text-xs text-loss" { (why) }
        }
    }
}

#[component]
pub fn table<'a, R: Renderable>(headings: &'a [&'a str], children: &R) -> impl Renderable {
    maud! {
        table class="w-full" {
            thead {
                tr class="border-b border-line" {
                    @for heading in headings {
                        th class={ "px-4 py-1.5 text-left " (LABEL) } { (heading) }
                    }
                }
            }
            tbody { (children) }
        }
    }
}

/// Renders a table row, which is made of a `Name`, then `Cell`s, then
/// possibly a `Last` one.
#[component]
pub fn row<R: Renderable>(children: &R) -> impl Renderable {
    maud! { tr class="border-b border-line-soft" { (children) } }
}

/// Renders the first cell of a `Row`, which says what the row is about.
#[component]
pub fn name<R: Renderable>(children: &R) -> impl Renderable {
    maud! { td class={ (CELL) " wrap-anywhere text-ink-strong" } { (children) } }
}

#[component]
pub fn cell<R: Renderable>(children: &R) -> impl Renderable {
    maud! { td class={ (CELL) " text-ink-muted" } { (children) } }
}

/// Renders the cell at the end of a `Row` that its `Action` is in.
#[component]
pub fn last<R: Renderable>(children: &R) -> impl Renderable {
    maud! { td class="px-4 py-1.5 text-right" { (children) } }
}

/// Renders a button that posts and replaces `target` with the response.
///
/// If `confirm` is given, the user is asked to confirm it first.
#[component]
pub fn action<'a, P: Renderable<AttributeValue>, C: Renderable<AttributeValue>>(
    name: &'a str,
    post: &P,
    target: &'a str,
    confirm: &Option<C>,
) -> impl Renderable {
    maud! {
        button."font-mono text-xs text-ink-muted"."hover:text-accent"[confirm.is_none()]."hover:text-loss"[confirm.is_some()]
            type="button"
            hx-post=(post)
            hx-target={ "#" (target) }
            hx-swap="outerHTML"
            hx-confirm=[confirm] { (name) }
    }
}
