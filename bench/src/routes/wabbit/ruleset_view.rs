//! The page of a ruleset, with its rules in order and where its alerts are sent.

use super::count_fields::{self, TypedCount};
use super::filters::{Mistakes, Source, Typed};
use super::frame;
use super::ruleset_list::{self, MAX_NAME, Webhook, may_change, viewer_id};
use super::{addresses, desktop, filter_fields, listing};
use crate::App;
use crate::components::{self, FIELD, LABEL, SUBMIT};
use gaud::{Escaped, Html, component, escaped, html, text};
pub use shared::routes::wabbit::ruleset_view::*;

const NOTE: Escaped = escaped!("font-mono text-xs text-ink-muted");

pub fn show<'a>(cx: &'a App, data: &'a Shown) -> Html<'a> {
    html!(cx, @frame::page(&data.frame) { @render(data) })
}

pub fn changed<'a>(cx: &'a App, data: &'a Shown) -> Html<'a> {
    render(cx, data)
}

#[component]
fn render(cx: &App, data: &Shown) -> Html {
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

    html!(cx,
        div id=(TARGET) {
            @components::section_head(&ruleset.name) {
                @components::note { "by " (ruleset.owner.as_deref().unwrap_or("nobody")) }
                @components::actions {
                    a class="font-mono text-xs text-ink-muted hover:text-accent" href=(addresses::RULESETS) {
                        "all rulesets"
                    }
                }
            }
            @if may_change { @rename(ruleset, &path) }
            @rules(ruleset, &path, may_change, mistyped)
            @if may_change { @new_rule(&path, mistyped) }
            @desktop_alerts(sound, &path)
            @desktop::wanted(&wanted)
            @discord(ruleset, &data.own, &path, may_change, data.problem)
        }
    )
}

#[component]
fn rename(cx: &App, ruleset: &Ruleset, path: &str) -> Html {
    html!(cx,
        details class="border-b border-line px-4 py-2" {
            @summary_of("rename")
            @listing::posting(
                text!((path) "/rename"),
                TARGET,
                Some("mt-2 flex max-w-md gap-1.5"),
                &[422],
                false,
            ) {
                @listing::failure("Could not rename the ruleset.")
                input class=<FIELD>
                    type="text"
                    name="name"
                    aria-label="name"
                    value=(ruleset.name)
                    maxlength=(MAX_NAME)
                    pattern=r".*\S.*"
                    autocomplete="off"
                    required;
                button class=<SUBMIT> type="submit" { "rename" }
            }
        }
    )
}

#[component]
fn summary_of(cx: &App, text: &str) -> Html {
    html!(cx, summary class="cursor-pointer font-mono text-xs text-ink-muted hover:text-accent" { (text) })
}

#[component]
fn rules(
    cx: &App,
    ruleset: &Ruleset,
    path: &str,
    may_change: bool,
    mistyped: Option<&Mistyped>,
) -> Html {
    html!(cx,
        @if ruleset.rules.is_empty() {
            @components::empty("No rules yet. There are no alerts without rules.")
        } @else {
            div {
                p class={ "border-b border-line-soft px-4 py-2 " <NOTE> } {
                    "Rules are checked in order, and only the first one that matches applies. Rules that "
                    "count pilots are separate. They count everyone who isn't ignored by a rule above them."
                }
                ol {
                    @for (at, rule) in ruleset.rules.iter().enumerate() {
                        @rule_item(at + 1, rule, path, may_change, mistyped)
                    }
                }
            }
        }
    )
}

