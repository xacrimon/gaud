use std::fmt::Write;

/// How far back the graph goes, in seconds.
pub const SHOWN: i64 = 86_400;

pub const WIDTH: f64 = 260.0;
pub const HEIGHT: f64 = 56.0;
// Counts further apart than this aren't connected by a line.
pub const GAP: i64 = 600;

/// The pilots in a system at one count.
pub struct Counted {
    pub at: i64,
    pub in_space: u32,
    pub docked: u32,
    /// False if either number is an estimate.
    pub exact: bool,
}

pub fn path(counts: &[Counted], count: fn(&Counted) -> u32, now: i64, most: u32) -> String {
    let mut steps = String::new();
    let mut before: Option<i64> = None;

    for one in counts {
        let x = WIDTH * (1.0 - (now - one.at) as f64 / SHOWN as f64);
        // We leave some space at the top and bottom so that the stroke isn't cut off.
        let y = HEIGHT - 1.0 - (HEIGHT - 2.0) * f64::from(count(one)) / f64::from(most.max(1));
        let joined = before.is_some_and(|before| one.at - before <= GAP);
        write!(steps, "{}{x:.1} {y:.1}", if joined { 'L' } else { 'M' }).unwrap();
        before = Some(one.at);
    }

    steps
}
