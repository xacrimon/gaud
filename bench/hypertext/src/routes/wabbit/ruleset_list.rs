//! The page with all rulesets and the viewer's webhooks.

use super::addresses;
use super::desktop::{TestButton, Wanted};
use super::frame::Framed;
use super::listing::{
    ADDING, Action, AddForm, Cell, Failure, Last, Name, Posting, Problem, Row, Table,
};
use crate::components::{Actions, Empty, FIELD, LABEL, Note, SUBMIT, SectionHead};
use crate::fmt;
use crate::prelude::*;
use shared::App;
pub use shared::routes::wabbit::ruleset_list::*;

pub fn show(cx: &App, data: &Rulesets) -> impl Renderable {
    maud! {
        Framed cx=cx frame=(&data.frame) {
            SectionHead heading="rulesets" {
                Note { "rules that decide what you get alerts for" }
                Actions { TestButton; }
            }
            AddForm post=(addresses::RULESETS)
                target="wabbit-rulesets"
                name="name"
                title="new ruleset"
                placeholder="home defence"
                max_length=MAX_NAME
                submit="create"
                on_failure="Could not create that ruleset."
                problems=(&[]);
            RulesetList cx=cx found=(&data.found);
            SectionHead heading="your webhooks" {
                Note { "Discord channels a ruleset can post to" }
            }
            WebhookForm;
            WebhookList own=(&data.own) problem=(None);
        }
    }
}

pub fn webhook_refused(data: &Rulesets) -> impl Renderable {
    maud! { WebhookList own=(&data.own) problem=(data.problem); }
}

#[component]
fn ruleset_list<'a>(cx: &'a App, found: &'a [Ruleset]) -> impl Renderable {
    let viewer = viewer_id(cx);
    let wanted: Vec<bool> = found
        .iter()
        .filter_map(|one| one.subscription(viewer))
        .collect();

    maud! {
        div id="wabbit-rulesets" {
            @if found.is_empty() {
                Empty message="No rulesets yet.";
            } @else {
                Table headings=(&["ruleset", "rules", "sent to", ""]) {
                    @for one in found {
                        RulesetRow one=one
                            subscribed=(one.subscription(viewer).is_some())
                            may_change=(may_change(cx, one.owner_id));
                    }
                }
            }
            Wanted subscriptions=(&wanted);
        }
    }
}

#[component]
fn ruleset_row<'a>(one: &'a Ruleset, subscribed: bool, may_change: bool) -> impl Renderable {
    let page = addresses::ruleset(one.id);

    maud! {
        Row {
            Name {
                a class="hover:text-accent" href=(page) { (one.name) }
                @if subscribed {
                    span class="ml-2 text-accent" { "subscribed" }
                }
                span class="block text-ink-muted" { "by " (one.owner.as_deref().unwrap_or("nobody")) }
            }
            Cell { (fmt::number(one.rules)) }
            Cell {
                (fmt::counted(one.subscribers.len() as u64, "user")) ", "
                (fmt::counted(one.webhooks, "webhook"))
            }
            @if may_change {
                Last {
                    Action name="delete"
                        post=(attribute_borrow! { (page) "/delete" })
                        target="wabbit-rulesets"
                        confirm=(Some(attribute! {
                            "Delete the ruleset " (one.name) "? This also deletes its rules and past alerts."
                        }));
                }
            }
        }
    }
}

#[component]
fn webhook_form() -> impl Renderable {
    maud! {
        Posting post=(addresses::WEBHOOKS)
            target="wabbit-webhooks"
            class=(Some(ADDING))
            problems=(&[422, 502])
            reset=true {
            Failure why="Could not add that webhook.";
            label class=(LABEL) for="webhook-name" { "name and link of a webhook" }
            div class="flex max-w-3xl flex-wrap gap-1.5" {
                input class={ (FIELD) " max-w-40 basis-32" }
                    id="webhook-name"
                    type="text"
                    name="name"
                    placeholder="alliance intel"
                    maxlength=(MAX_NAME)
                    pattern=r".*\S.*"
                    autocomplete="off"
                    required;
                input class={ (FIELD) " basis-64" }
                    type="text"
                    name="url"
                    aria-label="link of the webhook"
                    placeholder="https://discord.com/api/webhooks/..."
                    maxlength=(MAX_URL)
                    autocomplete="off"
                    required;
                button class=(SUBMIT) type="submit" { "add" }
            }
        }
    }
}

/// Renders the viewer's webhooks. `problem` is the reason one couldn't be added.
#[component]
fn webhook_list<'a>(own: &'a [Webhook], problem: Option<&'a str>) -> impl Renderable {
    maud! {
        div id="wabbit-webhooks" {
            Problem why=problem;
            @if own.is_empty() {
                Empty message="No webhooks yet.";
            } @else {
                Table headings=(&["webhook", "added", ""]) {
                    @for one in own { WebhookRow one=one; }
                }
            }
        }
    }
}

/// Renders a note for a webhook that Discord refused, or nothing if it still works.
#[component]
pub fn refusal<'a>(why: Option<&'a str>) -> impl Renderable {
    maud! {
        @if let Some(why) = why {
            span class="block text-loss" { "no longer used: " (why) ". Remove it and add it again." }
        }
    }
}

#[component]
fn webhook_row<'a>(one: &'a Webhook) -> impl Renderable {
    maud! {
        Row {
            Name { (one.name) Refusal why=(one.refused.as_deref()); }
            Cell { (fmt::timestamp(one.added_at)) }
            Last {
                Action name="remove"
                    post=(attribute! { (addresses::WEBHOOKS) "/" (one.id) "/remove" })
                    target="wabbit-webhooks"
                    confirm=(Some(attribute! {
                        "Remove the webhook " (one.name) "? Rulesets will stop posting to it."
                    }));
            }
        }
    }
}
