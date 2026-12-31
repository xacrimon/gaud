use super::addresses;
use super::frame::Frame;
use super::pilot_graph::{self, Counted};
use crate::data::{NOW, Rng, Universe};
use crate::{Page, View, Who};

/// A kind of data about systems that the stream sends.
#[derive(Clone, Copy)]
pub enum Layer {
    Cynos,
    Interference,
    Pilots,
    Activity,
}

impl Layer {
    pub fn name(self) -> &'static str {
        match self {
            Layer::Cynos => "cynos",
            Layer::Interference => "interference",
            Layer::Pilots => "pilots",
            Layer::Activity => "activity",
        }
    }
}

// The names of the overlays, which are the rows of the legend. The scripts decide how to draw
// one based on its name. An interference band is the overlay with its name.
pub const FIELDS: &str = "fields";
pub const GENERATORS: &str = "generators";

/// The config as JSON, which never changes.
pub const CONFIG: &str = concat!(
    r#"{"star_map":"/api/wabbit/star_map","live":"/api/wabbit/live","#,
    r#""card":"/_/wabbit/map/system?id=","history":"/wabbit/history?places=%23","#,
    r#""system":"/system/","heard":"heard","layers":{"#,
    r#""cynos":["id","level","since","since_known"],"#,
    r#""generators":["id","level","since","since_known"],"#,
    r#""interference":["id","level","since","since_known"],"#,
    r#""pilots":["id","in_space","in_space_exact","docked","docked_exact"],"#,
    r#""activity":["id","jumps","ship_kills","pod_kills","npc_kills"]},"overlays":["#,
    r#"{"name":"fields","layer":"cynos","level":null,"named":true},"#,
    r#"{"name":"generators","layer":"generators","level":null,"named":false},"#,
    r#"{"name":"low","layer":"interference","level":1,"named":false},"#,
    r#"{"name":"medium","layer":"interference","level":2,"named":false},"#,
    r#"{"name":"high","layer":"interference","level":3,"named":false}],"#,
    r#""bands":["low","medium","high"]}"#,
);

/// A value that the map can colour systems by.
pub struct Measure {
    pub layer: Layer,
    /// The field of a row in the layer.
    pub field: &'static str,
    pub name: &'static str,
    /// Systems with this many or more get the brightest colour.
    pub most: u32,
}

pub const MEASURES: [Measure; 5] = [
    Measure {
        layer: Layer::Pilots,
        field: "in_space",
        name: "pilots in space",
        most: 500,
    },
    Measure {
        layer: Layer::Pilots,
        field: "docked",
        name: "pilots docked",
        most: 500,
    },
    Measure {
        layer: Layer::Activity,
        field: "jumps",
        name: "jumps, last hour",
        most: 1000,
    },
    Measure {
        layer: Layer::Activity,
        field: "ship_kills",
        name: "ships killed, last hour",
        most: 50,
    },
    Measure {
        layer: Layer::Activity,
        field: "npc_kills",
        name: "npcs killed, last hour",
        most: 2000,
    },
];

/// What local looked like when the card of a system was asked for.
pub enum Local {
    /// The system is watched, and has this many pilots in local.
    Live(u64),
    /// When it was last watched.
    LastWatched(i64),
}

pub struct OnMap {
    pub system_id: u64,
    /// `None` if the system was never watched.
    pub local: Option<Local>,
    pub counts: Vec<Counted>,
}

/// Makes up the counts of a day, which EVE takes every 3 minutes.
pub fn counts(rng: &mut Rng, now: i64) -> Vec<Counted> {
    let mut found = Vec::new();
    let (mut in_space, mut docked) = (rng.range(5, 400) as i64, rng.range(20, 900) as i64);
    let mut at = now - pilot_graph::SHOWN + rng.range(0, 180) as i64;

    while at <= now {
        in_space = (in_space + rng.range(0, 21) as i64 - 10).max(0);
        docked = (docked + rng.range(0, 31) as i64 - 15).max(0);
        // Some counts are missing, which leaves a gap in the graph if it's enough of them.
        if rng.chance(1) {
            at += 180 * rng.range(2, 12) as i64;
        }
        found.push(Counted {
            at,
            in_space: in_space as u32,
            docked: docked as u32,
            exact: !rng.chance(4),
        });
        at += 180;
    }

    found
}

pub fn add(universe: &Universe, pages: &mut Vec<Page>) {
    let rng = &mut Rng::new(200);
    let mut frame = Frame::new("Live map", addresses::MAP);
    frame.full_width = true;
    pages.push(Page::new(
        "wabbit_map",
        "/wabbit/map",
        Who::User,
        frame,
        View::Map,
    ));

    let route = "/_/wabbit/map/system";
    let watched = OnMap {
        system_id: universe.system(rng).id,
        local: Some(Local::Live(rng.range(900, 2400))),
        counts: counts(rng, NOW),
    };
    pages.push(Page::new(
        "wabbit_map_system",
        route,
        Who::User,
        watched,
        View::MapSystem,
    ));
    let once = OnMap {
        system_id: universe.system(rng).id,
        local: Some(Local::LastWatched(NOW - rng.range(3600, 900_000) as i64)),
        counts: Vec::new(),
    };
    pages.push(Page::new(
        "wabbit_map_system_without_graph",
        route,
        Who::User,
        once,
        View::MapSystem,
    ));
}
