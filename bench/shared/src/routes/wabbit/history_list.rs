use super::addresses;
use super::filter_fields::{self, Asked};
use super::filters::{self, Mistakes};
use super::frame::Frame;
use super::marks::Band;
use crate::data::{NOW, Rng, System, Universe};
use crate::{Page, View, Who, fmt};

/// Changes per page.
pub const LIMIT: usize = 100;

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    CynoField,
    CynoGenerator,
    Interference,
}

pub struct Change {
    pub kind: Kind,
    pub system: System,
    // The levels before and after the change.
    pub was: u32,
    pub now: u32,
    /// The highest level it has had.
    pub most: u32,
    pub since: i64,
    pub since_known: bool,
    /// When we noticed the change.
    pub at: i64,
    /// False if it happened while nobody was watching.
    pub seen: bool,
}

pub struct History {
    pub frame: Frame,
    pub asked: Asked,
    pub changes: Vec<Change>,
    /// The key of the last change, if there are more pages.
    pub older: Option<String>,
}

pub fn band(level: u32) -> Band {
    match level {
        1 => Band::Low,
        2 => Band::Medium,
        _ => Band::High,
    }
}

/// Describes a change of level on the map, such as `2 cynos lit`.
///
/// `most` is the highest level it has had.
pub fn changed(kind: Kind, was: u32, now: u32, most: u32) -> String {
    match kind {
        Kind::CynoField if now > was && now == 1 => "cyno lit".to_owned(),
        Kind::CynoField if now > was => format!("{now} cynos lit"),
        Kind::CynoField if now > 0 => format!("cyno gone, {now} still lit"),
        Kind::CynoField if most == 1 => "cyno gone".to_owned(),
        Kind::CynoField => format!("{most} cynos gone"),
        Kind::CynoGenerator if now > 0 => "new cyno generator".to_owned(),
        Kind::CynoGenerator => "cyno generator gone".to_owned(),
        Kind::Interference if now > was => format!("{} interference", band(now).text()),
        Kind::Interference if now > 0 => format!("interference down to {}", band(now).text()),
        Kind::Interference => "interference gone".to_owned(),
    }
}

/// For changes that happened while nobody was watching, where we don't know the exact time.
pub const UNSEEN: &str = "while nobody was watching";

/// Makes up the changes of a page whose newest one happened at `newest`.
pub fn changes(universe: &Universe, rng: &mut Rng, newest: i64, limit: usize) -> Vec<Change> {
    let mut at = newest;
    let mut found = Vec::with_capacity(limit);

    for _ in 0..limit {
        at -= rng.range(1, 1500) as i64;
        let kind = match rng.range(0, 100) {
            ..70 => Kind::CynoField,
            70..76 => Kind::CynoGenerator,
            _ => Kind::Interference,
        };
        let (was, now, most) = match kind {
            Kind::CynoField => {
                let most = if rng.chance(75) {
                    1
                } else {
                    rng.range(2, 6) as u32
                };
                match rng.range(0, 10) {
                    ..5 => (most - 1, most, most),
                    5..9 => (most, 0, most),
                    _ => (most + 1, most, most + 1),
                }
            }
            Kind::CynoGenerator => {
                let now = u32::from(rng.chance(60));
                (1 - now, now, 1)
            }
            Kind::Interference => {
                let was = rng.range(0, 4) as u32;
                let now = if was == 0 || was < 3 && rng.chance(50) {
                    was + 1
                } else {
                    was - 1
                };
                (was, now, was.max(now))
            }
        };
        found.push(Change {
            kind,
            system: universe.system(rng),
            was,
            now,
            most,
            since: at - (rng.unit() * rng.unit() * 40_000.0) as i64,
            since_known: !rng.chance(15),
            at,
            seen: !rng.chance(6),
        });
    }

    found
}

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let rng = &mut Rng::new(201);
    let route = "/wabbit/history";

    let found = changes(universe, rng, NOW - 40, LIMIT);
    let everything = History {
        frame: Frame::new("History", addresses::HISTORY),
        asked: Asked::default(),
        older: found
            .last()
            .map(|last| fmt::cursor(last.at, rng.range(1, 900_000))),
        changes: found,
    };
    pages.push(Page::new(
        "wabbit_history",
        route,
        Who::User,
        everything,
        View::History,
    ));

    let mut asked = Asked {
        typed: filter_fields::example(&[filters::Kind::CynoLit, filters::Kind::CynoGone]),
        ..Asked::default()
    };
    asked.typed.at_least = "2".to_owned();
    asked.scrolled.period.since = fmt::local_input(NOW - 30 * 86_400);
    asked.scrolled.before = fmt::cursor(NOW - 90_000, rng.range(1, 900_000));
    let filtered = History {
        frame: Frame::new("History", addresses::HISTORY),
        asked,
        changes: changes(universe, rng, NOW - 90_000, 63),
        older: None,
    };
    pages.push(Page::new(
        "wabbit_history_filtered_page_2",
        route,
        Who::User,
        filtered,
        View::History,
    ));

    let mut asked = Asked {
        typed: filter_fields::example(&[filters::Kind::InterferenceRose]),
        mistakes: Mistakes(vec![
            (
                "at_least",
                "Not a number of cynos or an interference band.".to_owned(),
            ),
            (
                "places",
                "No system or region is named \"Belcro\".".to_owned(),
            ),
        ]),
        ..Asked::default()
    };
    asked.typed.at_least = "sevn".to_owned();
    asked.typed.places = "Ashen Reach, Belcro 5 jumps".to_owned();
    let mistaken = History {
        frame: Frame::new("History", addresses::HISTORY),
        asked,
        changes: Vec::new(),
        older: None,
    };
    pages.push(Page::new(
        "wabbit_history_with_mistakes",
        route,
        Who::User,
        mistaken,
        View::History,
    ));
}