#[component]
fn rule_item(
    cx: &App,
    at: usize,
    rule: &Rule,
    path: &str,
    may_change: bool,
    mistyped: Option<&Mistyped>,
) -> Html {
    let path = format!("{path}/rules/{}", rule.id);
    let wrong = mistyped.filter(|mistyped| mistyped.rule_id == Some(rule.id));
    let ignores = rule.typed.effect == Effect::Ignore;
    let count = match wrong {
        Some(wrong) => wrong.count.clone(),
        None => Count::typed_out(rule.count),
    };

    html!(cx,
        li class="border-b border-line-soft px-4 py-2 font-mono text-xs" {
            div class="flex items-baseline gap-3" {
                span class="w-5 shrink-0 text-right text-ink-muted" { (at) }
                div class="min-w-0 grow wrap-anywhere" {
                    span class="font-semibold text-ink-strong" { (rule.typed.name) }
                    p class="text-ink-muted" {
                        span class=(if ignores { "text-loss" } else { "text-kill" }) {
                            @if ignores { "ignore" } @else { "alert on" }
                        }
                        @about(&rule.typed.filter, rule.count)
                    }
                }
                @if may_change {
                    div class="flex shrink-0 gap-3" {
                        @if at > 1 {
                            @listing::action("move up", text!((path) "/up"), TARGET, None)
                        }
                        @listing::action(
                            "remove",
                            text!((path) "/remove"),
                            TARGET,
                            Some(text!(
                                "Remove the rule " (rule.typed.name) "? This also deletes its past alerts."
                            )),
                        )
                    }
                }
            }
            @if may_change {
                details class="mt-1 ml-8" open[wrong.is_some()] {
                    @summary_of("change")
                    @editor(
                        &path,
                        &format!("rule-{}", rule.id),
                        wrong.map_or(&rule.typed, |wrong| &wrong.typed),
                        &count,
                        wrong.map_or(&NO_MISTAKES, |wrong| &wrong.mistakes),
                        "save",
                    )
                }
            }
        }
    )
}

/// Describes a rule in one line, like ` jumped in, jumped out of ships capital in Delve`.
#[component]
fn about(cx: &App, typed: &Typed, count: Option<Count>) -> Html {
    let parts = conditions(typed, count);

    html!(cx,
        @for (what, text) in &parts {
            @if !text.is_empty() {
                @if what.is_empty() { " " } @else { " " (what) " " }
                span class="text-ink" { (text) }
            }
        }
    )
}

#[component]
fn new_rule(cx: &App, path: &str, mistyped: Option<&Mistyped>) -> Html {
    let wrong = mistyped.filter(|mistyped| mistyped.rule_id.is_none());
    let typed = match wrong {
        Some(wrong) => wrong.typed.clone(),
        None => TypedRule {
            name: String::new(),
            effect: Effect::Alert,
            filter: Typed::default(),
        },
    };
    let count = wrong.map(|wrong| wrong.count.clone()).unwrap_or_default();

    html!(cx,
        details class="border-b border-line px-4 py-3" open[wrong.is_some()] {
            @summary_of("add a rule")
            @editor(
                &format!("{path}/rules"),
                "rule-new",
                &typed,
                &count,
                wrong.map_or(&NO_MISTAKES, |wrong| &wrong.mistakes),
                "add",
            )
        }
    )
}

/// Renders the form of a rule. `id` is used as a prefix for the ids of its fields.
#[component]
fn editor(
    cx: &App,
    post: &str,
    id: &str,
    typed: &TypedRule,
    count: &TypedCount,
    mistakes: &Mistakes,
    submit: &str,
) -> Html {
    let problem = mistakes.get("");

    html!(cx,
        @listing::posting(&post, TARGET, Some("mt-2 flex max-w-3xl flex-col gap-3"), &[422], false) {
            @listing::failure("Could not save the rule.")
            div class="flex flex-wrap gap-3" {
                div class="flex min-w-48 grow flex-col gap-1" {
                    label class=<LABEL> for={ (id) "-name" } { "name" }
                    input class={ <FIELD> " flex-none" }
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
                    label class=<LABEL> for={ (id) "-effect" } { "then" }
                    select class={ <FIELD> " flex-none" } id={ (id) "-effect" } name="effect" {
                        @for one in Effect::EVERY {
                            option value=(one.value()) selected[one == typed.effect] { (one.value()) }
                        }
                    }
                }
            }
            @filter_fields::render(&typed.filter, mistakes, &Source::EVERY, true, id)
            @count_fields::render(count, mistakes, id)
            div class="flex items-center gap-3" {
                button class=<SUBMIT> type="submit" { (submit) }
                p."font-mono text-xs"."text-loss"[problem.is_some()]."text-ink-muted"[problem.is_none()] {
                    (problem.unwrap_or("Fields that are left empty match anything."))
                }
            }
        }
    )
}

