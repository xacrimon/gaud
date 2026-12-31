//! How numbers and times are written on the pages.

/// Formats an amount of ISK with a unit, such as `431.50k` or `2.30b`.
pub fn isk(value: f64) -> String {
    for (size, unit) in [(1e12, "t"), (1e9, "b"), (1e6, "m"), (1e3, "k")] {
        if value >= size {
            return format!("{:.2}{unit}", value / size);
        }
    }
    format!("{value:.2}")
}

/// Formats a number with thousands separators, such as `1,234,567`.
pub fn number(value: u64) -> String {
    let digits = value.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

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

/// Formats the date and time in UTC, down to the minute.
pub fn timestamp(unix: i64) -> String {
    let (year, month, day, hour, minute, _) = civil(unix);
    format!("{year}-{month:02}-{day:02} {hour:02}:{minute:02}")
}

/// Formats the time of day in UTC, down to the second.
pub fn time_of_day(unix: i64) -> String {
    let (_, _, _, hour, minute, second) = civil(unix);
    format!("{hour:02}:{minute:02}:{second:02}")
}

/// Formats the time of day in UTC, down to the minute.
pub fn clock(unix: i64) -> String {
    let (_, _, _, hour, minute, _) = civil(unix);
    format!("{hour:02}:{minute:02}")
}

pub fn date(unix: i64) -> String {
    let (year, month, day, ..) = civil(unix);
    format!("{year}-{month:02}-{day:02}")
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

/// Formats a distance in km, or in AU if it's a million km or more.
pub fn distance(metres: f64) -> String {
    if metres < 1e9 {
        return format!("{} km", number((metres / 1000.0).round() as u64));
    }
    format!("{:.1} AU", metres / 149_597_870_700.0)
}

/// Formats a duration the way the wabbit pages do, such as `3m 20s` or `2h 5m`.
pub fn lasted(seconds: i64) -> String {
    match seconds {
        ..60 => format!("{seconds}s"),
        60..3600 => format!("{}m {}s", seconds / 60, seconds % 60),
        3600..86_400 => format!("{}h {}m", seconds / 3600, seconds / 60 % 60),
        _ => format!("{}d {}h", seconds / 86_400, seconds / 3600 % 24),
    }
}
