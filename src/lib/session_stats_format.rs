//! Translated from pi-web lib/session-stats-format.ts, function by function.
//!
//! Client-safe display of session usage: the toolbar's stats button and popover,
//! and the agent switcher's per-agent rows.
//!
//! `Translate` is the source's `Translate` type (lib/i18n/types.ts) with the
//! `session.usageSummary*` keys it passes variables to; the host supplies the
//! catalogue.

/// `Translate`: `t(key, vars?)`.
pub trait Translate {
    fn translate(&self, key: &str, vars: &[(&str, String)]) -> String;
}

/// `session.noUsage`.
pub const NO_USAGE_KEY: &str = "session.noUsage";

/// `session.usageSummary`.
pub const USAGE_SUMMARY_KEY: &str = "session.usageSummary";

/// `session.usageSummaryOne`.
pub const USAGE_SUMMARY_ONE_KEY: &str = "session.usageSummaryOne";

/// `formatCompactCount()`: 950 · 18k · 1.2M.
pub fn format_compact_count(value: f64) -> String {
    // 999_500 rounds to 1000k, which reads as 1.0M.
    if value >= 999_500.0 {
        return format!("{}M", to_fixed(value / 1_000_000.0, 1));
    }
    if value >= 1000.0 {
        return format!("{}k", to_fixed(value / 1000.0, 0));
    }
    format_js_number(value)
}

/// `Number.prototype.toFixed(digits)`: fixed notation, the value rounded to
/// `digits` decimals.
// TODO(untranslated): toFixed — ECMAScript's `toFixed` rounds exact ties away
// from zero; Rust's `{:.N}` formatting rounds ties to even, which differs only at
// a binary-exact `.x5` tie.
pub fn to_fixed(value: f64, digits: usize) -> String {
    if !value.is_finite() {
        return if value.is_nan() {
            "NaN".to_string()
        } else if value > 0.0 {
            "Infinity".to_string()
        } else {
            "-Infinity".to_string()
        };
    }
    format!("{:.*}", digits, value)
}

/// `String(value)`: a number's JavaScript text — integers without a fraction.
pub fn format_js_number(value: f64) -> String {
    if !value.is_finite() {
        return if value.is_nan() {
            "NaN".to_string()
        } else if value > 0.0 {
            "Infinity".to_string()
        } else {
            "-Infinity".to_string()
        };
    }
    if value.fract() == 0.0 && value.abs() < 1e21 {
        return format!("{}", value as i64);
    }
    format!("{}", value)
}

/// `formatCostShort()`: $0.12 · <$0.01 · `None` when nothing was billed.
pub fn format_cost_short(cost: f64) -> Option<String> {
    // `!(cost > 0)` also catches NaN.
    if !(cost > 0.0) {
        return None;
    }
    if cost >= 0.01 {
        Some(format!("${}", to_fixed(cost, 2)))
    } else {
        Some("<$0.01".to_string())
    }
}

/// The usage the summary line reads (`{ totalMessages, tokens: { total }, cost }`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SessionUsageStats {
    pub total_messages: u64,
    pub tokens_total: f64,
    pub cost: f64,
}

/// `formatSessionSummary()`: "4 messages · 18k tokens · $0.12", the one line
/// `/session` answers with in a tab, which has no popover.
pub fn format_session_summary(stats: Option<&SessionUsageStats>, t: &dyn Translate) -> String {
    let Some(stats) = stats else {
        return t.translate(NO_USAGE_KEY, &[]);
    };
    let cost = format_cost_short(stats.cost);
    let summary = t.translate(
        if stats.total_messages == 1 {
            USAGE_SUMMARY_ONE_KEY
        } else {
            USAGE_SUMMARY_KEY
        },
        &[
            ("messages", stats.total_messages.to_string()),
            ("tokens", format_compact_count(stats.tokens_total)),
        ],
    );
    let mut parts = vec![summary];
    if let Some(cost) = cost {
        parts.push(cost);
    }
    parts.join(" · ")
}

