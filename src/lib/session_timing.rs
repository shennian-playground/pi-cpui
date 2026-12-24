//! Translated from pi-web lib/session-timing.ts, function by function.
//!
//! Estimate active wall-clock time from the append-only session log.
//!
//! Raw entries preserve compacted history and every executed branch exactly once.
//! Gaps ending at user messages are treated as human idle. User-initiated bash
//! entries are also boundaries because the log records only their finish time, so
//! counting the incoming gap could include arbitrary human idle.

/// `interface TimingEntry`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TimingEntry {
    pub entry_type: String,
    pub id: Option<String>,
    pub timestamp: String,
    pub role: Option<String>,
}

/// `isTimingEntry()`: the entry types that carry a model turn's time.
pub fn is_timing_entry(entry_type: &str) -> bool {
    matches!(
        entry_type,
        "message" | "compaction" | "branch_summary" | "custom_message"
    )
}

/// `Date.parse()` for the ISO-8601 timestamps session files carry:
/// `YYYY-MM-DDTHH:MM:SS[.fff][Z|±HH:MM]` and `YYYY-MM-DD`. `None` where
/// `Date.parse()` answers `NaN`.
// TODO(untranslated): Date.parse — the browser/Node parser also accepts other
// formats; session files only ever hold `toISOString()` values, which this reads.
pub fn parse_timestamp(value: &str) -> Option<f64> {
    let value = value.trim();
    let (date, time) = match value.find(|ch: char| ch == 'T' || ch == ' ') {
        Some(index) => (&value[..index], Some(&value[index + 1..])),
        None => (value, None),
    };
    let mut date_parts = date.split('-');
    let year: i64 = date_parts.next()?.parse().ok()?;
    let month: i64 = date_parts.next()?.parse().ok()?;
    let day: i64 = date_parts.next()?.parse().ok()?;
    if date_parts.next().is_some() || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }

    let (hour, minute, second, millis, offset_minutes) = match time {
        None => (0i64, 0i64, 0i64, 0f64, 0i64),
        Some(time) => {
            let (clock, zone) = split_zone(time)?;
            let mut clock_parts = clock.split(':');
            let hour: i64 = clock_parts.next()?.parse().ok()?;
            let minute: i64 = clock_parts.next()?.parse().ok()?;
            let seconds_text = clock_parts.next()?;
            if clock_parts.next().is_some() {
                return None;
            }
            let (second_text, fraction_text) = match seconds_text.split_once('.') {
                Some((seconds, fraction)) => (seconds, fraction),
                None => (seconds_text, ""),
            };
            let second: i64 = second_text.parse().ok()?;
            let millis = if fraction_text.is_empty() {
                0.0
            } else {
                let digits: String = fraction_text.chars().take(3).collect();
                let padded = format!("{:0<3}", digits);
                padded.parse::<f64>().ok()?
            };
            if !(0..=23).contains(&hour) || !(0..=59).contains(&minute) || !(0..=60).contains(&second) {
                return None;
            }
            (hour, minute, second, millis, zone)
        }
    };

    let days = days_from_civil(year, month, day);
    let ms = days as f64 * 86_400_000.0
        + (hour * 3_600_000 + minute * 60_000 + second * 1000) as f64
        + millis
        - (offset_minutes as f64) * 60_000.0;
    Some(ms)
}

/// The clock and the zone offset in minutes: `Z` is 0, `+HH:MM` east of UTC is
/// positive.
fn split_zone(time: &str) -> Option<(&str, i64)> {
    if let Some(clock) = time.strip_suffix('Z').or_else(|| time.strip_suffix('z')) {
        return Some((clock, 0));
    }
    let (clock, sign, offset) = if let Some(index) = time.rfind('+') {
        (&time[..index], 1i64, &time[index + 1..])
    } else if let Some(index) = time.rfind('-') {
        (&time[..index], -1i64, &time[index + 1..])
    } else {
        return Some((time, 0));
    };
    let (hours, minutes) = offset.split_once(':')?;
    let hours: i64 = hours.parse().ok()?;
    let minutes: i64 = minutes.parse().ok()?;
    Some((clock, sign * (hours * 60 + minutes)))
}

