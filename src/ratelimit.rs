//! Parsing crates.io's rate-limit response into a wait duration.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Parses the retry instant out of a crates.io 429 message:
///
/// `... Please try again after Mon, 14 Dec 2026 18:39:35 GMT`.
///
/// `now` is the current unix time in seconds (injectable for tests).
/// Returns `None` when the message carries no parseable instant, and
/// `Some(ZERO)` when the instant is already in the past.
#[must_use]
pub fn retry_after(message: &str, now_unix: u64) -> Option<Duration> {
    let after = message.split("try again after").nth(1)?;
    let stamp = after.trim().trim_end_matches('.').trim();
    let reset = parse_http_date(stamp)?;
    Some(Duration::from_secs(reset.saturating_sub(now_unix)))
}

/// `Mon, 14 Dec 2026 18:39:35 GMT` (the IMF-fixdate format crates.io uses).
fn parse_http_date(text: &str) -> Option<u64> {
    // Drop the weekday prefix.
    let rest = text.split_once(',').map_or(text, |(_, r)| r).trim();
    let mut parts = rest.split_whitespace();
    let day: i64 = parts.next()?.parse().ok()?;
    let month = match parts.next()? {
        "Jan" => 1,
        "Feb" => 2,
        "Mar" => 3,
        "Apr" => 4,
        "May" => 5,
        "Jun" => 6,
        "Jul" => 7,
        "Aug" => 8,
        "Sep" => 9,
        "Oct" => 10,
        "Nov" => 11,
        "Dec" => 12,
        _ => return None,
    };
    let year: i64 = parts.next()?.parse().ok()?;
    let time = parts.next()?;
    let mut hms = time.split(':');
    let hour: i64 = hms.next()?.parse().ok()?;
    let min: i64 = hms.next()?.parse().ok()?;
    let sec: i64 = hms.next()?.parse().ok()?;

    // Days since the unix epoch (Howard Hinnant's civil-days algorithm).
    let (y, m) = if month <= 2 {
        (year - 1, month + 9)
    } else {
        (year, month - 3)
    };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * m + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let secs = days * 86_400 + hour * 3_600 + min * 60 + sec;
    u64::try_from(secs).ok()
}

/// Current unix time in seconds (clock may be unavailable on wasm; callers
/// on such targets pass their own `now`).
#[must_use]
pub fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}