/// Renders the viewer's subscription. `sound` is `None` if they aren't subscribed.
#[component]
fn desktop_alerts(cx: &App, sound: Option<bool>, path: &str) -> Html {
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

    html!(cx,
        @components::section_head("desktop alerts") {
            @components::note { "shown while a wabbit page is open" }
            @components::actions { @desktop::test_button() }
        }
        @listing::posting(
            text!((path) "/subscribe"),
            TARGET,
            Some(
                "flex flex-wrap gap-x-4 gap-y-1 border-b border-line px-4 py-3 \
                 font-mono text-xs text-ink-muted",
            ),
            &[422],
            false,
        ) {
            span class="text-ink-strong" { (text) }
            @for (alerts, name) in choices {
                button class="text-ink-muted hover:text-accent" type="submit" name="alerts" value=(alerts) {
                    (name)
                }
            }
        }
    )
}

#[component]
fn discord(
    cx: &App,
    ruleset: &Ruleset,
    own: &[Webhook],
    path: &str,
    may_change: bool,
    problem: Option<&str>,
) -> Html {
    let viewer = viewer_id(cx);

    html!(cx,
        @components::section_head("discord") {
            @components::note { "webhooks that these alerts are posted to" }
        }
        @listing::problem(problem)
        @if ruleset.webhooks.is_empty() {
            @components::empty("No webhooks.")
        } @else {
            @listing::table_of(&["webhook", "owner", "pings", ""]) {
                @for one in &ruleset.webhooks {
                    @destination(one, path, may_change || one.owner_id == viewer)
                }
            }
        }
        @if own.is_empty() {
            p class={ "px-4 py-3 " <NOTE> } {
                "To post these alerts to a channel, "
                a class="text-ink hover:text-accent" href=(addresses::RULESETS) { "add a webhook" }
                " first."
            }
        } @else {
            @attach(own, path)
        }
    )
}

#[component]
fn destination(cx: &App, one: &Destination, path: &str, may_detach: bool) -> Html {
    html!(cx,
        @listing::row {
            @listing::name { (one.name) (ruleset_list::refused(cx, one.refused.as_deref())) }
            @listing::cell { (one.owner) }
            @listing::cell { (one.mention.as_deref().unwrap_or("nobody")) }
            @if may_detach {
                @listing::last {
                    @listing::action(
                        "remove",
                        text!((path) "/webhooks/" (one.webhook_id) "/detach"),
                        TARGET,
                        Some(text!("Stop posting these alerts to " (one.name) "?")),
                    )
                }
            }
        }
    )
}

#[component]
fn attach(cx: &App, own: &[Webhook], path: &str) -> Html {
    html!(cx,
        @listing::posting(
            text!((path) "/webhooks"),
            TARGET,
            Some("flex flex-col gap-1.5 px-4 py-3"),
            &[422],
            false,
        ) {
            @listing::failure("Could not add that webhook.")
            label class=<LABEL> for="attach-webhook" { "post to one of your webhooks" }
            div class="flex max-w-3xl flex-wrap gap-1.5" {
                select class=<FIELD> id="attach-webhook" name="webhook_id" {
                    @for one in own {
                        option value=(one.id) { (one.name) }
                    }
                }
                input class=<FIELD>
                    type="text"
                    name="mention"
                    aria-label="who to ping"
                    placeholder="ping: @here, @everyone, <@&role id>"
                    maxlength=(MAX_MENTION)
                    autocomplete="off";
                button class=<SUBMIT> type="submit" { "add" }
            }
        }
    )
}
