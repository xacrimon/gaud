//! How numbers and times are written on the pages.

use maud::{Output, ToHtml};
use shared::fmt::{Far, Grouped, civil, far};
pub use shared::fmt::{local_input, security};
use std::fmt::{self, Display};

/// An amount of ISK with a unit, such as `431.50k` or `2.30b`.
pub struct Isk(pub f64);

impl ToHtml for Isk {
    fn append_html_to(&self, output: &mut Output) {
        let (value, unit) = shared::fmt::isk(self.0);
        output.push(format_args!("{value:.2}{unit}"));
    }
}

/// A number with thousands separators, such as `1,234,567`.
pub struct Number(pub u64);

impl ToHtml for Number {
    fn append_html_to(&self, output: &mut Output) {
        // XSS-SAFETY: These are only digits and commas.
        output.push_already_escaped(Grouped::new(self.0).as_str());
    }
}

/// The date and time in UTC, down to the minute.
pub struct Timestamp(pub i64);

impl ToHtml for Timestamp {
    fn append_html_to(&self, output: &mut Output) {
        let (year, month, day, hour, minute, _) = civil(self.0);
        output.push(format_args!(
            "{year}-{month:02}-{day:02} {hour:02}:{minute:02}"
        ));
    }
}

/// The time of day in UTC, down to the second.
pub struct TimeOfDay(pub i64);

impl ToHtml for TimeOfDay {
    fn append_html_to(&self, output: &mut Output) {
        let (.., hour, minute, second) = civil(self.0);
        output.push(format_args!("{hour:02}:{minute:02}:{second:02}"));
    }
}

/// The time of day in UTC, down to the minute.
pub struct Clock(pub i64);

impl ToHtml for Clock {
    fn append_html_to(&self, output: &mut Output) {
        let (.., hour, minute, _) = civil(self.0);
        output.push(format_args!("{hour:02}:{minute:02}"));
    }
}

/// The date in UTC.
pub struct Date(pub i64);

impl ToHtml for Date {
    fn append_html_to(&self, output: &mut Output) {
        let (year, month, day, ..) = civil(self.0);
        output.push(format_args!("{year}-{month:02}-{day:02}"));
    }
}

/// A distance in km, or in AU if it's a million km or more.
pub struct Distance(pub f64);

impl ToHtml for Distance {
    fn append_html_to(&self, output: &mut Output) {
        match far(self.0) {
            Far::Km(km) => {
                output.push(Number(km));
                output.push(" km");
            }
            Far::Au(au) => output.push(format_args!("{au:.1} AU")),
        }
    }
}

/// A duration the way the wabbit pages write it, such as `3m 20s` or `2h 5m`.
pub fn lasted(seconds: i64) -> impl Display {
    fmt::from_fn(move |f| match seconds {
        ..60 => write!(f, "{seconds}s"),
        60..3600 => write!(f, "{}m {}s", seconds / 60, seconds % 60),
        3600..86_400 => write!(f, "{}h {}m", seconds / 3600, seconds / 60 % 60),
        _ => write!(f, "{}d {}h", seconds / 86_400, seconds / 3600 % 24),
    })
}

/// A duration in whole minutes with at most two units: `5m`, `2h 5m`, `3d 4h`.
pub fn duration(seconds: i64) -> impl Display {
    let (days, hours, minutes) = (seconds / 86_400, seconds / 3600 % 24, seconds / 60 % 60);
    fmt::from_fn(move |f| match (days, hours, minutes) {
        (0, 0, _) => write!(f, "{minutes}m"),
        (0, _, 0) => write!(f, "{hours}h"),
        (0, _, _) => write!(f, "{hours}h {minutes}m"),
        (_, 0, _) => write!(f, "{days}d"),
        _ => write!(f, "{days}d {hours}h"),
    })
}

/// How long someone or something was there, such as `3m` or `within a minute`.
///
/// If the time isn't `known`, it was there for at least that long.
pub fn stay(seconds: i64, known: bool) -> impl Display {
    fmt::from_fn(move |f| match (seconds < 60, known) {
        (true, true) => f.write_str("within a minute"),
        (true, false) => f.write_str("at least a moment"),
        (false, true) => write!(f, "{}", duration(seconds)),
        (false, false) => write!(f, "at least {}", duration(seconds)),
    })
}

/// A number with its noun, such as `1 jump` or `3 jumps`.
pub fn counted(number: impl Into<u64>, what: &str) -> impl Display {
    let number = number.into();
    fmt::from_fn(move |f| {
        let plural = if number == 1 { "" } else { "s" };
        write!(f, "{number} {what}{plural}")
    })
}
