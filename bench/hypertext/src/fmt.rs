//! How numbers and times are written on the pages.

use crate::prelude::*;
use hypertext::Buffer;
use hypertext::context::Context;
use shared::fmt::{Far, Grouped, civil, far};
pub use shared::fmt::{local_input, security};
use std::fmt::Write;

/// A number with a fixed amount of digits after the point.
#[derive(Clone, Copy)]
pub struct Fixed(pub f64, pub usize);

/// An amount of ISK with a unit, such as `431.50k` or `2.30b`.
#[derive(Clone, Copy)]
pub struct Isk(f64);

pub fn isk(value: f64) -> Isk {
    Isk(value)
}

/// A number with thousands separators, such as `1,234,567`.
#[derive(Clone, Copy)]
pub struct Number(u64);

pub fn number(value: u64) -> Number {
    Number(value)
}

/// The date and time in UTC, down to the minute.
#[derive(Clone, Copy)]
pub struct Timestamp(i64);

pub fn timestamp(unix: i64) -> Timestamp {
    Timestamp(unix)
}

/// The time of day in UTC, down to the second.
#[derive(Clone, Copy)]
pub struct TimeOfDay(i64);

pub fn time_of_day(unix: i64) -> TimeOfDay {
    TimeOfDay(unix)
}

/// The time of day in UTC, down to the minute.
#[derive(Clone, Copy)]
pub struct Clock(i64);

pub fn clock(unix: i64) -> Clock {
    Clock(unix)
}

/// The date in UTC.
#[derive(Clone, Copy)]
pub struct Date(i64);

pub fn date(unix: i64) -> Date {
    Date(unix)
}

/// A distance in km, or in AU if it's a million km or more.
#[derive(Clone, Copy)]
pub struct Distance(f64);

pub fn distance(metres: f64) -> Distance {
    Distance(metres)
}

// XSS SAFETY: All of these write digits, letters and punctuation, and none of the characters
// that are escaped in an element or an attribute.

impl<C: Context> Renderable<C> for Fixed {
    fn render_to(&self, buffer: &mut Buffer<C>) {
        let Fixed(value, digits) = *self;
        _ = write!(buffer.dangerously_get_string(), "{value:.digits$}");
    }
}

impl<C: Context> Renderable<C> for Isk {
    fn render_to(&self, buffer: &mut Buffer<C>) {
        let (value, unit) = shared::fmt::isk(self.0);
        _ = write!(buffer.dangerously_get_string(), "{value:.2}{unit}");
    }
}

impl<C: Context> Renderable<C> for Number {
    fn render_to(&self, buffer: &mut Buffer<C>) {
        let digits = Grouped::new(self.0);
        buffer.dangerously_get_string().push_str(digits.as_str());
    }
}

impl<C: Context> Renderable<C> for Timestamp {
    fn render_to(&self, buffer: &mut Buffer<C>) {
        let (year, month, day, hour, minute, _) = civil(self.0);
        _ = write!(
            buffer.dangerously_get_string(),
            "{year}-{month:02}-{day:02} {hour:02}:{minute:02}"
        );
    }
}

impl<C: Context> Renderable<C> for TimeOfDay {
    fn render_to(&self, buffer: &mut Buffer<C>) {
        let (.., hour, minute, second) = civil(self.0);
        _ = write!(
            buffer.dangerously_get_string(),
            "{hour:02}:{minute:02}:{second:02}"
        );
    }
}

impl<C: Context> Renderable<C> for Clock {
    fn render_to(&self, buffer: &mut Buffer<C>) {
        let (.., hour, minute, _) = civil(self.0);
        _ = write!(buffer.dangerously_get_string(), "{hour:02}:{minute:02}");
    }
}

impl<C: Context> Renderable<C> for Date {
    fn render_to(&self, buffer: &mut Buffer<C>) {
        let (year, month, day, ..) = civil(self.0);
        _ = write!(
            buffer.dangerously_get_string(),
            "{year}-{month:02}-{day:02}"
        );
    }
}

impl<C: Context> Renderable<C> for Distance {
    fn render_to(&self, buffer: &mut Buffer<C>) {
        match far(self.0) {
            Far::Km(km) => {
                number(km).render_to(buffer);
                buffer.dangerously_get_string().push_str(" km");
            }
            Far::Au(au) => _ = write!(buffer.dangerously_get_string(), "{au:.1} AU"),
        }
    }
}

/// A duration the way the wabbit pages write it, such as `3m 20s` or `2h 5m`.
pub fn lasted(seconds: i64) -> impl Renderable {
    maud! {
        @match seconds {
            ..60 => { (seconds) "s" }
            60..3600 => { (seconds / 60) "m " (seconds % 60) "s" }
            3600..86_400 => { (seconds / 3600) "h " (seconds / 60 % 60) "m" }
            _ => { (seconds / 86_400) "d " (seconds / 3600 % 24) "h" }
        }
    }
}

/// A duration in whole minutes with at most two units: `5m`, `2h 5m`, `3d 4h`.
pub fn duration(seconds: i64) -> impl Renderable {
    let (days, hours, minutes) = (seconds / 86_400, seconds / 3600 % 24, seconds / 60 % 60);
    maud! {
        @match (days, hours, minutes) {
            (0, 0, _) => { (minutes) "m" }
            (0, _, 0) => { (hours) "h" }
            (0, _, _) => { (hours) "h " (minutes) "m" }
            (_, 0, _) => { (days) "d" }
            _ => { (days) "d " (hours) "h" }
        }
    }
}

/// How long someone or something was there, such as `3m` or `within a minute`.
///
/// If the time isn't `known`, it was there for at least that long.
pub fn stay(seconds: i64, known: bool) -> impl Renderable {
    maud! {
        @match (seconds < 60, known) {
            (true, true) => "within a minute",
            (true, false) => "at least a moment",
            (false, true) => (duration(seconds)),
            (false, false) => { "at least " (duration(seconds)) }
        }
    }
}

/// A number with its noun, such as `1 jump` or `3 jumps`.
pub fn counted(number: impl Into<u64>, what: &str) -> impl Renderable {
    let number = number.into();
    maud! { (number) " " (what) @if number != 1 { "s" } }
}
