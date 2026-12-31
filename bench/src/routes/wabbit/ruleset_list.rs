//! The page with all rulesets and the viewer's webhooks.

use super::frame;
use super::{addresses, desktop, listing};
use crate::components::{self, FIELD, LABEL, SUBMIT};
use crate::{App, fmt};
use gaud::{Html, component, html, text};
pub use shared::routes::wabbit::ruleset_list::*;

pub fn show<'a>(cx: &'a App, data: &'a Rulesets) -> Html<'a> {
    html!(cx, @frame::page(&data.frame) { @render(&data.found, &data.own) })
}

pub fn webhook_refused<'a>(cx: &'a App, data: &'a Rulesets) -> Html<'a> {
    html!(cx, @webhooks_listed(&data.own, data.problem))
}

#[component]
fn render(cx: &App, found: &[Ruleset], own: &[Webhook]) -> Html {
    html!(cx,
        @components::section_head("rulesets") {
            @components::note { "rules that decide what you get alerts for" }
            @components::actions { @desktop::test_button() }
        }
        @listing::add_form(&listing::AddForm {
            post: addresses::RULESETS,
            target: "wabbit-rulesets",
            name: "name",
            title: "new ruleset",
            placeholder: "home defence",
            max_length: MAX_NAME,
            submit: "create",
            on_failure: "Could not create that ruleset.",
            problems: &[],
        })
        @listed(found)
        @components::section_head("your webhooks") {
            @components::note { "Discord channels a ruleset can post to" }
        }
        @webhook_form()
        @webhooks_listed(own, None)
    )
}

#[component]
fn listed(cx: &App, found: &[Ruleset]) -> Html {
    let viewer = viewer_id(cx);
    let wanted: Vec<bool> = found
        .iter()
        .filter_map(|one| one.subscription(viewer))
        .collect();

    html!(cx,
        div id="wabbit-rulesets" {
            @if found.is_empty() {
                @components::empty("No rulesets yet.")
            } @else {
                @listing::table_of(&["ruleset", "rules", "sent to", ""]) {
                    @for one in found { @row(one) }
                }
            }
            @desktop::wanted(&wanted)
        }
    )
}

#[component]
fn row(cx: &App, one: &Ruleset) -> Html {
    let subscribed = one.subscription(viewer_id(cx)).is_some();

    html!(cx,
        @listing::row {
            @listing::name {
                a class="hover:text-accent" href=(addresses::ruleset(one.id)) { (one.name) }
                @if subscribed {
                    span class="ml-2 text-accent" { "subscribed" }
                }
                span class="block text-ink-muted" { "by " (one.owner.as_deref().unwrap_or("nobody")) }
            }
            @listing::cell { (fmt::number(one.rules)) }
            @listing::cell {
                (fmt::counted(one.subscribers.len() as u64, "user")) ", "
                (fmt::counted(one.webhooks, "webhook"))
            }
            @if may_change(cx, one.owner_id) {
                @listing::last {
                    @listing::action(
                        "delete",
                        text!((addresses::ruleset(one.id)) "/delete"),
                        "wabbit-rulesets",
                        Some(text!(
                            "Delete the ruleset " (one.name) "? This also deletes its rules and past alerts."
                        )),
                    )
                }
            }
        }
    )
}

#[component]
fn webhook_form(cx: &App) -> Html {
    html!(cx,
        @listing::posting(&addresses::WEBHOOKS, "wabbit-webhooks", Some(listing::ADDING), &[422, 502], true) {
            @listing::failure("Could not add that webhook.")
            label class=<LABEL> for="webhook-name" { "name and link of a webhook" }
            div class="flex max-w-3xl flex-wrap gap-1.5" {
                input class={ <FIELD> " max-w-40 basis-32" }
                    id="webhook-name"
                    type="text"
                    name="name"
                    placeholder="alliance intel"
                    maxlength=(MAX_NAME)
                    pattern=r".*\S.*"
                    autocomplete="off"
                    required;
                input class={ <FIELD> " basis-64" }
                    type="text"
                    name="url"
                    aria-label="link of the webhook"
                    placeholder="https://discord.com/api/webhooks/..."
                    maxlength=(MAX_URL)
                    autocomplete="off"
                    required;
                button class=<SUBMIT> type="submit" { "add" }
            }
        }
    )
}

/// Renders the viewer's webhooks. `problem` is the reason one couldn't be added.
#[component]
fn webhooks_listed(cx: &App, own: &[Webhook], problem: Option<&str>) -> Html {
    html!(cx,
        div id="wabbit-webhooks" {
            @listing::problem(problem)
            @if own.is_empty() {
                @components::empty("No webhooks yet.")
            } @else {
                @listing::table_of(&["webhook", "added", ""]) {
                    @for one in own { @webhook_row(one) }
                }
            }
        }
    )
}

/// Renders a note for a webhook that Discord refused, or `None` if it still works.
pub fn refused<'a>(cx: &'a App, why: Option<&'a str>) -> Option<Html<'a>> {
    let why = why?;
    Some(html!(cx,
        span class="block text-loss" { "no longer used: " (why) ". Remove it and add it again." }
    ))
}

#[component]
fn webhook_row(cx: &App, one: &Webhook) -> Html {
    html!(cx,
        @listing::row {
            @listing::name { (one.name) (refused(cx, one.refused.as_deref())) }
            @listing::cell { (fmt::timestamp(one.added_at)) }
            @listing::last {
                @listing::action(
                    "remove",
                    text!((addresses::WEBHOOKS) "/" (one.id) "/remove"),
                    "wabbit-webhooks",
                    Some(text!(
                        "Remove the webhook " (one.name) "? Rulesets will stop posting to it."
                    )),
                )
            }
        }
    )
}
