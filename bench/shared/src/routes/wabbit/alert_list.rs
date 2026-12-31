use super::addresses;
use super::filters::Source;
use super::frame::Frame;
use super::paging::{self, Scrolled};
use crate::data::{NOW, Rng, Universe};
use crate::{Page, View, Who, fmt};

/// Alerts per page.
pub const LIMIT: usize = 100;

/// An alert together with its text and the names of its rule and ruleset.
pub struct Told {
    pub id: u64,
    pub at: i64,
    pub source: Source,
    pub system_id: u64,
    /// The URL of the page the alert is about.
    pub about: String,
    pub ruleset: String,
    pub rule: String,
    pub text: String,
}

pub struct Alerts {
    pub frame: Frame,
    pub asked: Scrolled,
    pub found: Vec<Told>,
    /// The id the next page continues from, if there is one.
    pub older: Option<u64>,
}

/// Returns the URL of the list for a period, starting after the alert `before` if it's set.
pub fn link(since: &str, until: &str, before: &str) -> String {
    paging::link(
        addresses::ALERTS,
        &[("from", since), ("until", until), ("before", before)],
    )
}

pub fn source_name(source: Source) -> &'static str {
    match source {
        Source::Map => "map",
        Source::Grid => "grid",
        Source::Local => "local",
        Source::Sites => "sites",
    }
}

pub const RULESETS: [(&str, &[&str]); 4] = [
    (
        "Home defence",
        &[
            "cynos within 7 ly",
            "capitals on a grid",
            "20 or more in local",
        ],
    ),
    (
        "Staging & <friends>",
        &["hostile dreads", "anyone at the keepstar"],
    ),
    ("Pochven", &["observatory flashpoints", "world ark sites"]),
    (
        "\"Quiet\" pocket",
        &["neutrals in local", "interference rose", "gate camps"],
    ),
];

/// Makes up the system of an alert, its text and the URL of the page it is about.
pub fn told(universe: &Universe, rng: &mut Rng, source: Source) -> (u64, String, String) {
    let system = universe.system(rng);
    let place = match &system.region {
        Some(region) => format!("{} ({})", system.name, region.name),
        None => system.name.clone(),
    };
    let pilot = universe.pilot(rng);
    let corporation = &universe.corporations[pilot.corporation];
    let who = format!("{} [{}]", pilot.character.name, corporation.ticker);
    let ship = &universe.ship(rng).named.name;
    let structure = format!(
        "{} - {} Keep",
        system.name,
        rng.pick(&universe.alliances).name
    );

    let (text, about) = match source {
        Source::Map => {
            let what = *rng.pick(&[
                "cyno lit",
                "3 cynos lit",
                "new cyno generator",
                "high interference",
            ]);
            (
                format!("{what} in {place}, 4.2 LY from Belcor"),
                addresses::on_map(system.id),
            )
        }
        Source::Grid => {
            let page = addresses::grid(1_040_000_000_000 + rng.range(0, 900_000));
            if rng.chance(60) {
                let text = format!("{who} in a {ship} warped in, at {structure} in {place}");
                let pilots = format!("#{}", pilot.character.id);
                (text, paging::link(&page, &[("pilots", &pilots)]))
            } else {
                let alliance = rng.pick(&universe.alliances);
                let text = format!(
                    "{} pilots of {} arrived within 2 minutes, at {structure} in {place}: 9 {ship}, 4 Capsule",
                    rng.range(8, 60),
                    alliance.name,
                );
                (
                    text,
                    paging::link(&page, &[("alliances", &format!("#{}", alliance.id))]),
                )
            }
        }
        Source::Local => {
            let text = format!("{who} entered {place}, 3 jumps from Belcor");
            let pilots = format!("#{}", pilot.character.id);
            (
                text,
                paging::link(&addresses::local(system.id), &[("pilots", &pilots)]),
            )
        }
        Source::Sites => {
            let text = format!("World Ark Assault Flashpoint appeared in {place}");
            (
                text,
                paging::link(addresses::SITES, &[("places", &format!("#{}", system.id))]),
            )
        }
    };

    (system.id, text, about)
}

/// Makes up the alerts of a page whose newest one was sent at `newest`.
pub fn alerts(universe: &Universe, rng: &mut Rng, newest: i64, limit: usize) -> Vec<Told> {
    let mut at = newest;
    let mut id = 480_000 + rng.range(0, 90_000);

    (0..limit)
        .map(|_| {
            at -= rng.range(1, 2400) as i64;
            id -= rng.range(1, 40);
            let source = match rng.range(0, 100) {
                ..35 => Source::Map,
                35..70 => Source::Grid,
                70..92 => Source::Local,
                _ => Source::Sites,
            };
            let (ruleset, rules) = rng.pick(&RULESETS);
            let (system_id, text, about) = told(universe, rng, source);
            Told {
                id,
                at,
                source,
                system_id,
                about,
                ruleset: (*ruleset).to_owned(),
                rule: (*rng.pick(rules)).to_owned(),
                text,
            }
        })
        .collect()
}

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let rng = &mut Rng::new(202);
    let route = "/wabbit/alerts";

    let found = alerts(universe, rng, NOW - 25, LIMIT);
    let newest = Alerts {
        frame: Frame::new("Alerts", addresses::ALERTS),
        asked: Scrolled::default(),
        older: found.last().map(|last| last.id),
        found,
    };
    pages.push(Page::new(
        "wabbit_alerts",
        route,
        Who::User,
        newest,
        View::Alerts,
    ));

    let mut asked = Scrolled::default();
    asked.period.since = fmt::local_input(NOW - 7 * 86_400);
    asked.period.until = fmt::local_input(NOW - 2 * 86_400);
    let found = alerts(universe, rng, NOW - 3 * 86_400, 41);
    asked.before = (found[0].id + 3).to_string();
    let scrolled = Alerts {
        frame: Frame::new("Alerts", addresses::ALERTS),
        asked,
        found,
        older: None,
    };
    pages.push(Page::new(
        "wabbit_alerts_period_page_2",
        route,
        Who::User,
        scrolled,
        View::Alerts,
    ));

    let none = Alerts {
        frame: Frame::new("Alerts", addresses::ALERTS),
        asked: Scrolled::default(),
        found: Vec::new(),
        older: None,
    };
    pages.push(Page::new(
        "wabbit_alerts_empty",
        route,
        Who::User,
        none,
        View::Alerts,
    ));
}
