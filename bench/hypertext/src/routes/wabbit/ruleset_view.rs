//! The page of a ruleset, with its rules in order and where its alerts are sent.

use super::addresses;
use super::count_fields::{CountFields, TypedCount};
use super::desktop::{TestButton, Wanted};
use super::filter_fields::FilterFields;
use super::filters::{Mistakes, Source, Typed};
use super::frame::Framed;
use super::listing::{Action, Cell, Failure, Last, Name, Posting, Problem, Row, Table};
use super::ruleset_list::{MAX_NAME, Refusal, Webhook, may_change, viewer_id};
use crate::components::{Actions, Empty, FIELD, LABEL, Note, SUBMIT, SectionHead};
use crate::prelude::*;
use shared::App;
pub use shared::routes::wabbit::ruleset_view::*;

const NOTE: &str = "font-mono text-xs text-ink-muted";

pub fn show(cx: &App, data: &Shown) -> impl Renderable {
    maud! { Framed cx=cx frame=(&data.frame) { RulesetPage cx=cx data=data; } }
}

pub fn changed(cx: &App, data: &Shown) -> impl Renderable {
    maud! { RulesetPage cx=cx data=data; }
}

#[component]
fn ruleset_page<'a>(cx: &'a App, data: &'a Shown) -> impl Renderable {
    let ruleset = &data.ruleset;
    let path = addresses::ruleset(ruleset.id);
    let may_change = may_change(cx, ruleset.owner_id);
    let mistyped = data.mistyped.as_ref();
    let sound = data
        .subscriptions
        .iter()
        .find(|(id, _)| *id == ruleset.id)
        .map(|(_, sound)| *sound);
    let wanted: Vec<bool> = data.subscriptions.iter().map(|(_, sound)| *sound).collect();

    maud! {
        div id=(TARGET) {
            SectionHead heading=(&ruleset.name) {
                Note { "by " (ruleset.owner.as_deref().unwrap_or("nobody")) }
                Actions {
                    a class="font-mono text-xs text-ink-muted hover:text-accent" href=(addresses::RULESETS) {
                        "all rulesets"
                    }
                }
            }
            @if may_change { Rename ruleset=ruleset path=(&path); }
            Rules ruleset=ruleset path=(&path) may_change=may_change mistyped=mistyped;
            @if may_change { NewRule path=(&path) mistyped=mistyped; }
            DesktopAlerts sound=sound path=(&path);
            Wanted subscriptions=(&wanted);
            Discord viewer=(viewer_id(cx))
                ruleset=ruleset
                own=(&data.own)
                path=(&path)
                may_change=may_change
                problem=(data.problem);
        }
    }
}

#[component]
fn rename<'a>(ruleset: &'a Ruleset, path: &'a str) -> impl Renderable {
    maud! {
        details class="border-b border-line px-4 py-2" {
            Unfold text="rename";
            Posting post=(attribute! { (path) "/rename" })
                target=TARGET
                class=(Some("mt-2 flex max-w-md gap-1.5"))
                problems=(&[422])
                reset=false {
                Failure why="Could not rename the ruleset.";
                input class=(FIELD)
                    type="text"
                    name="name"
                    aria-label="name"
                    value=(ruleset.name)
                    maxlength=(MAX_NAME)
                    pattern=r".*\S.*"
                    autocomplete="off"
                    required;
                button class=(SUBMIT) type="submit" { "rename" }
            }
        }
    }
}

#[component]
fn unfold(text: &'static str) -> impl Renderable {
    maud! { summary class="cursor-pointer font-mono text-xs text-ink-muted hover:text-accent" { (text) } }
}

#[component]
fn rules<'a>(
    ruleset: &'a Ruleset,
    path: &'a str,
    may_change: bool,
    mistyped: Option<&'a Mistyped>,
) -> impl Renderable {
    maud! {
        @if ruleset.rules.is_empty() {
            Empty message="No rules yet. There are no alerts without rules.";
        } @else {
            div {
                p class={ "border-b border-line-soft px-4 py-2 " (NOTE) } {
                    "Rules are checked in order, and only the first one that matches applies. Rules that "
                    "count pilots are separate. They count everyone who isn't ignored by a rule above them."
                }
                ol {
                    @for (at, rule) in ruleset.rules.iter().enumerate() {
                        RuleItem at=(at + 1) rule=rule path=path may_change=may_change mistyped=mistyped;
                    }
                }
            }
        }
    }
}