/// Days since 1970-01-01 for a proleptic Gregorian date (Howard Hinnant's
/// `days_from_civil`).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let year_of_era = year - era * 400;
    let month_index = (month + 9) % 12;
    let day_of_year = (153 * month_index + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// `computeSessionTotalActiveMs()`.
pub fn compute_session_total_active_ms(entries: &[TimingEntry]) -> f64 {
    let mut total_active_ms = 0.0;
    let mut previous_timestamp: Option<f64> = None;

    for entry in entries {
        if !is_timing_entry(&entry.entry_type) {
            continue;
        }
        let Some(timestamp) = parse_timestamp(&entry.timestamp) else {
            continue;
        };
        let role = if entry.entry_type == "message" {
            entry.role.as_deref()
        } else {
            None
        };
        if role == Some("user") || role == Some("bashExecution") {
            previous_timestamp = Some(timestamp);
            continue;
        }
        if let Some(previous) = previous_timestamp {
            if timestamp > previous {
                total_active_ms += timestamp - previous;
            }
        }
        previous_timestamp = Some(timestamp);
    }

    total_active_ms
}

/// The per-manager cache `activeMsBySession` (a `WeakMap`) holds: the state that
/// identifies the entries it was computed from.
#[derive(Clone, Debug, PartialEq)]
pub struct LiveSessionActiveMsCache {
    pub entry_count: usize,
    pub last_entry_id: Option<String>,
    pub total_active_ms: f64,
}

/// `computeLiveSessionTotalActiveMs()`: the value, reused until the session gains
/// an entry.
///
/// The status reads that carry the value to the Session Info panel poll every
/// 600 ms while a prompt settles and every 15 s while a run is active, so walking
/// and parsing the whole entry list on each of them would block the server's event
/// loop on a long transcript (#1334). Entries are only appended and a rewritten
/// file keeps the session's manager, so the count and the last id identify a
/// state; a rewrite that shortens the list recomputes on the next read.
pub fn compute_live_session_total_active_ms(
    entries: &[TimingEntry],
    cache: &mut Option<LiveSessionActiveMsCache>,
) -> f64 {
    let last_entry_id = entries.last().and_then(|entry| entry.id.clone());
    if let Some(cached) = cache {
        if cached.entry_count == entries.len() && cached.last_entry_id == last_entry_id {
            return cached.total_active_ms;
        }
    }
    let total_active_ms = compute_session_total_active_ms(entries);
    *cache = Some(LiveSessionActiveMsCache {
        entry_count: entries.len(),
        last_entry_id,
        total_active_ms,
    });
    total_active_ms
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(entry_type: &str, role: Option<&str>, timestamp: &str) -> TimingEntry {
        TimingEntry {
            entry_type: entry_type.into(),
            id: None,
            timestamp: timestamp.into(),
            role: role.map(str::to_string),
        }
    }

    #[test]
    fn iso_timestamps_parse_like_date_parse() {
        assert_eq!(parse_timestamp("1970-01-01T00:00:00.000Z"), Some(0.0));
        assert_eq!(parse_timestamp("2024-01-02T03:04:05.006Z"), Some(1_704_164_645_006.0));
        assert_eq!(parse_timestamp("2024-01-02T03:04:05Z"), Some(1_704_164_645_000.0));
        assert_eq!(
            parse_timestamp("2024-01-02T04:04:05.000+01:00"),
            Some(1_704_164_645_000.0)
        );
        assert_eq!(parse_timestamp("2024-01-02T02:04:05.000-01:00"), Some(1_704_164_645_000.0));
        assert_eq!(parse_timestamp("1970-01-01"), Some(0.0));
        assert_eq!(parse_timestamp("not a date"), None);
    }

    #[test]
    fn a_gap_ending_at_a_user_message_is_idle_time() {
        let entries = vec![
            entry("message", Some("user"), "2024-01-02T03:04:05.000Z"),
            entry("message", Some("assistant"), "2024-01-02T03:04:15.000Z"),
            // The 10 minutes before the next question are the person's.
            entry("message", Some("user"), "2024-01-02T03:14:15.000Z"),
            entry("message", Some("assistant"), "2024-01-02T03:14:20.000Z"),
        ];
        assert_eq!(compute_session_total_active_ms(&entries), 15_000.0);
    }

    #[test]
    fn a_bash_execution_is_a_boundary_too() {
        let entries = vec![
            entry("message", Some("assistant"), "2024-01-02T03:04:05.000Z"),
            entry("message", Some("bashExecution"), "2024-01-02T03:09:05.000Z"),
            entry("message", Some("assistant"), "2024-01-02T03:09:10.000Z"),
        ];
        assert_eq!(compute_session_total_active_ms(&entries), 5_000.0);
    }

    #[test]
    fn other_entry_types_and_bad_timestamps_are_skipped() {
        let entries = vec![
            entry("message", Some("assistant"), "2024-01-02T03:04:05.000Z"),
            entry("session", None, "2024-01-02T03:04:06.000Z"),
            entry("message", Some("assistant"), "not a date"),
            entry("compaction", None, "2024-01-02T03:04:09.000Z"),
            entry("branch_summary", None, "2024-01-02T03:04:10.000Z"),
            entry("custom_message", None, "2024-01-02T03:04:11.000Z"),
        ];
        assert_eq!(compute_session_total_active_ms(&entries), 6_000.0);
        assert!(is_timing_entry("message"));
        assert!(is_timing_entry("compaction"));
        assert!(is_timing_entry("branch_summary"));
        assert!(is_timing_entry("custom_message"));
        assert!(!is_timing_entry("session"));
        assert!(!is_timing_entry("custom"));
    }

    #[test]
    fn a_timestamp_that_does_not_advance_adds_nothing() {
        let entries = vec![
            entry("message", Some("assistant"), "2024-01-02T03:04:05.000Z"),
            entry("message", Some("assistant"), "2024-01-02T03:04:05.000Z"),
            entry("message", Some("assistant"), "2024-01-02T03:04:04.000Z"),
        ];
        assert_eq!(compute_session_total_active_ms(&entries), 0.0);
    }

    #[test]
    fn the_live_value_is_reused_until_an_entry_is_added() {
        let mut entries = vec![
            entry("message", Some("user"), "2024-01-02T03:04:05.000Z"),
            entry("message", Some("assistant"), "2024-01-02T03:04:10.000Z"),
        ];
        let mut cache = None;
        assert_eq!(compute_live_session_total_active_ms(&entries, &mut cache), 5_000.0);
        assert_eq!(cache.as_ref().unwrap().entry_count, 2);

        // The same entries answer from the cache.
        cache.as_mut().unwrap().total_active_ms = 1.0;
        assert_eq!(compute_live_session_total_active_ms(&entries, &mut cache), 1.0);

        // A new entry recomputes.
        entries.push(entry("message", Some("assistant"), "2024-01-02T03:04:20.000Z"));
        assert_eq!(compute_live_session_total_active_ms(&entries, &mut cache), 15_000.0);
        assert_eq!(cache.as_ref().unwrap().entry_count, 3);
    }
}
