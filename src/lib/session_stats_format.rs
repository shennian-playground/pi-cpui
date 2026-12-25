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
/// `digits` decimals. ECMAScript takes the magnitude, picks the integer `n`
/// closest to `x * 10^digits` and, on an exact tie, the larger one — round-half-
/// away-from-zero over the exact binary value, not Rust's ties-to-even.
/// `{:.N}` prints the exact decimal expansion of a finite `f64` (the smallest
/// subnormal needs 324 places), so the digit after the cut is the real
/// tie-breaker.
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
    // `toFixed` returns `String(x)` once the magnitude reaches 1e21.
    if value.abs() >= 1e21 {
        return format_js_number(value);
    }
    // `toFixed` throws a RangeError for more than 100 digits; the callers only
    // ask for 0, 1 or 2, and clamping keeps this total.
    let digits = digits.min(100);
    let negative = value < 0.0;
    let exact = format!("{:.*}", digits + 331, value.abs());
    let (integer, fraction) = exact.split_once('.').unwrap_or((exact.as_str(), ""));
    let mut integer_out: Vec<u8> = integer.bytes().collect();
    let mut fraction_out: Vec<u8> = fraction.bytes().take(digits).collect();
    while fraction_out.len() < digits {
        fraction_out.push(b'0');
    }
    let round_up = fraction.as_bytes().get(digits).is_some_and(|digit| *digit >= b'5');
    if round_up {
        let mut index = integer_out.len() + fraction_out.len();
        let mut carry = true;
        while carry && index > 0 {
            index -= 1;
            let integer_len = integer_out.len();
            let digit = if index < integer_len {
                integer_out[index]
            } else {
                fraction_out[index - integer_len]
            };
            let target = if digit == b'9' { b'0' } else { digit + 1 };
            if index < integer_len {
                integer_out[index] = target;
            } else {
                fraction_out[index - integer_len] = target;
            }
            carry = digit == b'9';
        }
        if carry {
            integer_out.insert(0, b'1');
        }
    }
    let integer_text = String::from_utf8(integer_out).unwrap_or_default();
    let fraction_text = String::from_utf8(fraction_out).unwrap_or_default();
    let magnitude = if digits == 0 {
        integer_text
    } else {
        format!("{}.{}", integer_text, fraction_text)
    };
    if negative && magnitude.bytes().any(|byte| byte != b'0' && byte != b'.') {
        format!("-{}", magnitude)
    } else {
        magnitude
    }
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
    if value.abs() >= 1e21 {
        // `String(1e21)` is "1e+21"; Rust's `{:e}` writes "1e21".
        let text = format!("{:e}", value);
        return match text.split_once('e') {
            Some((mantissa, exponent)) if !exponent.starts_with('-') => {
                format!("{}e+{}", mantissa, exponent)
            }
            _ => text,
        };
    }
    if value.fract() == 0.0 {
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

#[cfg(test)]
mod session_stats_format_depth_tests {
    use super::*;

    #[test]
    fn to_fixed_rounds_exact_ties_away_from_zero() {
        // (2.5).toFixed(0) === "3" and (0.5).toFixed(0) === "1"; Rust's `{:.0}`
        // gives the ties-to-even "2" and "0".
        assert_eq!(to_fixed(2.5, 0), "3");
        assert_eq!(to_fixed(0.5, 0), "1");
        assert_eq!(to_fixed(-2.5, 0), "-3");
        assert_eq!(to_fixed(-0.5, 0), "-1");
        // A tie below zero magnitude stays unsigned.
        assert_eq!(to_fixed(-0.0, 2), "0.00");
    }

    #[test]
    fn to_fixed_rounds_the_exact_binary_value() {
        // The literals are just below the decimal tie, so JavaScript keeps the
        // lower digit.
        assert_eq!(to_fixed(1.005, 2), "1.00");
        assert_eq!(to_fixed(2.675, 2), "2.67");
        assert_eq!(to_fixed(1.45, 1), "1.4");
        assert_eq!(to_fixed(1.55, 1), "1.6");
        assert_eq!(to_fixed(9.995, 2), "9.99");
        assert_eq!(to_fixed(0.9999999, 6), "1.000000");
        assert_eq!(to_fixed(999.5, 0), "1000");
        assert_eq!(to_fixed(0.0, 2), "0.00");
        assert_eq!(to_fixed(1234.0, 1), "1234.0");
    }

    #[test]
    fn to_fixed_leaves_huge_values_to_string_conversion() {
        // `(1e21).toFixed(2) === "1e+21"` and `String(1.5e21) === "1.5e+21"`.
        assert_eq!(to_fixed(1e21, 2), "1e+21");
        assert_eq!(to_fixed(1.5e21, 2), "1.5e+21");
        assert_eq!(format_js_number(1e21), "1e+21");
        assert_eq!(to_fixed(f64::NAN, 2), "NaN");
        assert_eq!(to_fixed(f64::INFINITY, 2), "Infinity");
        assert_eq!(to_fixed(f64::NEG_INFINITY, 2), "-Infinity");
    }
}