#[component]
fn rule_item<'a>(
    at: usize,
    rule: &'a Rule,
    path: &'a str,
    may_change: bool,
    mistyped: Option<&'a Mistyped>,
) -> impl Renderable {
    let path = format!("{path}/rules/{}", rule.id);
    let ignores = rule.typed.effect == Effect::Ignore;

    maud! {
        li class="border-b border-line-soft px-4 py-2 font-mono text-xs" {
            div class="flex items-baseline gap-3" {
                span class="w-5 shrink-0 text-right text-ink-muted" { (at) }
                div class="min-w-0 grow wrap-anywhere" {
                    span class="font-semibold text-ink-strong" { (rule.typed.name) }
                    p class="text-ink-muted" {
                        span class=(if ignores { "text-loss" } else { "text-kill" }) {
                            @if ignores { "ignore" } @else { "alert on" }
                        }
                        About typed=(&rule.typed.filter) count=(rule.count);
                    }
                }
                @if may_change {
                    div class="flex shrink-0 gap-3" {
                        @if at > 1 {
                            Action name="move up"
                                post=(attribute_borrow! { (path) "/up" })
                                target=TARGET
                                confirm=(None::<&str>);
                        }
                        Action name="remove"
                            post=(attribute_borrow! { (path) "/remove" })
                            target=TARGET
                            confirm=(Some(attribute! {
                                "Remove the rule " (rule.typed.name) "? This also deletes its past alerts."
                            }));
                    }
                }
            }
            @if may_change { ChangeRule rule=rule path=(&path) mistyped=mistyped; }
        }
    }
}

#[component]
fn change_rule<'a>(
    rule: &'a Rule,
    path: &'a str,
    mistyped: Option<&'a Mistyped>,
) -> impl Renderable {
    let wrong = mistyped.filter(|mistyped| mistyped.rule_id == Some(rule.id));
    let id = format!("rule-{}", rule.id);
    let count = match wrong {
        Some(wrong) => wrong.count.clone(),
        None => Count::typed_out(rule.count),
    };

    maud! {
        details class="mt-1 ml-8" open[wrong.is_some()] {
            Unfold text="change";
            Editor post=path
                id=(&id)
                typed=(wrong.map_or(&rule.typed, |wrong| &wrong.typed))
                count=(&count)
                mistakes=(wrong.map_or(&NO_MISTAKES, |wrong| &wrong.mistakes))
                submit="save";
        }
    }
}

/// Describes a rule in one line, like ` jumped in, jumped out of ships capital in Delve`.
#[component]
fn about<'a>(typed: &'a Typed, count: Option<Count>) -> impl Renderable {
    let parts = conditions(typed, count);

    maud! {
        @for (what, text) in &parts {
            @if !text.is_empty() {
                @if what.is_empty() { " " } @else { " " (what) " " }
                span class="text-ink" { (text) }
            }
        }
    }
}

#[component]
fn new_rule<'a>(path: &'a str, mistyped: Option<&'a Mistyped>) -> impl Renderable {
    let wrong = mistyped.filter(|mistyped| mistyped.rule_id.is_none());
    let post = format!("{path}/rules");
    let typed = match wrong {
        Some(wrong) => wrong.typed.clone(),
        None => TypedRule {
            name: String::new(),
            effect: Effect::Alert,
            filter: Typed::default(),
        },
    };
    let count = wrong.map(|wrong| wrong.count.clone()).unwrap_or_default();

    maud! {
        details class="border-b border-line px-4 py-3" open[wrong.is_some()] {
            Unfold text="add a rule";
            Editor post=(&post)
                id="rule-new"
                typed=(&typed)
                count=(&count)
                mistakes=(wrong.map_or(&NO_MISTAKES, |wrong| &wrong.mistakes))
                submit="add";
        }
    }
}

/// Renders the form of a rule. `id` is used as a prefix for the ids of its fields.
#[component]
fn editor<'a>(
    post: &'a str,
    id: &'a str,
    typed: &'a TypedRule,
    count: &'a TypedCount,
    mistakes: &'a Mistakes,
    submit: &'static str,
) -> impl Renderable {
    let problem = mistakes.get("");

    maud! {
        Posting post=post
            target=TARGET
            class=(Some("mt-2 flex max-w-3xl flex-col gap-3"))
            problems=(&[422])
            reset=false {
            Failure why="Could not save the rule.";
            div class="flex flex-wrap gap-3" {
                div class="flex min-w-48 grow flex-col gap-1" {
                    label class=(LABEL) for={ (id) "-name" } { "name" }
                    input class={ (FIELD) " flex-none" }
                        id={ (id) "-name" }
                        type="text"
                        name="name"
                        value=(typed.name)
                        maxlength=(MAX_NAME)
                        pattern=r".*\S.*"
                        autocomplete="off"
                        required;
                }
                div class="flex flex-col gap-1" {
                    label class=(LABEL) for={ (id) "-effect" } { "then" }
                    select class={ (FIELD) " flex-none" } id={ (id) "-effect" } name="effect" {
                        @for one in Effect::EVERY {
                            option value=(one.value()) selected[one == typed.effect] { (one.value()) }
                        }
                    }
                }
            }
            FilterFields typed=(&typed.filter) mistakes=mistakes sources=(&Source::EVERY) places=true id=id;
            CountFields typed=count mistakes=mistakes id=id;
            div class="flex items-center gap-3" {
                button class=(SUBMIT) type="submit" { (submit) }
                p."font-mono text-xs"."text-loss"[problem.is_some()]."text-ink-muted"[problem.is_none()] {
                    (problem.unwrap_or("Fields that are left empty match anything."))
                }
            }
        }
    }
}

