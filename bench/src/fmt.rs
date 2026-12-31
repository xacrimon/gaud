//! How numbers and times are written on the pages.

use gaud::{Buffer, Render, Text};
use std::fmt::{self, Display, Formatter};

/// An amount of ISK with a unit, such as `431.50k` or `2.30b`.
pub struct Isk(f64);

pub fn isk(value: f64) -> Isk {
    Isk(value)
}

impl Display for Isk {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let value = self.0;
        for (size, unit) in [(1e12, "t"), (1e9, "b"), (1e6, "m"), (1e3, "k")] {
            if value >= size {
                return write!(f, "{:.2}{unit}", value / size);
            }
        }
        write!(f, "{value:.2}")
    }
}

impl Render for Isk {
    fn render_to(&self, buf: &mut Buffer) {
        // The rest only writes what's positive and finite.
        if self.0.is_sign_negative() || !self.0.is_finite() {
            return buf.push_display(self);
        }
        let (mut value, mut unit) = (self.0, "");
        for (size, name) in [(1e12, "t"), (1e9, "b"), (1e6, "m"), (1e3, "k")] {
            if value >= size {
                (value, unit) = (value / size, name);
                break;
            }
        }
        let hundredths = (value * 100.0).round() as u64;
        (hundredths / 100).render_to(buf);
        let mut decimals = *b".00";
        two_digits(&mut decimals[1..], hundredths % 100);
        buf.push_unescaped(str::from_utf8(&decimals).unwrap());
        buf.push_unescaped(unit);
    }
}

impl Text for Isk {}

fn two_digits(out: &mut [u8], value: u64) {
    out[0] = b'0' + (value / 10) as u8;
    out[1] = b'0' + (value % 10) as u8;
}

/// A number with thousands separators, such as `1,234,567`.
pub struct Number(u64);

pub fn number(value: u64) -> Number {
    Number(value)
}

impl Number {
    /// Writes the digits and separators to the end of `out` and returns
    /// where they start.
    fn digits(&self, out: &mut [u8; 26]) -> usize {
        let (mut value, mut at, mut written) = (self.0, out.len(), 0);
        loop {
            if written > 0 && written % 3 == 0 {
                at -= 1;
                out[at] = b',';
            }
            at -= 1;
            out[at] = b'0' + (value % 10) as u8;
            written += 1;
            value /= 10;
            if value == 0 {
                return at;
            }
        }
    }
}

impl Display for Number {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let mut out = [0; 26];
        let at = self.digits(&mut out);
        f.write_str(str::from_utf8(&out[at..]).unwrap())
    }
}

impl Render for Number {
    fn render_to(&self, buf: &mut Buffer) {
        let mut out = [0; 26];
        let at = self.digits(&mut out);
        buf.push_unescaped(str::from_utf8(&out[at..]).unwrap());
    }
}

impl Text for Number {}

/// The year, month, day, hour, minute and second of a time in UTC.
fn civil(unix: i64) -> (i64, i64, i64, i64, i64, i64) {
    let days = unix.div_euclid(86_400);
    let second = unix.rem_euclid(86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    (
        year,
        month,
        day,
        second / 3600,
        second / 60 % 60,
        second % 60,
    )
}

/// The date and time in UTC, down to the minute.
pub struct Timestamp(i64);

pub fn timestamp(unix: i64) -> Timestamp {
    Timestamp(unix)
}

impl Display for Timestamp {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let (year, month, day, hour, minute, _) = civil(self.0);
        write!(f, "{year}-{month:02}-{day:02} {hour:02}:{minute:02}")
    }
}

impl Render for Timestamp {
    fn render_to(&self, buf: &mut Buffer) {
        let (year, month, day, hour, minute, _) = civil(self.0);
        if !(0..10_000).contains(&year) {
            return buf.push_display(self);
        }
        let mut out = *b"0000-00-00 00:00";
        two_digits(&mut out[0..], year as u64 / 100);
        two_digits(&mut out[2..], year as u64 % 100);
        two_digits(&mut out[5..], month as u64);
        two_digits(&mut out[8..], day as u64);
        two_digits(&mut out[11..], hour as u64);
        two_digits(&mut out[14..], minute as u64);
        buf.push_unescaped(str::from_utf8(&out).unwrap());
    }
}

impl Text for Timestamp {}

/// The time of day in UTC, down to the second.
pub struct TimeOfDay(i64);

pub fn time_of_day(unix: i64) -> TimeOfDay {
    TimeOfDay(unix)
}

impl Display for TimeOfDay {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let (_, _, _, hour, minute, second) = civil(self.0);
        write!(f, "{hour:02}:{minute:02}:{second:02}")
    }
}

/// The time of day in UTC, down to the minute.
pub struct Clock(i64);

pub fn clock(unix: i64) -> Clock {
    Clock(unix)
}

impl Display for Clock {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let (_, _, _, hour, minute, _) = civil(self.0);
        write!(f, "{hour:02}:{minute:02}")
    }
}

/// The date in UTC.
pub struct Date(i64);

pub fn date(unix: i64) -> Date {
    Date(unix)
}

impl Display for Date {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let (year, month, day, ..) = civil(self.0);
        write!(f, "{year}-{month:02}-{day:02}")
    }
}

/// Formats a time as the value of a `datetime-local` input.
pub fn local_input(unix: i64) -> String {
    let (year, month, day, hour, minute, _) = civil(unix);
    format!("{year}-{month:02}-{day:02}T{hour:02}:{minute:02}")
}

/// Rounds a security status to one decimal like the game does, where a
/// positive status is never rounded down to 0.0.
pub fn security(status: f64) -> f64 {
    if status > 0.0 && status < 0.05 {
        return 0.1;
    }
    (status * 10.0 + 0.5).floor() / 10.0
}

/// A distance in km, or in AU if it's a million km or more.
pub struct Distance(f64);

pub fn distance(metres: f64) -> Distance {
    Distance(metres)
}

impl Display for Distance {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let metres = self.0;
        if metres < 1e9 {
            return write!(f, "{} km", number((metres / 1000.0).round() as u64));
        }
        write!(f, "{:.1} AU", metres / 149_597_870_700.0)
    }
}

/// A duration the way the wabbit pages write it, such as `3m 20s` or `2h 5m`.
pub struct Lasted(i64);

pub fn lasted(seconds: i64) -> Lasted {
    Lasted(seconds)
}

impl Display for Lasted {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let seconds = self.0;
        match seconds {
            ..60 => write!(f, "{seconds}s"),
            60..3600 => write!(f, "{}m {}s", seconds / 60, seconds % 60),
            3600..86_400 => write!(f, "{}h {}m", seconds / 3600, seconds / 60 % 60),
            _ => write!(f, "{}d {}h", seconds / 86_400, seconds / 3600 % 24),
        }
    }
}
