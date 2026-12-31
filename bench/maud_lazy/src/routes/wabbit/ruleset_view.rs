//! The page of a ruleset, with its rules in order and where its alerts are sent.

use super::count_fields::{self, TypedCount};
use super::filters::{Mistakes, Source, Typed};
use super::ruleset_list::{self, MAX_NAME, Webhook, may_change, viewer_id};
use super::{addresses, desktop, filter_fields, frame, listing};
use crate::components::{self, FIELD, LABEL, SUBMIT};
use maud::{ToHtml, html_lazy};
use shared::App;
pub use shared::routes::wabbit::ruleset_view::*;

const NOTE: &str = "font-mono text-xs text-ink-muted";

pub fn show(app: &App, data: &Shown) -> impl ToHtml {
    frame::page(app, &data.frame, changed(app, data))
}

/// Renders the ruleset on its own, which is the answer to every change to it.
pub fn changed(app: &App, data: &Shown) -> impl ToHtml {
    let ruleset = &data.ruleset;
    let path = addresses::ruleset(ruleset.id);
    let may_change = may_change(app, ruleset.owner_id);
    let mistyped = data.mistyped.as_ref();
    let sound = data
        .subscriptions
        .iter()
        .find(|(id, _)| *id == ruleset.id)
        .map(|(_, sound)| *sound);
    let wanted: Vec<bool> = data.subscriptions.iter().map(|(_, sound)| *sound).collect();

    html_lazy! {
        div id=(TARGET) {
            (components::section_head(&ruleset.name, html_lazy! {
                (components::note(format_args!(
                    "by {}",
                    ruleset.owner.as_deref().unwrap_or("nobody"),
                )))
                (components::actions(Some(html_lazy! {
                    a class="font-mono text-xs text-ink-muted hover:text-accent" href=(addresses::RULESETS) {
                        "all rulesets"
                    }
                })))
            }))
            @if may_change { (rename(ruleset, &path)) }
            (rules(ruleset, &path, may_change, mistyped))
            @if may_change { (new_rule(&path, mistyped)) }
            (desktop_alerts(sound, &path))
            (desktop::wanted(&wanted))
            (discord(app, data, &path, may_change))
        }
    }
}

fn rename(ruleset: &Ruleset, path: &str) -> impl ToHtml {
    html_lazy! {
        details class="border-b border-line px-4 py-2" {
            (summary_of("rename"))
            (listing::posting(
                format_args!("{path}/rename"),
                TARGET,
                Some("mt-2 flex max-w-md gap-1.5"),
                &[422],
                false,
                html_lazy! {
                    (listing::failure("Could not rename the ruleset."))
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
                },
            ))
        }
    }
}

fn summary_of(text: &str) -> impl ToHtml {
    html_lazy! {
        summary class="cursor-pointer font-mono text-xs text-ink-muted hover:text-accent" { (text) }
    }
}

fn rules(
    ruleset: &Ruleset,
    path: &str,
    may_change: bool,
    mistyped: Option<&Mistyped>,
) -> impl ToHtml {
    html_lazy! {
        @if ruleset.rules.is_empty() {
            (components::empty("No rules yet. There are no alerts without rules."))
        } @else {
            div {
                p class={ "border-b border-line-soft px-4 py-2 " (NOTE) } {
                    "Rules are checked in order, and only the first one that matches applies. Rules that "
                    "count pilots are separate. They count everyone who isn't ignored by a rule above them."
                }
                ol {
                    @for (at, rule) in (1..).zip(&ruleset.rules) {
                        (rule_item(at, rule, path, may_change, mistyped))
                    }
                }
            }
        }
    }
}

fn rule_item(
    at: usize,
    rule: &Rule,
    path: &str,
    may_change: bool,
    mistyped: Option<&Mistyped>,
) -> impl ToHtml {
    let path = format!("{path}/rules/{}", rule.id);
    let ignores = rule.typed.effect == Effect::Ignore;

    html_lazy! {
        li class="border-b border-line-soft px-4 py-2 font-mono text-xs" {
            div class="flex items-baseline gap-3" {
                span class="w-5 shrink-0 text-right text-ink-muted" { (at) }
                div class="min-w-0 grow wrap-anywhere" {
                    span class="font-semibold text-ink-strong" { (rule.typed.name) }
                    p class="text-ink-muted" {
                        @if ignores {
                            span class="text-loss" { "ignore" }
                        } @else {
                            span class="text-kill" { "alert on" }
                        }
                        (about(&rule.typed.filter, rule.count))
                    }
                }
                @if may_change {
                    div class="flex shrink-0 gap-3" {
                        @if at > 1 {
                            (listing::action("move up", format_args!("{path}/up"), TARGET, None))
                        }
                        (listing::action(
                            "remove",
                            format_args!("{path}/remove"),
                            TARGET,
                            Some(format_args!(
                                "Remove the rule {}? This also deletes its past alerts.",
                                rule.typed.name,
                            )),
                        ))
                    }
                }
            }
            @if may_change {
                (change_rule(rule, &path, mistyped.filter(|wrong| wrong.rule_id == Some(rule.id))))
            }
        }
    }
}

/// Renders the form that changes a rule, which is open if the last try to do so was `wrong`.
fn change_rule(rule: &Rule, path: &str, wrong: Option<&Mistyped>) -> impl ToHtml {
    let id = format!("rule-{}", rule.id);

    html_lazy! {
        details class="mt-1 ml-8" open[wrong.is_some()] {
            (summary_of("change"))
            @if let Some(wrong) = wrong {
                (editor(path, &id, &wrong.typed, &wrong.count, &wrong.mistakes, "save"))
            } @else {
                @let count = Count::typed_out(rule.count);
                (editor(path, &id, &rule.typed, &count, &NO_MISTAKES, "save"))
            }
        }
    }
}