/// Renders the viewer's subscription. `sound` is `None` if they aren't subscribed.
#[component]
fn desktop_alerts<'a>(sound: Option<bool>, path: &'a str) -> impl Renderable {
    let (text, choices) = match sound {
        None => (
            "You don't get these alerts.",
            [
                ("sound", "subscribe with sound"),
                ("silent", "subscribe without"),
            ],
        ),
        Some(true) => (
            "You get these alerts with sound.",
            [("silent", "turn sound off"), ("none", "unsubscribe")],
        ),
        Some(false) => (
            "You get these alerts without sound.",
            [("sound", "turn sound on"), ("none", "unsubscribe")],
        ),
    };

    maud! {
        SectionHead heading="desktop alerts" {
            Note { "shown while a wabbit page is open" }
            Actions { TestButton; }
        }
        Posting post=(attribute! { (path) "/subscribe" })
            target=TARGET
            class=(Some(
                "flex flex-wrap gap-x-4 gap-y-1 border-b border-line px-4 py-3 \
                 font-mono text-xs text-ink-muted",
            ))
            problems=(&[422])
            reset=false {
            span class="text-ink-strong" { (text) }
            @for (alerts, name) in choices {
                button class="text-ink-muted hover:text-accent" type="submit" name="alerts" value=(alerts) {
                    (name)
                }
            }
        }
    }
}

#[component]
fn discord<'a>(
    viewer: u64,
    ruleset: &'a Ruleset,
    own: &'a [Webhook],
    path: &'a str,
    may_change: bool,
    problem: Option<&'a str>,
) -> impl Renderable {
    maud! {
        SectionHead heading="discord" {
            Note { "webhooks that these alerts are posted to" }
        }
        Problem why=problem;
        @if ruleset.webhooks.is_empty() {
            Empty message="No webhooks.";
        } @else {
            Table headings=(&["webhook", "owner", "pings", ""]) {
                @for one in &ruleset.webhooks {
                    DestinationRow one=one path=path may_detach=(may_change || one.owner_id == viewer);
                }
            }
        }
        @if own.is_empty() {
            p class={ "px-4 py-3 " (NOTE) } {
                "To post these alerts to a channel, "
                a class="text-ink hover:text-accent" href=(addresses::RULESETS) { "add a webhook" }
                " first."
            }
        } @else {
            Attach own=own path=path;
        }
    }
}

#[component]
fn destination_row<'a>(one: &'a Destination, path: &'a str, may_detach: bool) -> impl Renderable {
    maud! {
        Row {
            Name { (one.name) Refusal why=(one.refused.as_deref()); }
            Cell { (one.owner) }
            Cell { (one.mention.as_deref().unwrap_or("nobody")) }
            @if may_detach {
                Last {
                    Action name="remove"
                        post=(attribute! { (path) "/webhooks/" (one.webhook_id) "/detach" })
                        target=TARGET
                        confirm=(Some(attribute! { "Stop posting these alerts to " (one.name) "?" }));
                }
            }
        }
    }
}

#[component]
fn attach<'a>(own: &'a [Webhook], path: &'a str) -> impl Renderable {
    maud! {
        Posting post=(attribute! { (path) "/webhooks" })
            target=TARGET
            class=(Some("flex flex-col gap-1.5 px-4 py-3"))
            problems=(&[422])
            reset=false {
            Failure why="Could not add that webhook.";
            label class=(LABEL) for="attach-webhook" { "post to one of your webhooks" }
            div class="flex max-w-3xl flex-wrap gap-1.5" {
                select class=(FIELD) id="attach-webhook" name="webhook_id" {
                    @for one in own {
                        option value=(one.id) { (one.name) }
                    }
                }
                input class=(FIELD)
                    type="text"
                    name="mention"
                    aria-label="who to ping"
                    placeholder="ping: @here, @everyone, <@&role id>"
                    maxlength=(MAX_MENTION)
                    autocomplete="off";
                button class=(SUBMIT) type="submit" { "add" }
            }
        }
    }
}
