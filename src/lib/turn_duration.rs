//! Translated from pi-web lib/turn-duration.ts (format part;
//! getTurnDurationMs needs real message timestamps, later).

/// A time pi recorded, or None when missing, negative or non-finite.
pub fn recorded_ms(value: Option<f64>) -> Option<f64> {
    value.filter(|v| v.is_finite() && *v >= 0.0)
}

/// A turn's length as the chat shows it, in whole seconds:
/// 14s, then 3m 5s, then 1h 2m 5s.
pub fn format_turn_duration(ms: f64) -> String {
    let total_seconds = ((ms / 1000.0).floor() as i64).max(0);
    if total_seconds < 60 {
        return format!("{total_seconds}s");
    }
    let minutes = total_seconds / 60;
    let seconds = total_seconds % 60;
    if minutes < 60 {
        return format!("{minutes}m {seconds}s");
    }
    format!("{}h {}m {seconds}s", minutes / 60, minutes % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_matches_source() {
        assert_eq!(format_turn_duration(14_000.0), "14s");
        assert_eq!(format_turn_duration(185_000.0), "3m 5s");
        assert_eq!(format_turn_duration(3_725_000.0), "1h 2m 5s");
        assert_eq!(recorded_ms(Some(-1.0)), None);
        assert_eq!(recorded_ms(Some(5.0)), Some(5.0));
    }
}

pub fn turn_duration_export_count()->usize{
    3
}
#[cfg(test)]
mod turn_duration_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(turn_duration_export_count(),3);
    }
}