/// Describes a rule in one line, like ` jumped in, jumped out of ships capital in Delve`.
fn about(typed: &Typed, count: Option<Count>) -> impl ToHtml {
    html_lazy! {
        @for (what, text) in conditions(typed, count) {
            @if !text.is_empty() {
                " " @if !what.is_empty() { (what) " " }
                span class="text-ink" { (text) }
            }
        }
    }
}

fn new_rule(path: &str, mistyped: Option<&Mistyped>) -> impl ToHtml {
    let post = format!("{path}/rules");
    let wrong = mistyped.filter(|mistyped| mistyped.rule_id.is_none());
    let blank = TypedRule {
        name: String::new(),
        effect: Effect::Alert,
        filter: Typed::default(),
    };

    html_lazy! {
        details class="border-b border-line px-4 py-3" open[wrong.is_some()] {
            (summary_of("add a rule"))
            @if let Some(wrong) = wrong {
                (editor(&post, "rule-new", &wrong.typed, &wrong.count, &wrong.mistakes, "add"))
            } @else {
                (editor(&post, "rule-new", &blank, &TypedCount::default(), &NO_MISTAKES, "add"))
            }
        }
    }
}

/// Renders the form of a rule. `id` is used as a prefix for the ids of its fields.
fn editor(
    post: &str,
    id: &str,
    typed: &TypedRule,
    count: &TypedCount,
    mistakes: &Mistakes,
    submit: &str,
) -> impl ToHtml {
    html_lazy! {
        (listing::posting(
            format_args!("{post}"),
            TARGET,
            Some("mt-2 flex max-w-3xl flex-col gap-3"),
            &[422],
            false,
            html_lazy! {
                (listing::failure("Could not save the rule."))
                (name_and_effect(id, typed))
                (filter_fields::render(&typed.filter, mistakes, &Source::EVERY, true, id))
                (count_fields::render(count, mistakes, id))
                div class="flex items-center gap-3" {
                    button class=(SUBMIT) type="submit" { (submit) }
                    @if let Some(problem) = mistakes.get("") {
                        p class="font-mono text-xs text-loss" { (problem) }
                    } @else {
                        p class=(NOTE) { "Fields that are left empty match anything." }
                    }
                }
            },
        ))
    }
}

fn name_and_effect(id: &str, typed: &TypedRule) -> impl ToHtml {
    html_lazy! {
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
    }
}

/// Renders the viewer's subscription. `sound` is `None` if they aren't subscribed.
fn desktop_alerts(sound: Option<bool>, path: &str) -> impl ToHtml {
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

    html_lazy! {
        (components::section_head("desktop alerts", html_lazy! {
            (components::note("shown while a wabbit page is open"))
            (components::actions(Some(desktop::test_button())))
        }))
        (listing::posting(
            format_args!("{path}/subscribe"),
            TARGET,
            Some(
                "flex flex-wrap gap-x-4 gap-y-1 border-b border-line px-4 py-3 \
                 font-mono text-xs text-ink-muted",
            ),
            &[422],
            false,
            html_lazy! {
                span class="text-ink-strong" { (text) }
                @for (alerts, name) in choices {
                    button class="text-ink-muted hover:text-accent" type="submit" name="alerts" value=(alerts) {
                        (name)
                    }
                }
            },
        ))
    }
}

fn discord(app: &App, data: &Shown, path: &str, may_change: bool) -> impl ToHtml {
    let viewer = viewer_id(app);
    let webhooks = &data.ruleset.webhooks;

    html_lazy! {
        (components::section_head(
            "discord",
            components::note("webhooks that these alerts are posted to"),
        ))
        (listing::problem(data.problem))
        @if webhooks.is_empty() {
            (components::empty("No webhooks."))
        } @else {
            (listing::table_of(&["webhook", "owner", "pings", ""], html_lazy! {
                @for one in webhooks {
                    (destination(one, path, may_change || one.owner_id == viewer))
                }
            }))
        }
        @if data.own.is_empty() {
            p class={ "px-4 py-3 " (NOTE) } {
                "To post these alerts to a channel, "
                a class="text-ink hover:text-accent" href=(addresses::RULESETS) { "add a webhook" }
                " first."
            }
        } @else {
            (attach(&data.own, path))
        }
    }
}

fn destination(one: &Destination, path: &str, may_detach: bool) -> impl ToHtml {
    listing::row(html_lazy! {
        (listing::name(ruleset_list::webhook_name(&one.name, one.refused.as_deref())))
        (listing::cell(&one.owner))
        (listing::cell(one.mention.as_deref().unwrap_or("nobody")))
        @if may_detach {
            (listing::last(listing::action(
                "remove",
                format_args!("{path}/webhooks/{}/detach", one.webhook_id),
                TARGET,
                Some(format_args!("Stop posting these alerts to {}?", one.name)),
            )))
        }
    })
}

fn attach(own: &[Webhook], path: &str) -> impl ToHtml {
    html_lazy! {
        (listing::posting(
            format_args!("{path}/webhooks"),
            TARGET,
            Some("flex flex-col gap-1.5 px-4 py-3"),
            &[422],
            false,
            html_lazy! {
                (listing::failure("Could not add that webhook."))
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
            },
        ))
    }
}
