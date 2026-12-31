//! The arithmetic behind the numbers and times on the pages.
//!
//! How they get into a template is up to the library, so each has a `fmt`
//! module with types for them. The ones here are for text that's put
//! together with `format!`.

use std::fmt;

/// Splits an amount of ISK into a value and its unit, such as `2.3` and `b`.
pub fn isk(value: f64) -> (f64, &'static str) {
    for (size, unit) in [(1e12, "t"), (1e9, "b"), (1e6, "m"), (1e3, "k")] {
        if value >= size {
            return (value / size, unit);
        }
    }
    (value, "")
}

/// The characters of a number with thousands separators, such as `1,234,567`.
pub struct Grouped {
    out: [u8; 26],
    /// Where they start.
    at: usize,
}

impl Grouped {
    pub fn new(mut value: u64) -> Self {
        let mut out = [0; 26];
        let (mut at, mut written) = (out.len(), 0);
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
                return Grouped { out, at };
            }
        }
    }

    pub fn as_str(&self) -> &str {
        str::from_utf8(&self.out[self.at..]).unwrap()
    }
}

/// The year, month, day, hour, minute and second of a time in UTC.
pub fn civil(unix: i64) -> (i64, i64, i64, i64, i64, i64) {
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

/// A distance, which is shown in AU if it's a million km or more.
pub enum Far {
    Km(u64),
    Au(f64),
}

pub fn far(metres: f64) -> Far {
    if metres < 1e9 {
        Far::Km((metres / 1000.0).round() as u64)
    } else {
        Far::Au(metres / 149_597_870_700.0)
    }
}

pub fn number(value: u64) -> impl fmt::Display {
    fmt::from_fn(move |f| f.write_str(Grouped::new(value).as_str()))
}

pub fn distance(metres: f64) -> impl fmt::Display {
    fmt::from_fn(move |f| match far(metres) {
        Far::Km(km) => write!(f, "{} km", number(km)),
        Far::Au(au) => write!(f, "{au:.1} AU"),
    })
}

/// The date and time in UTC, down to the minute.
pub fn timestamp(unix: i64) -> String {
    let (year, month, day, hour, minute, _) = civil(unix);
    format!("{year}-{month:02}-{day:02} {hour:02}:{minute:02}")
}

/// The time of day in UTC, down to the second.
pub fn time_of_day(unix: i64) -> String {
    let (.., hour, minute, second) = civil(unix);
    format!("{hour:02}:{minute:02}:{second:02}")
}

/// The key of an entry, for use as `before` in the link to the next page.
pub fn cursor(at: i64, id: u64) -> String {
    let (year, month, day, ..) = civil(at);
    format!("{year}-{month:02}-{day:02}T{}+00:00~{id}", time_of_day(at))
}
