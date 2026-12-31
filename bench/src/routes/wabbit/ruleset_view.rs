//! The page of a ruleset, with its rules in order and where its alerts are sent.

use super::count_fields::{self, Of, Together, TypedCount};
use super::filters::{Kind, Mistakes, Source, Typed};
use super::frame::{self, Frame};
use super::ruleset_list::{self, MAX_NAME, Webhook, may_change, viewer_id};
use super::{addresses, desktop, filter_fields, listing};
use crate::components::{self, FIELD, LABEL, SUBMIT};
use crate::data::{Rng, Universe};
use crate::{App, Page, Who};
use gaud::{Html, component, html, text};

const TARGET: &str = "wabbit-ruleset";
const MAX_MENTION: u32 = 40;

const NOTE: &str = "font-mono text-xs text-ink-muted";

static NO_MISTAKES: Mistakes = Mistakes(Vec::new());

#[derive(Clone, Copy, PartialEq)]
enum Effect {
    Alert,
    Ignore,
}

impl Effect {
    const EVERY: [Effect; 2] = [Effect::Alert, Effect::Ignore];

    /// Returns the value that the form posts.
    fn value(self) -> &'static str {
        match self {
            Effect::Alert => "alert",
            Effect::Ignore => "ignore",
        }
    }
}

#[derive(Clone, Copy)]
enum Counted {
    /// Pilots who arrived at or left a place within some minutes.
    Moved(u64),
    /// Pilots who are in local or on a grid at the same time.
    There(Source),
}

#[derive(Clone, Copy)]
struct Count {
    at_least: u64,
    of: Counted,
    by_group: bool,
}

impl Count {
    /// Returns the form values for the count.
    fn typed_out(count: Option<Count>) -> TypedCount {
        let Some(count) = count else {
            return TypedCount::default();
        };
        let (of, minutes) = match count.of {
            Counted::Moved(minutes) => (Of::Moved, minutes.to_string()),
            Counted::There(Source::Local) => (Of::InLocal, TypedCount::default().minutes),
            Counted::There(_) => (Of::OnGrid, TypedCount::default().minutes),
        };
        TypedCount {
            pilots_counted: count.at_least.to_string(),
            of,
            minutes,
            together: if count.by_group {
                Together::Group
            } else {
                Together::All
            },
        }
    }

    /// Describes the count, like `10 pilots of one alliance or corporation within 2 minutes`.
    fn about(&self) -> String {
        let of = if self.by_group {
            " of one alliance or corporation"
        } else {
            ""
        };
        let who = format!("{} pilots{of}", self.at_least);
        match self.of {
            Counted::Moved(1) => format!("{who} within 1 minute"),
            Counted::Moved(minutes) => format!("{who} within {minutes} minutes"),
            Counted::There(source) => format!("{who} {} at once", source.place()),
        }
    }
}

/// The form values of a rule.
#[derive(Clone)]
struct TypedRule {
    name: String,
    effect: Effect,
    filter: Typed,
}

struct Rule {
    id: u64,
    typed: TypedRule,
    /// `None` if the rule applies to single events.
    count: Option<Count>,
}

/// A webhook attached to a ruleset.
struct Destination {
    webhook_id: u64,
    name: String,
    owner_id: u64,
    owner: String,
    /// Who to ping, in Discord's mention syntax.
    mention: Option<String>,
    refused: Option<String>,
}

struct Ruleset {
    id: u64,
    name: String,
    owner_id: Option<u64>,
    owner: Option<String>,
    /// In the order they are tried.
    rules: Vec<Rule>,
    webhooks: Vec<Destination>,
}

/// A rule that couldn't be saved because of mistakes in the form.
struct Mistyped {
    /// `None` for a new rule.
    rule_id: Option<u64>,
    typed: TypedRule,
    count: TypedCount,
    /// Keyed by the field of the filter or the count, or `""` if it is about the rule as a whole.
    mistakes: Mistakes,
}

pub struct Shown {
    frame: Frame,
    ruleset: Ruleset,
    /// The viewer's webhooks.
    own: Vec<Webhook>,
    /// The rulesets the viewer subscribes to by id, and whether they want sound.
    subscriptions: Vec<(u64, bool)>,
    mistyped: Option<Mistyped>,
    /// The reason a webhook couldn't be attached.
    problem: Option<&'static str>,
}

fn show<'a>(cx: &'a App, data: &'a Shown) -> Html<'a> {
    html!(cx, @frame::page(&data.frame) { @render(data) })
}

