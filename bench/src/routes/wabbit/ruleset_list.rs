//! The page with all rulesets and the viewer's webhooks.

use super::frame::{self, Frame};
use super::{addresses, desktop, listing};
use crate::components::{self, FIELD, LABEL, SUBMIT};
use crate::data::{NOW, Rng, Role, Universe};
use crate::{App, Page, Who, fmt};
use gaud::{Html, component, html, text};

/// The maximum length of the names of rulesets, rules and webhooks.
pub const MAX_NAME: u32 = 64;
const MAX_URL: u32 = 500;

struct Ruleset {
    id: u64,
    name: String,
    owner_id: Option<u64>,
    owner: Option<String>,
    rules: u64,
    webhooks: u64,
    /// Whether each subscriber wants sound, by character id.
    subscribers: Vec<(u64, bool)>,
}

impl Ruleset {
    /// Returns whether a character wants sound, or `None` if they aren't subscribed.
    fn subscription(&self, character_id: u64) -> Option<bool> {
        let found = self.subscribers.iter().find(|(id, _)| *id == character_id);
        found.map(|(_, sound)| *sound)
    }
}

/// A webhook of the viewer.
pub struct Webhook {
    pub id: u64,
    pub name: String,
    pub added_at: i64,
    /// Why Discord rejected the webhook. Nothing is sent to it if this is set.
    pub refused: Option<String>,
}

pub struct Rulesets {
    frame: Frame,
    found: Vec<Ruleset>,
    own: Vec<Webhook>,
    /// The reason a webhook couldn't be added.
    problem: Option<&'static str>,
}

/// Returns the character id of the viewer.
pub fn viewer_id(cx: &App) -> u64 {
    cx.viewer.as_ref().map_or(0, |viewer| viewer.character_id)
}

/// Checks whether the viewer is allowed to change a ruleset. Only its owner and admins are.
pub fn may_change(cx: &App, owner_id: Option<u64>) -> bool {
    let viewer = cx.viewer.as_ref();
    viewer.is_some_and(|viewer| {
        owner_id == Some(viewer.character_id) || viewer.wabbit_role == Some(Role::Admin)
    })
}

fn show<'a>(cx: &'a App, data: &'a Rulesets) -> Html<'a> {
    html!(cx, @frame::page(&data.frame) { @render(&data.found, &data.own) })
}

fn webhook_refused<'a>(cx: &'a App, data: &'a Rulesets) -> Html<'a> {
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
                    text!(<addresses::WEBHOOKS> "/" (one.id) "/remove"),
                    "wabbit-webhooks",
                    Some(text!(
                        "Remove the webhook " (one.name) "? Rulesets will stop posting to it."
                    )),
                )
            }
        }
    )
}

const NAMES: [&str; 16] = [
    "home defence",
    "capitals & supers",
    "blops watch",
    "staging <north>",
    "jump freighters",
    "cyno beacons in range",
    "roaming gangs",
    "wormhole exits",
    "ice belt \"guards\"",
    "structure timers",
    "neutral logins",
    "market hub gates",
    "ratting pocket",
    "Pochven filaments",
    "hot drops",
    "titan movements",
];
const WEBHOOKS: [&str; 5] = [
    "alliance intel",
    "corp pings",
    "fc channel",
    "caps & supers",
    "test <dev>",
];
pub const REFUSED: [&str; 2] = ["Unknown Webhook", "Invalid Webhook Token"];

/// Makes up `count` webhooks of the viewer.
pub fn webhooks(rng: &mut Rng, count: usize) -> Vec<Webhook> {
    let webhooks = WEBHOOKS[..count]
        .iter()
        .enumerate()
        .map(|(at, name)| Webhook {
            id: 7 + at as u64 * 4,
            name: (*name).to_owned(),
            added_at: NOW - rng.range(3_600, 250 * 86_400) as i64,
            refused: (at == 2).then(|| REFUSED[0].to_owned()),
        });
    webhooks.collect()
}

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let viewer = universe.viewer(None).character_id;
    let rulesets = |seed, count: usize, hooks: usize, problem| {
        let rng = &mut Rng::new(seed);
        let mut found: Vec<Ruleset> = NAMES[..count]
            .iter()
            .enumerate()
            .map(|(at, name)| {
                let owner = &universe.pilots[if at % 4 == 1 { 41 } else { 41 + at * 13 }].character;
                let mut subscribers: Vec<(u64, bool)> = (0..rng.range(0, 9))
                    .map(|_| (universe.pilot(rng).character.id, rng.chance(60)))
                    .filter(|(id, _)| *id != viewer)
                    .collect();
                if at % 3 == 1 {
                    subscribers.push((viewer, at % 2 == 0));
                }
                Ruleset {
                    id: 4 + at as u64 * 3,
                    name: (*name).to_owned(),
                    // The owner is gone if their access was removed.
                    owner_id: (at % 7 != 5).then_some(owner.id),
                    owner: (at % 7 != 5).then(|| owner.name.clone()),
                    rules: if at % 6 == 4 { 0 } else { rng.range(1, 14) },
                    webhooks: rng.range(0, 4),
                    subscribers,
                }
            })
            .collect();
        found.sort_by_key(|one| one.name.to_lowercase());
        let mut frame = Frame::new("Rulesets", addresses::RULESETS);
        frame.subscriptions = found
            .iter()
            .filter_map(|one| one.subscription(viewer))
            .collect();
        Rulesets {
            frame,
            found,
            own: webhooks(rng, hooks),
            problem,
        }
    };

    let route = "/wabbit/rulesets";
    pages.push(Page::new(
        "wabbit_rulesets",
        route,
        Who::User,
        rulesets(250, 16, 4, None),
        show,
    ));
    pages.push(Page::new(
        "wabbit_rulesets_as_admin",
        route,
        Who::Admin,
        rulesets(251, 11, 1, None),
        show,
    ));
    pages.push(Page::new(
        "wabbit_rulesets_none",
        route,
        Who::User,
        rulesets(252, 0, 0, None),
        show,
    ));
    pages.push(Page::new(
        "wabbit_webhook_not_on_discord",
        "POST /wabbit/webhooks",
        Who::User,
        rulesets(253, 0, 3, Some("That webhook does not exist on Discord.")),
        webhook_refused,
    ));
}
