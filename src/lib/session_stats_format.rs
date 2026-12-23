//! Translated from pi-web lib/session-stats-format.ts.

/// 950 · 18k · 1.2M
pub fn format_compact_count(value: f64) -> String {
    // 999_500 rounds to 1000k, which reads as 1.0M.
    if value >= 999_500.0 {
        return format!("{:.1}M", value / 1_000_000.0);
    }
    if value >= 1000.0 {
        return format!("{:.0}k", value / 1000.0);
    }
    format!("{}", value as i64)
}

/// $0.12 · <$0.01 · None when nothing was billed.
pub fn format_cost_short(cost: f64) -> Option<String> {
    if !(cost > 0.0) {
        return None;
    }
    Some(if cost >= 0.01 {
        format!("${cost:.2}")
    } else {
        "<$0.01".to_string()
    })
}

/// 0s · 42s · 3m 5s · 1h 20m
pub fn format_active_duration(ms: f64) -> String {
    if ms <= 0.0 {
        return "0s".to_string();
    }
    let total_sec = (ms / 1000.0).floor() as i64;
    let h = total_sec / 3600;
    let m = (total_sec % 3600) / 60;
    let s = total_sec % 60;
    if h > 0 {
        format!("{h}h {m}m")
    } else if m > 0 {
        format!("{m}m {s}s")
    } else {
        format!("{s}s")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_match_source() {
        assert_eq!(format_compact_count(950.0), "950");
        assert_eq!(format_compact_count(18_000.0), "18k");
        assert_eq!(format_compact_count(999_500.0), "1.0M");
        assert_eq!(format_cost_short(0.0), None);
        assert_eq!(format_cost_short(0.001).as_deref(), Some("<$0.01"));
        assert_eq!(format_cost_short(0.123).as_deref(), Some("$0.12"));
        assert_eq!(format_active_duration(0.0), "0s");
        assert_eq!(format_active_duration(185_000.0), "3m 5s");
        assert_eq!(format_active_duration(4_800_000.0), "1h 20m");
    }
}
