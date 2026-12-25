//! Translated from pi-web lib/i18n/format.ts.
//!
//! Message interpolation, translate lookup, relative-time unit selection and
//! the compact sidebar time. Locale-aware `Intl` formatting is host code:
//!
//! TODO(untranslated): Intl.RelativeTimeFormat / toLocaleTimeString — `Intl` is
//! a JS host API; `relative_time_unit` and the compact unit tables are
//! translated, and English wording stands in for the full formatter.
//! TODO(untranslated): translateMessage's console.warn in development.

use std::collections::HashMap;

use crate::lib::default_cwd_name::LocalDate;
use crate::lib::lib_i18n_types::Locale;

pub type MessagesByLocale = HashMap<String, HashMap<String, String>>;

/// Named interpolation inputs: a map or a slice/vec/array of pairs.
pub trait MessageParams {
    fn param(&self, name: &str) -> Option<&str>;
}

impl MessageParams for HashMap<String, String> {
    fn param(&self, name: &str) -> Option<&str> {
        self.get(name).map(String::as_str)
    }
}

impl<K: AsRef<str>, V: AsRef<str>> MessageParams for [(K, V)] {
    fn param(&self, name: &str) -> Option<&str> {
        self.iter()
            .find(|(key, _)| key.as_ref() == name)
            .map(|(_, value)| value.as_ref())
    }
}

impl<K: AsRef<str>, V: AsRef<str>, const N: usize> MessageParams for [(K, V); N] {
    fn param(&self, name: &str) -> Option<&str> {
        self.as_slice().param(name)
    }
}

impl<K: AsRef<str>, V: AsRef<str>> MessageParams for Vec<(K, V)> {
    fn param(&self, name: &str) -> Option<&str> {
        self.as_slice().param(name)
    }
}

impl<K: AsRef<str>, V: AsRef<str>> MessageParams for &[(K, V)] {
    fn param(&self, name: &str) -> Option<&str> {
        (**self).param(name)
    }
}

/// `interpolateMessage`: replace `{name}` where `params` has a value; unknown
/// placeholders stay as written.
pub fn interpolate_message<P: MessageParams + ?Sized>(message: &str, params: &P) -> String {
    let chars: Vec<char> = message.chars().collect();
    let mut out = String::new();
    let mut index = 0usize;
    while index < chars.len() {
        if chars[index] == '{' {
            if let Some(close) = chars[index + 1..].iter().position(|character| *character == '}') {
                let close = index + 1 + close;
                let name: String = chars[index + 1..close].iter().collect();
                let valid = !name.is_empty()
                    && name.chars().all(|character| character.is_alphanumeric() || matches!(character, '_' | '.' | '-'));
                if valid {
                    match params.param(&name) {
                        Some(value) => out.push_str(value),
                        None => out.extend(&chars[index..=close]),
                    }
                    index = close + 1;
                    continue;
                }
            }
        }
        out.push(chars[index]);
        index += 1;
    }
    out
}

