use super::addresses;
use super::count_fields::{Of, Together, TypedCount};
use super::filters::{Kind, Mistakes, Source, Typed};
use super::frame::Frame;
use super::ruleset_list::{self, Webhook};
use crate::data::{Rng, Universe};
use crate::{Page, View, Who};

pub const TARGET: &str = "wabbit-ruleset";
pub const MAX_MENTION: u32 = 40;

pub static NO_MISTAKES: Mistakes = Mistakes(Vec::new());

#[derive(Clone, Copy, PartialEq)]
pub enum Effect {
    Alert,
    Ignore,
}

impl Effect {
    pub const EVERY: [Effect; 2] = [Effect::Alert, Effect::Ignore];

    /// Returns the value that the form posts.
    pub fn value(self) -> &'static str {
        match self {
            Effect::Alert => "alert",
            Effect::Ignore => "ignore",
        }
    }
}

#[derive(Clone, Copy)]
pub enum Counted {
    /// Pilots who arrived at or left a place within some minutes.
    Moved(u64),
    /// Pilots who are in local or on a grid at the same time.
    There(Source),
}

#[derive(Clone, Copy)]
pub struct Count {
    pub at_least: u64,
    pub of: Counted,
    pub by_group: bool,
}

impl Count {
    /// Returns the form values for the count.
    pub fn typed_out(count: Option<Count>) -> TypedCount {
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
    pub fn about(&self) -> String {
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
pub struct TypedRule {
    pub name: String,
    pub effect: Effect,
    pub filter: Typed,
}

pub struct Rule {
    pub id: u64,
    pub typed: TypedRule,
    /// `None` if the rule applies to single events.
    pub count: Option<Count>,
}

/// A webhook attached to a ruleset.
pub struct Destination {
    pub webhook_id: u64,
    pub name: String,
    pub owner_id: u64,
    pub owner: String,
    /// Who to ping, in Discord's mention syntax.
    pub mention: Option<String>,
    pub refused: Option<String>,
}

pub struct Ruleset {
    pub id: u64,
    pub name: String,
    pub owner_id: Option<u64>,
    pub owner: Option<String>,
    /// In the order they are tried.
    pub rules: Vec<Rule>,
    pub webhooks: Vec<Destination>,
}

/// A rule that couldn't be saved because of mistakes in the form.
pub struct Mistyped {
    /// `None` for a new rule.
    pub rule_id: Option<u64>,
    pub typed: TypedRule,
    pub count: TypedCount,
    /// Keyed by the field of the filter or the count, or `""` if it is about the rule as a whole.
    pub mistakes: Mistakes,
}

pub struct Shown {
    pub frame: Frame,
    pub ruleset: Ruleset,
    /// The viewer's webhooks.
    pub own: Vec<Webhook>,
    /// The rulesets the viewer subscribes to by id, and whether they want sound.
    pub subscriptions: Vec<(u64, bool)>,
    pub mistyped: Option<Mistyped>,
    /// The reason a webhook couldn't be attached.
    pub problem: Option<&'static str>,
}

pub const RULE_NAMES: [&str; 12] = [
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
pub const MENTIONS: [&str; 3] = ["@here", "<@&1040000000000000001>", "@everyone"];

/// Returns a few names from `names`, separated by commas.
pub fn some_of<'a>(rng: &mut Rng, most: u64, mut names: impl FnMut(&mut Rng) -> &'a str) -> String {
    let picked: Vec<&str> = (0..rng.range(1, most + 1)).map(|_| names(rng)).collect();
    picked.join(", ")
}

/// Makes up the rule at `at` of a ruleset.
pub fn rule(universe: &Universe, rng: &mut Rng, at: usize) -> Rule {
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
        View::Ruleset,
    ));
    pages.push(Page::new(
        "wabbit_ruleset_of_another",
        route,
        Who::User,
        shown(262, 22, "roaming gangs", Some(93), 9, 2, 0),
        View::Ruleset,
    ));
    pages.push(Page::new(
        "wabbit_ruleset_without_rules",
        route,
        Who::Admin,
        shown(260, 34, "staging <north>", None, 0, 0, 2),
        View::Ruleset,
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
        View::RulesetChanged,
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
        View::RulesetChanged,
    ));
}

/// Returns the conditions of a rule in words, each with what goes in front of it. Those that
/// are empty aren't shown.
pub fn conditions(typed: &Typed, count: Option<Count>) -> [(&'static str, String); 10] {
    let kinds: Vec<String> = typed.kinds.iter().map(|kind| kind.words()).collect();
    let kinds = kinds.join(", ");
    let by = if kinds.is_empty() { "" } else { "by" };
    let anything = if count.is_none() { "anything" } else { "" };
    let places = if typed.places.is_empty() {
        "any system"
    } else {
        &typed.places
    };
    [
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
    ]
}