/// `formatActiveDuration()`: 0s · 42s · 3m 5s · 1h 20m.
pub fn format_active_duration(ms: f64) -> String {
    if !(ms > 0.0) {
        return "0s".to_string();
    }
    let total_sec = (ms / 1000.0).floor();
    let hours = (total_sec / 3600.0).floor();
    let minutes = ((total_sec % 3600.0) / 60.0).floor();
    let seconds = total_sec % 60.0;
    if hours > 0.0 {
        return format!("{}h {}m", hours as i64, minutes as i64);
    }
    if minutes > 0.0 {
        return format!("{}m {}s", minutes as i64, seconds as i64);
    }
    format!("{}s", seconds as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Catalogue;

    impl Translate for Catalogue {
        fn translate(&self, key: &str, vars: &[(&str, String)]) -> String {
            let messages = vars
                .iter()
                .find(|(name, _)| *name == "messages")
                .map(|(_, value)| value.clone())
                .unwrap_or_default();
            let tokens = vars
                .iter()
                .find(|(name, _)| *name == "tokens")
                .map(|(_, value)| value.clone())
                .unwrap_or_default();
            match key {
                NO_USAGE_KEY => "no usage yet".to_string(),
                USAGE_SUMMARY_ONE_KEY => format!("{} message · {} tokens", messages, tokens),
                USAGE_SUMMARY_KEY => format!("{} messages · {} tokens", messages, tokens),
                other => panic!("unexpected key {}", other),
            }
        }
    }

    #[test]
    fn compact_counts_switch_at_the_documented_thresholds() {
        assert_eq!(format_compact_count(950.0), "950");
        assert_eq!(format_compact_count(0.0), "0");
        assert_eq!(format_compact_count(999.0), "999");
        assert_eq!(format_compact_count(1000.0), "1k");
        assert_eq!(format_compact_count(18_400.0), "18k");
        assert_eq!(format_compact_count(999_499.0), "999k");
        assert_eq!(format_compact_count(999_500.0), "1.0M");
        assert_eq!(format_compact_count(1_200_000.0), "1.2M");
    }

    #[test]
    fn cost_short_names_the_cent_floor() {
        assert_eq!(format_cost_short(0.0), None);
        assert_eq!(format_cost_short(-1.0), None);
        assert_eq!(format_cost_short(f64::NAN), None);
        assert_eq!(format_cost_short(0.12).as_deref(), Some("$0.12"));
        assert_eq!(format_cost_short(0.01).as_deref(), Some("$0.01"));
        assert_eq!(format_cost_short(0.009).as_deref(), Some("<$0.01"));
        assert_eq!(format_cost_short(1.5).as_deref(), Some("$1.50"));
    }

    #[test]
    fn the_summary_line_is_messages_tokens_and_cost() {
        let stats = SessionUsageStats {
            total_messages: 4,
            tokens_total: 18_400.0,
            cost: 0.12,
        };
        assert_eq!(
            format_session_summary(Some(&stats), &Catalogue),
            "4 messages · 18k tokens · $0.12"
        );
        let one = SessionUsageStats {
            total_messages: 1,
            tokens_total: 950.0,
            cost: 0.0,
        };
        assert_eq!(
            format_session_summary(Some(&one), &Catalogue),
            "1 message · 950 tokens"
        );
        assert_eq!(format_session_summary(None, &Catalogue), "no usage yet");
    }

    #[test]
    fn active_durations_read_in_hours_minutes_seconds() {
        assert_eq!(format_active_duration(0.0), "0s");
        assert_eq!(format_active_duration(-5.0), "0s");
        assert_eq!(format_active_duration(999.0), "0s");
        assert_eq!(format_active_duration(1000.0), "1s");
        assert_eq!(format_active_duration(42_000.0), "42s");
        assert_eq!(format_active_duration(185_000.0), "3m 5s");
        assert_eq!(format_active_duration(4_800_000.0), "1h 20m");
    }

    #[test]
    fn numbers_read_like_javascript() {
        assert_eq!(format_js_number(950.0), "950");
        assert_eq!(format_js_number(1.5), "1.5");
        assert_eq!(to_fixed(1.234, 1), "1.2");
        assert_eq!(to_fixed(1.5, 0), "2");
        assert_eq!(to_fixed(0.005, 2), "0.01");
    }
}