/// `translateMessage`: the locale's message, then English, then the key.
pub fn translate_message(
    locale: Locale,
    key: &str,
    messages: &MessagesByLocale,
    params: &HashMap<String, String>,
) -> String {
    let message = messages
        .get(locale.id())
        .and_then(|table| table.get(key))
        .or_else(|| messages.get("en").and_then(|table| table.get(key)));
    match message {
        Some(message) => interpolate_message(message, params),
        None => key.to_string(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelativeTimeUnit {
    Second,
    Minute,
    Hour,
    Day,
}

impl RelativeTimeUnit {
    pub fn id(self) -> &'static str {
        match self {
            Self::Second => "second",
            Self::Minute => "minute",
            Self::Hour => "hour",
            Self::Day => "day",
        }
    }
}

/// Each unit's ms length and the rounded count that moves on to the next unit.
pub const RELATIVE_TIME_UNITS: [(RelativeTimeUnit, f64, f64); 4] = [
    (RelativeTimeUnit::Second, 1_000.0, 60.0),
    (RelativeTimeUnit::Minute, 60_000.0, 60.0),
    (RelativeTimeUnit::Hour, 3_600_000.0, 24.0),
    (RelativeTimeUnit::Day, 86_400_000.0, f64::INFINITY),
];

/// The unit/divisor/value `formatRelativeTime` picks: the first unit whose
/// rounded count is below its limit, else days.
pub fn relative_time_unit(diff_ms: f64) -> (RelativeTimeUnit, f64, i64) {
    let (unit, divisor) = RELATIVE_TIME_UNITS
        .iter()
        .find(|(_, unit_ms, limit)| (diff_ms / unit_ms).round().abs() < *limit)
        .map(|(unit, unit_ms, _)| (*unit, *unit_ms))
        .unwrap_or((RelativeTimeUnit::Day, 86_400_000.0));
    (unit, divisor, (diff_ms / divisor).round() as i64)
}

/// `formatRelativeTime`: English fallback wording around the selected unit.
pub fn format_relative_time(target_ms: f64, now_ms: f64) -> String {
    let (unit, _, value) = relative_time_unit(target_ms - now_ms);
    let unit_name = unit.id();
    if value == 0 {
        format!("this {unit_name}")
    } else if value > 0 {
        format!("in {value} {unit_name}{}", if value.abs() == 1 { "" } else { "s" })
    } else {
        format!("{value} {unit_name}{} ago", if value.abs() == 1 { "" } else { "s" })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Timestamp {
    pub epoch_ms: f64,
    pub date: LocalDate,
    pub hour: u32,
    pub minute: u32,
}

/// `formatUpdatedTime`: today shows `HH:MM`; earlier times use relative time.
pub fn format_updated_time(target: Option<Timestamp>, now: Timestamp) -> String {
    let Some(target) = target else {
        return String::new();
    };
    if !target.epoch_ms.is_finite() {
        return String::new();
    }
    if target.date == now.date {
        return format!("{:02}:{:02}", target.hour, target.minute);
    }
    let formatted = format_relative_time(target.epoch_ms, now.epoch_ms);
    if formatted.starts_with('-') && formatted.ends_with(" ago") {
        formatted[1..].to_string()
    } else {
        formatted
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShortTimeUnits {
    pub now: &'static str,
    pub minute: &'static str,
    pub hour: &'static str,
    pub day: &'static str,
    pub week: &'static str,
    pub month: &'static str,
    pub year: &'static str,
}

pub const SHORT_TIME_UNITS_EN: ShortTimeUnits = ShortTimeUnits {
    now: "now", minute: "m", hour: "h", day: "d", week: "w", month: "mo", year: "y",
};
pub const SHORT_TIME_UNITS_ZH_CN: ShortTimeUnits = ShortTimeUnits {
    now: "刚刚", minute: "分", hour: "小时", day: "天", week: "周", month: "个月", year: "年",
};
pub const SHORT_TIME_UNITS_ZH_TW: ShortTimeUnits = ShortTimeUnits {
    now: "剛剛", minute: "分", hour: "小時", day: "天", week: "週", month: "個月", year: "年",
};
pub const SHORT_TIME_UNITS_KO: ShortTimeUnits = ShortTimeUnits {
    now: "방금", minute: "분", hour: "시간", day: "일", week: "주", month: "개월", year: "년",
};
pub const SHORT_TIME_UNITS_RU: ShortTimeUnits = ShortTimeUnits {
    now: "сейчас", minute: "мин", hour: "ч", day: "д", week: "нед", month: "мес", year: "г",
};
pub const SHORT_TIME_UNITS_AR: ShortTimeUnits = ShortTimeUnits {
    now: "الآن", minute: " د", hour: " س", day: " ي", week: " أسبوع", month: " شهر", year: " سنة",
};

pub fn short_time_units(locale: Locale) -> ShortTimeUnits {
    match locale {
        Locale::En => SHORT_TIME_UNITS_EN,
        Locale::ZhCn => SHORT_TIME_UNITS_ZH_CN,
        Locale::ZhTw => SHORT_TIME_UNITS_ZH_TW,
        Locale::Ko => SHORT_TIME_UNITS_KO,
        Locale::Ru => SHORT_TIME_UNITS_RU,
        Locale::Ar => SHORT_TIME_UNITS_AR,
    }
}

/// `formatShortRelativeTime`: compact elapsed time; a future time reads "now".
pub fn format_short_relative_time(target_ms: f64, locale: Locale, now_ms: f64) -> String {
    let elapsed_ms = now_ms - target_ms;
    if !elapsed_ms.is_finite() {
        return String::new();
    }
    let units = short_time_units(locale);
    let elapsed = elapsed_ms.max(0.0);
    let minutes = (elapsed / 60_000.0).floor() as u64;
    if minutes < 1 {
        return units.now.to_string();
    }
    if minutes < 60 {
        return format!("{minutes}{}", units.minute);
    }
    let hours = (elapsed / 3_600_000.0).floor() as u64;
    if hours < 24 {
        return format!("{hours}{}", units.hour);
    }
    let days = (elapsed / 86_400_000.0).floor() as u64;
    if days < 7 {
        return format!("{days}{}", units.day);
    }
    if days < 30 {
        return format!("{}{}", days / 7, units.week);
    }
    if days < 365 {
        return format!("{}{}", (days / 30).max(1), units.month);
    }
    format!("{}{}", days / 365, units.year)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params(entries: &[(&str, &str)]) -> HashMap<String, String> {
        entries.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect()
    }

    #[test]
    fn interpolation_replaces_known_placeholders() {
        assert_eq!(
            interpolate_message("Hi {name}, {count} items {unknown}", &params(&[("name", "A"), ("count", "2")])),
            "Hi A, 2 items {unknown}"
        );
        assert_eq!(interpolate_message("{bad key}", &params(&[("bad key", "x")])), "{bad key}");
        assert_eq!(interpolate_message("no placeholders", &HashMap::new()), "no placeholders");
        assert_eq!(interpolate_message("{a.b-c_d}", &params(&[("a.b-c_d", "v")])), "v");
    }

    fn messages() -> MessagesByLocale {
        let mut en = HashMap::new();
        en.insert("greet".to_string(), "Hello {name}".to_string());
        let mut zh = HashMap::new();
        zh.insert("greet".to_string(), "你好 {name}".to_string());
        let mut all = HashMap::new();
        all.insert("en".to_string(), en);
        all.insert("zh-CN".to_string(), zh);
        all
    }

    #[test]
    fn translate_falls_back_to_english_then_the_key() {
        let messages = messages();
        assert_eq!(translate_message(Locale::ZhCn, "greet", &messages, &params(&[("name", "A")])), "你好 A");
        assert_eq!(translate_message(Locale::Ko, "greet", &messages, &params(&[("name", "A")])), "Hello A");
        assert_eq!(translate_message(Locale::En, "missing", &messages, &HashMap::new()), "missing");
    }

    #[test]
    fn relative_units_follow_the_rounded_value() {
        // 59.6 s rounds to 1 minute.
        assert_eq!(relative_time_unit(59_600.0).0, RelativeTimeUnit::Minute);
        assert_eq!(relative_time_unit(59_600.0).2, 1);
        // 23.5 h rounds to 1 day.
        assert_eq!(relative_time_unit(23.5 * 3_600_000.0).0, RelativeTimeUnit::Day);
        assert_eq!(relative_time_unit(-90_000.0).0, RelativeTimeUnit::Minute);
        assert_eq!(relative_time_unit(-90_000.0).2, -2);
        assert_eq!(relative_time_unit(0.0).0, RelativeTimeUnit::Second);
    }

    #[test]
    fn relative_format_uses_english_words() {
        assert_eq!(format_relative_time(0.0, 0.0), "this second");
        assert_eq!(format_relative_time(60_000.0, 0.0), "in 1 minute");
        assert_eq!(format_relative_time(-120_000.0, 0.0), "-2 minutes ago");
    }

    fn timestamp(date: LocalDate, hour: u32, minute: u32, epoch_ms: f64) -> Timestamp {
        Timestamp { epoch_ms, date, hour, minute }
    }

    #[test]
    fn updated_time_shows_today_as_clock_time() {
        let today = LocalDate { year: 2024, month: 1, day: 2 };
        let now = timestamp(today, 12, 0, 1_000_000.0);
        assert_eq!(format_updated_time(Some(timestamp(today, 9, 5, 0.0)), now.clone()), "09:05");
        let older = timestamp(LocalDate { year: 2024, month: 1, day: 1 }, 23, 0, 1_000_000.0 - 3_600_000.0);
        assert_eq!(format_updated_time(Some(older), now), "1 hour ago");
        assert_eq!(format_updated_time(None, timestamp(today, 0, 0, 0.0)), "");
    }

    #[test]
    fn compact_time_matches_units() {
        let now = 1_000_000_000.0;
        assert_eq!(format_short_relative_time(now + 1_000.0, Locale::En, now), "now");
        assert_eq!(format_short_relative_time(now - 5.0 * 60_000.0, Locale::En, now), "5m");
        assert_eq!(format_short_relative_time(now - 3.0 * 3_600_000.0, Locale::En, now), "3h");
        assert_eq!(format_short_relative_time(now - 2.0 * 86_400_000.0, Locale::En, now), "2d");
        assert_eq!(format_short_relative_time(now - 10.0 * 86_400_000.0, Locale::En, now), "1w");
        assert_eq!(format_short_relative_time(now - 40.0 * 86_400_000.0, Locale::En, now), "1mo");
        assert_eq!(format_short_relative_time(now - 400.0 * 86_400_000.0, Locale::En, now), "1y");
        assert_eq!(format_short_relative_time(now - 5.0 * 60_000.0, Locale::ZhCn, now), "5分");
        assert_eq!(format_short_relative_time(f64::NAN, Locale::En, now), "");
    }
}

#[cfg(test)]
mod lib_i18n_format_depth_tests {
    use super::*;

    fn params(entries: &[(&str, &str)]) -> HashMap<String, String> {
        entries
            .iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect()
    }

    fn messages() -> MessagesByLocale {
        let mut en = HashMap::new();
        en.insert("greet".to_string(), "Hello {name}".to_string());
        let mut zh = HashMap::new();
        zh.insert("greet".to_string(), "你好 {name}".to_string());
        let mut all = HashMap::new();
        all.insert("en".to_string(), en);
        all.insert("zh-CN".to_string(), zh);
        all
    }

    #[test]
    fn the_interpolation_rules_match_source() {
        // `{name}` where `params` has a value;
        // unknown placeholders stay as written.
        assert_eq!(
            interpolate_message("Hi {name}, {count} items {unknown}", &params(&[("name", "A"), ("count", "2")])),
            "Hi A, 2 items {unknown}"
        );
        assert_eq!(interpolate_message("{bad key}", &params(&[("bad key", "x")])), "{bad key}");
        assert_eq!(interpolate_message("no placeholders", &HashMap::new()), "no placeholders");
        assert_eq!(interpolate_message("{a.b-c_d}", &params(&[("a.b-c_d", "v")])), "v");
    }

    #[test]
    fn the_translation_falls_back_to_english_then_the_key() {
        let messages = messages();
        assert_eq!(
            translate_message(Locale::ZhCn, "greet", &messages, &params(&[("name", "A")])),
            "你好 A"
        );
        assert_eq!(
            translate_message(Locale::Ko, "greet", &messages, &params(&[("name", "A")])),
            "Hello A"
        );
        assert_eq!(
            translate_message(Locale::En, "missing", &messages, &HashMap::new()),
            "missing"
        );
    }

    #[test]
    fn the_relative_unit_follows_the_rounded_value() {
        // 59.6 s is "1 minute ago", not "60 seconds ago".
        assert_eq!(relative_time_unit(59_600.0).0, RelativeTimeUnit::Minute);
        // 23.5 h is "1 day ago", not "24 hours ago".
        assert_eq!(relative_time_unit(23.5 * 3_600_000.0).0, RelativeTimeUnit::Day);
        // A negative difference reads past.
        assert_eq!(relative_time_unit(-90_000.0).0, RelativeTimeUnit::Minute);
        assert_eq!(relative_time_unit(-90_000.0).2, -2);
        assert_eq!(relative_time_unit(0.0).0, RelativeTimeUnit::Second);
    }

    #[test]
    fn the_compact_time_matches_the_units() {
        let now = 1_000_000_000.0;
        assert_eq!(format_short_relative_time(now + 1_000.0, Locale::En, now), "now");
        assert_eq!(format_short_relative_time(now - 5.0 * 60_000.0, Locale::En, now), "5m");
        assert_eq!(format_short_relative_time(now - 3.0 * 3_600_000.0, Locale::En, now), "3h");
        assert_eq!(format_short_relative_time(now - 2.0 * 86_400_000.0, Locale::En, now), "2d");
        assert_eq!(format_short_relative_time(now - 10.0 * 86_400_000.0, Locale::En, now), "1w");
        assert_eq!(format_short_relative_time(now - 40.0 * 86_400_000.0, Locale::En, now), "1mo");
        assert_eq!(format_short_relative_time(now - 400.0 * 86_400_000.0, Locale::En, now), "1y");
        assert_eq!(format_short_relative_time(now - 5.0 * 60_000.0, Locale::ZhCn, now), "5分");
        // A future time reads "now"; an invalid one is empty.
        assert_eq!(format_short_relative_time(f64::NAN, Locale::En, now), "");
    }

    #[test]
    fn the_updated_time_shows_today_as_clock_time() {
        let today = LocalDate { year: 2024, month: 1, day: 2 };
        let now = Timestamp { epoch_ms: 1_000_000.0, date: today, hour: 12, minute: 0 };
        assert_eq!(
            format_updated_time(Some(Timestamp { epoch_ms: 0.0, date: today, hour: 9, minute: 5 }), now.clone()),
            "09:05"
        );
        // An earlier day uses the relative time.
        let older = Timestamp {
            epoch_ms: 1_000_000.0 - 3_600_000.0,
            date: LocalDate { year: 2024, month: 1, day: 1 },
            hour: 23,
            minute: 0,
        };
        assert_eq!(format_updated_time(Some(older), now), "1 hour ago");
        assert_eq!(format_updated_time(None, now), "");
        // An invalid timestamp is empty.
        assert_eq!(format_updated_time(Some(Timestamp { epoch_ms: f64::NAN, date: today, hour: 0, minute: 0 }), now), "");
    }

    #[test]
    fn the_unit_tables_match_source() {
        assert_eq!(
            SHORT_TIME_UNITS_EN,
            ShortTimeUnits { now: "now", minute: "m", hour: "h", day: "d", week: "w", month: "mo", year: "y" }
        );
        assert_eq!(SHORT_TIME_UNITS_ZH_CN.minute, "分");
        assert_eq!(SHORT_TIME_UNITS_AR.now, "الآن");
    }
}
