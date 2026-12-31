//! The page with alerts from the rulesets a user subscribes to, newest first.

use super::addresses;
use super::filters::Source;
use super::frame::{self, Frame};
use super::listing::{self, CELL};
use super::paging::{self, Scrolled};
use crate::data::{NOW, Rng, Universe};
use crate::{App, Page, Who, components, fmt};
use gaud::{Html, component, html};

/// Alerts per page.
const LIMIT: usize = 100;

/// An alert together with its text and the names of its rule and ruleset.
struct Told {
    id: u64,
    at: i64,
    source: Source,
    system_id: u64,
    /// The URL of the page the alert is about.
    about: String,
    ruleset: String,
    rule: String,
    text: String,
}

struct Alerts {
    frame: Frame,
    asked: Scrolled,
    found: Vec<Told>,
    /// The id the next page continues from, if there is one.
    older: Option<u64>,
}

fn alerts_page<'a>(cx: &'a App, alerts: &'a Alerts) -> Html<'a> {
    html!(cx,
        @frame::page(&alerts.frame) {
            @render(&alerts.found, &alerts.asked, alerts.older)
        }
    )
}

/// Renders a page of alerts. `older` is the id the next page continues from, if there is one.
#[component]
fn render(cx: &App, found: &[Told], asked: &Scrolled, older: Option<u64>) -> Html {
    let period = &asked.period;
    let scroller = paging::scroller(
        cx,
        (!asked.before.is_empty()).then(|| link(&period.since, &period.until, "")),
        older.map(|older| link(&period.since, &period.until, &older.to_string())),
    );
    let nothing = if period.since.is_empty() && period.until.is_empty() {
        "No alerts yet. Alerts from the rulesets you subscribe to show up here."
    } else {
        "No alerts in this period."
    };

    html!(cx,
        @components::section_head(
            "alerts",
            Some("from the rulesets you subscribe to, newest first"),
            scroller.as_ref().map(Html::by_ref),
        )
        form class="border-b border-line px-4 py-3" action=(addresses::ALERTS) {
            @paging::period_row(period, &|since, until| link(since, until, ""))
        }
        @if found.is_empty() {
            @components::empty(nothing)
        } @else {
            @listing::table_of(&["time", "alert", ""]) {
                @for told in found {
                    @row(told)
                }
            }
        }
        @paging::foot(scroller.as_ref().map(Html::by_ref))
    )
}

/// Returns the URL of the list for a period, starting after the alert `before` if it's set.
fn link(since: &str, until: &str, before: &str) -> String {
    paging::link(
        addresses::ALERTS,
        &[("from", since), ("until", until), ("before", before)],
    )
}

const LINK: &str = "text-ink-muted hover:text-accent";

#[component]
fn row(cx: &App, told: &Told) -> Html {
    html!(cx,
        tr class="border-b border-line-soft" {
            td class={ (CELL) " text-ink-muted md:whitespace-nowrap" } { (fmt::timestamp(told.at)) }
            // `w-full` makes this cell take the remaining width.
            td class={ (CELL) " w-full wrap-anywhere text-ink-strong" } {
                (told.text)
                span class="block text-ink-muted" { (told.ruleset) ": " (told.rule) }
            }
            td class="px-4 py-1.5 text-right font-mono text-xs whitespace-nowrap" {
                a class=(LINK) href=(told.about) { (source_name(told.source)) }
                " "
                @if told.source == Source::Map {
                    a class={ (LINK) " ml-2" } href=(addresses::history_of(told.system_id)) { "history" }
                }
            }
        }
    )
}

fn source_name(source: Source) -> &'static str {
    match source {
        Source::Map => "map",
        Source::Grid => "grid",
        Source::Local => "local",
        Source::Sites => "sites",
    }
}

const RULESETS: [(&str, &[&str]); 4] = [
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
fn told(universe: &Universe, rng: &mut Rng, source: Source) -> (u64, String, String) {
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
fn alerts(universe: &Universe, rng: &mut Rng, newest: i64, limit: usize) -> Vec<Told> {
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
        alerts_page,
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
        alerts_page,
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
        alerts_page,
    ));
}