fn changed<'a>(cx: &'a App, data: &'a Shown) -> Html<'a> {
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
        div id=<TARGET> {
            @components::section_head(&ruleset.name) {
                @components::note { "by " (ruleset.owner.as_deref().unwrap_or("nobody")) }
                @components::actions {
                    a class="font-mono text-xs text-ink-muted hover:text-accent" href=<addresses::RULESETS> {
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
    let kinds: Vec<String> = typed.kinds.iter().map(|kind| kind.words()).collect();
    let kinds = kinds.join(", ");
    let by = if kinds.is_empty() { "" } else { "by" };
    let anything = if count.is_none() { "anything" } else { "" };
    let places = if typed.places.is_empty() {
        "any system"
    } else {
        &typed.places
    };
    let parts = [
        (
            "",
            if kinds.is_empty() {
                anything.to_owned()
            } else {
                kinds
            },
        ),
        (by, count.map(|count| count.about()).unwrap_or_default()),
        ("at least", typed.at_least.clone()),
        ("of ships", typed.ships.clone()),
        ("of alliances", typed.alliances.clone()),
        ("of corporations", typed.corporations.clone()),
        ("of pilots", typed.pilots.clone()),
        ("named", typed.sites.clone()),
        ("in", places.to_owned()),
        ("but not in", typed.exclude.clone()),
    ];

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
                a class="text-ink hover:text-accent" href=<addresses::RULESETS> { "add a webhook" }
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

const RULE_NAMES: [&str; 12] = [
    "blues",
    "capitals jumping",
    "cynos lit nearby",
    "black ops & bridges",
    "gangs of five in local",
    "freighters on the <home> gate",
    "hostile alliance undocks",
    "scouts",
    "interference rising",
    "flashpoints",
    "fleet warping in",
    "anything in the pocket",
];
const MENTIONS: [&str; 3] = ["@here", "<@&1040000000000000001>", "@everyone"];

/// Returns a few names from `names`, separated by commas.
fn some_of<'a>(rng: &mut Rng, most: u64, mut names: impl FnMut(&mut Rng) -> &'a str) -> String {
    let picked: Vec<&str> = (0..rng.range(1, most + 1)).map(|_| names(rng)).collect();
    picked.join(", ")
}

/// Makes up the rule at `at` of a ruleset.
fn rule(universe: &Universe, rng: &mut Rng, at: usize) -> Rule {
    let alliances = |rng: &mut Rng| some_of(rng, 4, |rng| &rng.pick(&universe.alliances).name);
    let systems = |rng: &mut Rng| some_of(rng, 3, |rng| &rng.pick(&universe.systems).name);
    let ships = |rng: &mut Rng| some_of(rng, 3, |rng| &universe.ship(rng).group.name);
    let mut filter = Typed::default();
    let mut effect = Effect::Alert;
    let mut count = None;

    match at % RULE_NAMES.len() {
        0 => {
            effect = Effect::Ignore;
            filter.alliances = alliances(rng);
            filter.corporations = universe.corporation(rng).named.name.clone();
        }
        1 => {
            filter.kinds = vec![Kind::JumpedIn, Kind::JumpedOut];
            filter.ships = "capital, supercapital".to_owned();
            filter.places = format!("{} 7 ly", systems(rng));
        }
        2 => {
            filter.kinds = vec![Kind::CynoLit, Kind::GeneratorUp];
            filter.at_least = "2".to_owned();
            filter.places = format!("{} 5 jumps", rng.pick(&universe.systems).name);
            filter.exclude = systems(rng);
        }
        3 => {
            filter.kinds = vec![Kind::Arrived, Kind::WarpedIn, Kind::Undocked];
            filter.ships = format!("black ops, {}", ships(rng));
        }
        4 => {
            count = Some(Count {
                at_least: 5,
                of: Counted::There(Source::Local),
                by_group: true,
            });
            filter.places = systems(rng);
        }
        5 => {
            filter.kinds = vec![Kind::TookGate, Kind::Destroyed];
            filter.ships = "freighter, jump freighter".to_owned();
            filter.places = systems(rng);
        }
        6 => {
            filter.kinds = vec![Kind::Undocked];
            filter.alliances = alliances(rng);
            filter.places = systems(rng);
        }
        7 => {
            effect = Effect::Ignore;
            filter.pilots = some_of(rng, 5, |rng| &universe.pilot(rng).character.name);
        }
        8 => {
            filter.kinds = vec![Kind::InterferenceRose];
            filter.at_least = "medium".to_owned();
            filter.places = systems(rng);
        }
        9 => {
            filter.kinds = vec![Kind::SiteAppeared];
            filter.sites = "World Ark Assault Flashpoint, Stellar Observation Post".to_owned();
        }
        10 => {
            filter.kinds = vec![Kind::WarpedIn, Kind::Arrived];
            count = Some(Count {
                at_least: rng.range(8, 30),
                of: Counted::Moved(rng.range(1, 5)),
                by_group: false,
            });
            filter.exclude = rng.pick(&universe.systems).name.clone();
        }
        _ => {
            filter.kinds = vec![Kind::EnteredSystem, Kind::LeftSystem];
            filter.places = systems(rng);
        }
    }

    Rule {
        id: 100 + at as u64 * 7,
        typed: TypedRule {
            name: RULE_NAMES[at % RULE_NAMES.len()].to_owned(),
            effect,
            filter,
        },
        count,
    }
}

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let viewer = universe.viewer(None);
    let shown = |seed,
                 id: u64,
                 name: &str,
                 owner: Option<usize>,
                 rules: usize,
                 hooks: usize,
                 own: usize| {
        let rng = &mut Rng::new(seed);
        let owner = owner.map(|at| &universe.pilots[at].character);
        let webhooks = (0..hooks)
            .map(|at| {
                let by = if at % 3 == 1 {
                    &viewer.name
                } else {
                    &universe.pilot(rng).character.name
                };
                Destination {
                    webhook_id: 20 + at as u64 * 5,
                    name: [
                        "alliance intel",
                        "standing fleet",
                        "caps & supers",
                        "home <defence>",
                    ][at % 4]
                        .to_owned(),
                    owner_id: if at % 3 == 1 {
                        viewer.character_id
                    } else {
                        90_000_000 + at as u64
                    },
                    owner: by.clone(),
                    mention: (at % 2 == 0).then(|| MENTIONS[at / 2 % 3].to_owned()),
                    refused: (at == 3).then(|| ruleset_list::REFUSED[1].to_owned()),
                }
            })
            .collect();
        let mut frame = Frame::new(name, addresses::ruleset(id));
        let subscriptions: Vec<(u64, bool)> = match seed % 3 {
            0 => vec![(4, false), (id, true), (31, false)],
            1 => vec![(id, false)],
            _ => Vec::new(),
        };
        frame.subscriptions = subscriptions.iter().map(|(_, sound)| *sound).collect();
        Shown {
            frame,
            ruleset: Ruleset {
                id,
                name: name.to_owned(),
                owner_id: owner.map(|owner| owner.id),
                owner: owner.map(|owner| owner.name.clone()),
                rules: (0..rules).map(|at| rule(universe, rng, at)).collect(),
                webhooks,
            },
            own: ruleset_list::webhooks(rng, own),
            subscriptions,
            mistyped: None,
            problem: None,
        }
    };

    let route = "/wabbit/rulesets/{id}";
    pages.push(Page::new(
        "wabbit_ruleset",
        route,
        Who::User,
        shown(261, 7, "capitals & supers", Some(41), 12, 4, 3),
        show,
    ));
    pages.push(Page::new(
        "wabbit_ruleset_of_another",
        route,
        Who::User,
        shown(262, 22, "roaming gangs", Some(93), 9, 2, 0),
        show,
    ));
    pages.push(Page::new(
        "wabbit_ruleset_without_rules",
        route,
        Who::Admin,
        shown(260, 34, "staging <north>", None, 0, 0, 2),
        show,
    ));

    let mut wrong = shown(263, 7, "capitals & supers", Some(41), 12, 4, 3);
    let rule = &wrong.ruleset.rules[1];
    let mut typed = rule.typed.clone();
    typed.filter.ships = "capital, Nidhogur".to_owned();
    typed.filter.places.push_str(", Jita 500 jumps");
    wrong.mistyped = Some(Mistyped {
        rule_id: Some(rule.id),
        typed,
        count: TypedCount {
            pilots_counted: "1".to_owned(),
            of: Of::Moved,
            minutes: "90".to_owned(),
            together: Together::Group,
        },
        mistakes: Mistakes(vec![
            (
                "ships",
                "There is no ship or group of ships named Nidhogur. Did you mean Nidhoggur?"
                    .to_owned(),
            ),
            (
                "places",
                "Jita 500 jumps is not a whole number of jumps up to 100.".to_owned(),
            ),
            (
                "pilots_counted",
                "Enter a number of pilots from 2 to 9999.".to_owned(),
            ),
            (
                "minutes",
                "Enter a number of minutes from 1 to 15.".to_owned(),
            ),
        ]),
    });
    pages.push(Page::new(
        "wabbit_rule_with_mistakes",
        "POST /wabbit/rulesets/{id}/rules/{rule}",
        Who::User,
        wrong,
        changed,
    ));

    let mut refused = shown(264, 22, "roaming gangs", Some(41), 5, 1, 2);
    refused.mistyped = Some(Mistyped {
        rule_id: None,
        typed: TypedRule {
            name: "everyone who moves".to_owned(),
            effect: Effect::Alert,
            filter: Typed {
                kinds: vec![Kind::Arrived, Kind::Left],
                places: universe.systems[12].name.clone(),
                ..Typed::default()
            },
        },
        count: TypedCount::default(),
        mistakes: Mistakes(vec![(
            "",
            "Name some ships, alliances, corporations or pilots, or use a count. Otherwise this alerts on \
             everyone who comes and goes."
                .to_owned(),
        )]),
    });
    pages.push(Page::new(
        "wabbit_rule_not_allowed",
        "POST /wabbit/rulesets/{id}/rules",
        Who::User,
        refused,
        changed,
    ));
}
