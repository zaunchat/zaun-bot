//! The only place `zbot` reads the time.

use std::time::{SystemTime, UNIX_EPOCH};

use zaun_registry::spec::Date;

use crate::output::Failure;

fn unix_ms() -> Result<u64, Failure> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| Failure::Usage(format!("the system clock is before 1970: {e}")))?;
    u64::try_from(now.as_millis()).map_err(|e| Failure::Usage(e.to_string()))
}

/// Now, in seconds since the epoch.
pub fn unix_secs() -> Result<u64, Failure> {
    Ok(unix_ms()? / 1000)
}

/// A package's `created_at`, ms since the epoch: `SOURCE_DATE_EPOCH` (seconds) when it is
/// set, for reproducible builds, else now.
pub fn created_at() -> Result<u64, Failure> {
    match std::env::var("SOURCE_DATE_EPOCH") {
        Ok(secs) if !secs.trim().is_empty() => secs
            .trim()
            .parse::<u64>()
            .ok()
            .and_then(|s| s.checked_mul(1000))
            .ok_or_else(|| Failure::Usage("SOURCE_DATE_EPOCH is not a Unix time".to_owned())),
        _ => unix_ms(),
    }
}

/// Today's date (UTC).
pub fn today() -> Result<Date, Failure> {
    date_of(unix_ms()? / 86_400_000)
}

/// The date `days` days after 1970-01-01 (Howard Hinnant's `civil_from_days`).
pub fn date_of(days: u64) -> Result<Date, Failure> {
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + u64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
        .parse()
        .map_err(Failure::Usage)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::date_of;

    #[test]
    fn civil_dates() {
        let d = |days| date_of(days).ok().unwrap().to_string();
        assert_eq!(d(0), "1970-01-01");
        assert_eq!(d(11_016), "2000-02-29");
        assert_eq!(d(20_791), "2026-12-04");
        assert_eq!(d(20_820), "2027-01-02");
    }
}
