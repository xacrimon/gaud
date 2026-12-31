//! The page with all rulesets and the viewer's webhooks.

use super::{addresses, desktop, frame, listing};
use crate::components::{self, FIELD, LABEL, SUBMIT};
use crate::fmt::{self, Number, Timestamp};
use maud::{Html, html};
use shared::App;
pub use shared::routes::wabbit::ruleset_list::*;

pub fn show(app: &App, data: &Rulesets) -> Html {
    let rules = html! { "rules that decide what you get alerts for" };
    let channels = html! { "Discord channels a ruleset can post to" };

    frame::page(
        app,
        &data.frame,
        html! {
            (components::section_head("rulesets", Some(rules), Some(&desktop::test_button())))
            (listing::add_form(&listing::AddForm {
                post: addresses::RULESETS,
                target: "wabbit-rulesets",
                name: "name",
                title: "new ruleset",
                placeholder: "home defence",
                max_length: MAX_NAME,
                submit: "create",
                on_failure: "Could not create that ruleset.",
                problems: &[],
            }))
            (listed(app, &data.found))
            (components::section_head("your webhooks", Some(channels), None))
            (webhook_form())
            (webhooks_listed(&data.own, None))
        },
    )
}

pub fn webhook_refused(data: &Rulesets) -> Html {
    webhooks_listed(&data.own, data.problem)
}

fn listed(app: &App, found: &[Ruleset]) -> Html {
    let viewer = viewer_id(app);
    let wanted: Vec<bool> = found
        .iter()
        .filter_map(|one| one.subscription(viewer))
        .collect();

    html! {
        div id="wabbit-rulesets" {
            @if found.is_empty() {
                (components::empty("No rulesets yet."))
            } @else {
                (listing::table_of(&["ruleset", "rules", "sent to", ""], html! {
                    @for one in found { (row(app, one)) }
                }))
            }
            (desktop::wanted(&wanted))
        }
    }
}

fn row(app: &App, one: &Ruleset) -> Html {
    let subscribed = one.subscription(viewer_id(app)).is_some();
    let href = addresses::ruleset(one.id);

    listing::row(html! {
        (listing::name(html! {
            a class="hover:text-accent" href=(href) { (one.name) }
            @if subscribed {
                span class="ml-2 text-accent" { "subscribed" }
            }
            span class="block text-ink-muted" { "by " (one.owner.as_deref().unwrap_or("nobody")) }
        }))
        (listing::cell(Number(one.rules)))
        (listing::cell(html! {
            (fmt::counted(one.subscribers.len() as u64, "user")) ", "
            (fmt::counted(one.webhooks, "webhook"))
        }))
        @if may_change(app, one.owner_id) {
            (listing::last(listing::action(
                "delete",
                format_args!("{href}/delete"),
                "wabbit-rulesets",
                Some(format_args!(
                    "Delete the ruleset {}? This also deletes its rules and past alerts.",
                    one.name,
                )),
            )))
        }
    })
}

fn webhook_form() -> Html {
    let fields = html! {
        (listing::failure("Could not add that webhook."))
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
    };

    listing::posting(
        format_args!("{}", addresses::WEBHOOKS),
        "wabbit-webhooks",
        Some(listing::ADDING),
        &[422, 502],
        true,
        fields,
    )
}

/// Renders the viewer's webhooks. `problem` is the reason one couldn't be added.
fn webhooks_listed(own: &[Webhook], problem: Option<&str>) -> Html {
    html! {
        div id="wabbit-webhooks" {
            (listing::problem(problem))
            @if own.is_empty() {
                (components::empty("No webhooks yet."))
            } @else {
                (listing::table_of(&["webhook", "added", ""], html! {
                    @for one in own { (webhook_row(one)) }
                }))
            }
        }
    }
}

/// Renders the name of a webhook, with a note if Discord refused it.
pub fn webhook_name(name: &str, refused: Option<&str>) -> Html {
    html! {
        (name)
        @if let Some(why) = refused {
            span class="block text-loss" { "no longer used: " (why) ". Remove it and add it again." }
        }
    }
}

fn webhook_row(one: &Webhook) -> Html {
    listing::row(html! {
        (listing::name(webhook_name(&one.name, one.refused.as_deref())))
        (listing::cell(Timestamp(one.added_at)))
        (listing::last(listing::action(
            "remove",
            format_args!("{}/{}/remove", addresses::WEBHOOKS, one.id),
            "wabbit-webhooks",
            Some(format_args!(
                "Remove the webhook {}? Rulesets will stop posting to it.",
                one.name,
            )),
        )))
    })
}
