use super::addresses;
use super::frame::Frame;
use crate::data::{NOW, Rng, Role, Universe};
use crate::{App, Page, View, Who};

/// The maximum length of the names of rulesets, rules and webhooks.
pub const MAX_NAME: u32 = 64;
pub const MAX_URL: u32 = 500;

pub struct Ruleset {
    pub id: u64,
    pub name: String,
    pub owner_id: Option<u64>,
    pub owner: Option<String>,
    pub rules: u64,
    pub webhooks: u64,
    /// Whether each subscriber wants sound, by character id.
    pub subscribers: Vec<(u64, bool)>,
}

impl Ruleset {
    /// Returns whether a character wants sound, or `None` if they aren't subscribed.
    pub fn subscription(&self, character_id: u64) -> Option<bool> {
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
    pub frame: Frame,
    pub found: Vec<Ruleset>,
    pub own: Vec<Webhook>,
    /// The reason a webhook couldn't be added.
    pub problem: Option<&'static str>,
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

pub const NAMES: [&str; 16] = [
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
pub const WEBHOOKS: [&str; 5] = [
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
        View::Rulesets,
    ));
    pages.push(Page::new(
        "wabbit_rulesets_as_admin",
        route,
        Who::Admin,
        rulesets(251, 11, 1, None),
        View::Rulesets,
    ));
    pages.push(Page::new(
        "wabbit_rulesets_none",
        route,
        Who::User,
        rulesets(252, 0, 0, None),
        View::Rulesets,
    ));
    pages.push(Page::new(
        "wabbit_webhook_not_on_discord",
        "POST /wabbit/webhooks",
        Who::User,
        rulesets(253, 0, 3, Some("That webhook does not exist on Discord.")),
        View::WebhookRefused,
    ));
}
