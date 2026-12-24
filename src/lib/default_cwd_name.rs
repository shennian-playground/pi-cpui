//! Translated from pi-web lib/default-cwd-name.ts.
//!
//! The names of the folders Pi Web creates under the home folder, without Node
//! imports, so the page can show where each one goes.

pub const DEFAULT_CWD_PARENT: &str = "pi-cwd";
/// The no-project page's "Starter project", ~/pi-cwd/starter.
pub const STARTER_DIR: &str = "starter";

/// A calendar date. The source reads `Date`'s local getters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalDate {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

/// Local calendar date as `YYYYMMDD`, so the folder matches the user's "today".
pub fn local_date_stamp(date: LocalDate) -> String {
    format!("{:04}{:02}{:02}", date.year, date.month, date.day)
}

/// Days since 1970-01-01 to a proleptic Gregorian date (Howard Hinnant's
/// `civil_from_days`), used because the crate has no date dependency.
pub fn civil_date_from_days(days: i64) -> LocalDate {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = if month <= 2 { y + 1 } else { y } as i32;
    LocalDate { year, month, day }
}

/// `localDateStamp(new Date())` from a Unix time and the local UTC offset.
///
/// TODO(untranslated): reading the process's local UTC offset — Rust std has
/// no timezone database, so the caller supplies `utc_offset_seconds`.
pub fn local_date_stamp_from_unix_seconds(unix_seconds: i64, utc_offset_seconds: i64) -> String {
    let days = unix_seconds
        .saturating_add(utc_offset_seconds)
        .div_euclid(86_400);
    local_date_stamp(civil_date_from_days(days))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn date_stamp_pads_month_and_day() {
        assert_eq!(local_date_stamp(LocalDate { year: 2024, month: 1, day: 2 }), "20240102");
        assert_eq!(local_date_stamp(LocalDate { year: 999, month: 12, day: 31 }), "09991231");
    }

    #[test]
    fn civil_dates_match_known_days() {
        assert_eq!(civil_date_from_days(0), LocalDate { year: 1970, month: 1, day: 1 });
        assert_eq!(civil_date_from_days(19_723), LocalDate { year: 2024, month: 1, day: 1 });
        assert_eq!(civil_date_from_days(-1), LocalDate { year: 1969, month: 12, day: 31 });
    }

    #[test]
    fn unix_seconds_apply_the_offset_before_the_day_boundary() {
        // 2024-01-01T00:30Z with a +1h offset is still 2024-01-01.
        let stamp = local_date_stamp_from_unix_seconds(1_704_069_000, 3_600);
        assert_eq!(stamp, "20240101");
        // 2024-01-01T23:30Z with a +1h offset is 2024-01-02.
        let stamp = local_date_stamp_from_unix_seconds(1_704_151_800, 3_600);
        assert_eq!(stamp, "20240102");
        // Negative epochs stay before 1970.
        assert_eq!(local_date_stamp_from_unix_seconds(-1, 0), "19691231");
    }
}
