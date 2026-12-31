//! How numbers and times are written on the pages.

use gaud::{Buffer, Fixed, Padded, Render, Text, html_to, text};
use shared::fmt::{Far, Grouped, civil, far};
pub use shared::fmt::{local_input, security};

/// An amount of ISK with a unit, such as `431.50k` or `2.30b`.
pub struct Isk(f64);

pub fn isk(value: f64) -> Isk {
    Isk(value)
}

/// A number with thousands separators, such as `1,234,567`.
pub struct Number(u64);

pub fn number(value: u64) -> Number {
    Number(value)
}

impl Render for Number {
    fn render_to(&self, buf: &mut Buffer) {
        buf.push_unescaped(Grouped::new(self.0).as_str());
    }
}

/// The date and time in UTC, down to the minute.
pub struct Timestamp(i64);

pub fn timestamp(unix: i64) -> Timestamp {
    Timestamp(unix)
}

/// The time of day in UTC, down to the second.
pub struct TimeOfDay(i64);

pub fn time_of_day(unix: i64) -> TimeOfDay {
    TimeOfDay(unix)
}

/// The time of day in UTC, down to the minute.
pub struct Clock(i64);

pub fn clock(unix: i64) -> Clock {
    Clock(unix)
}

/// The date in UTC.
pub struct Date(i64);

pub fn date(unix: i64) -> Date {
    Date(unix)
}

/// A distance in km, or in AU if it's a million km or more.
pub struct Distance(f64);

pub fn distance(metres: f64) -> Distance {
    Distance(metres)
}

/// A duration the way the wabbit pages write it, such as `3m 20s` or `2h 5m`.
pub struct Lasted(i64);

pub fn lasted(seconds: i64) -> Lasted {
    Lasted(seconds)
}

impl Render for Isk {
    fn render_to(&self, buf: &mut Buffer) {
        let (value, unit) = shared::fmt::isk(self.0);
        html_to!(buf, (Fixed(value, 2))(unit));
    }
}

impl Render for Timestamp {
    fn render_to(&self, buf: &mut Buffer) {
        let (year, month, day, hour, minute, _) = civil(self.0);
        html_to!(buf,
            (year) "-" (Padded(month, 2)) "-" (Padded(day, 2))
            " " (Padded(hour, 2)) ":" (Padded(minute, 2))
        );
    }
}

impl Render for TimeOfDay {
    fn render_to(&self, buf: &mut Buffer) {
        let (_, _, _, hour, minute, second) = civil(self.0);
        html_to!(buf, (Padded(hour, 2)) ":" (Padded(minute, 2)) ":" (Padded(second, 2)));
    }
}

impl Render for Clock {
    fn render_to(&self, buf: &mut Buffer) {
        let (_, _, _, hour, minute, _) = civil(self.0);
        html_to!(buf, (Padded(hour, 2)) ":" (Padded(minute, 2)));
    }
}

impl Render for Date {
    fn render_to(&self, buf: &mut Buffer) {
        let (year, month, day, ..) = civil(self.0);
        html_to!(buf, (year) "-" (Padded(month, 2)) "-" (Padded(day, 2)));
    }
}

impl Render for Distance {
    fn render_to(&self, buf: &mut Buffer) {
        match far(self.0) {
            Far::Km(km) => html_to!(buf, (number(km)) " km"),
            Far::Au(au) => html_to!(buf, (Fixed(au, 1)) " AU"),
        }
    }
}

impl Render for Lasted {
    fn render_to(&self, buf: &mut Buffer) {
        let seconds = self.0;
        match seconds {
            ..60 => html_to!(buf, (seconds) "s"),
            60..3600 => html_to!(buf, (seconds / 60) "m " (seconds % 60) "s"),
            3600..86_400 => html_to!(buf, (seconds / 3600) "h " (seconds / 60 % 60) "m"),
            _ => html_to!(buf, (seconds / 86_400) "d " (seconds / 3600 % 24) "h"),
        }
    }
}

impl Text for Isk {}
impl Text for Number {}
impl Text for Timestamp {}
impl Text for TimeOfDay {}
impl Text for Clock {}
impl Text for Date {}
impl Text for Distance {}
impl Text for Lasted {}

/// A duration in whole minutes with at most two units: `5m`, `2h 5m`, `3d 4h`.
pub fn duration(seconds: i64) -> impl Text {
    let (days, hours, minutes) = (seconds / 86_400, seconds / 3600 % 24, seconds / 60 % 60);
    text!(move
        @match (days, hours, minutes) {
            (0, 0, _) => { (minutes) "m" }
            (0, _, 0) => { (hours) "h" }
            (0, _, _) => { (hours) "h " (minutes) "m" }
            (_, 0, _) => { (days) "d" }
            _ => { (days) "d " (hours) "h" }
        }
    )
}

/// How long someone or something was there, such as `3m` or `within a minute`.
///
/// If the time isn't `known`, it was there for at least that long.
pub fn stay(seconds: i64, known: bool) -> impl Text {
    text!(move
        @match (seconds < 60, known) {
            (true, true) => "within a minute",
            (true, false) => "at least a moment",
            (false, true) => (duration(seconds)),
            (false, false) => { "at least " (duration(seconds)) }
        }
    )
}

/// A number with its noun, such as `1 jump` or `3 jumps`.
pub fn counted(number: impl Into<u64>, what: &str) -> impl Text + '_ {
    let number = number.into();
    text!(move (number) " " (what) @if number != 1 { "s" })
}
