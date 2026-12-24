//! Translated from pi-web lib/transcript-notices.ts.
//!
//! Client-safe: the transcript notices pi's TUI shows under its `notices.*`
//! settings (#1265; one `showCacheMissNotices` before pi 1.6.1). The server
//! derives them from the session entries and hangs them on the chat message they
//! follow; the chat renders them as one line each.
use crate::lib::tool_fields::JsonValue;

/// The notices a chat message carries, one per kind.
#[derive(Clone, Debug, PartialEq)]
pub enum TranscriptNotice {
    /// An assistant response re-billed prompt tokens a cache should have served.
    CacheMiss {
        missed_tokens: f64,
        missed_cost: f64,
        idle_minutes: Option<f64>,
        model_changed: Option<bool>,
    },
    /// Billed prompt-cache warming outside model context (`usage` entry, `kind: "cache_warm"`).
    CacheWarm { cost: f64, note: Option<String> },
    /// What a compaction or branch summary billed.
    SummaryCost { source: String, tokens: f64, cost: f64 },
    /// A provider dropped reasoning from the request: Anthropic thinking blocks
    /// (`thinking_dropped`) or OpenAI reasoning items (`reasoning`), with the
    /// reasons it gave.
    ReasoningDropped {
        provider: String,
        count: f64,
        reasons: Option<Vec<String>>,
    },
}

impl TranscriptNotice {
    /// The union tag the server writes.
    pub fn kind(&self) -> &'static str {
        match self {
            TranscriptNotice::CacheMiss { .. } => "cache_miss",
            TranscriptNotice::CacheWarm { .. } => "cache_warm",
            TranscriptNotice::SummaryCost { .. } => "summary_cost",
            TranscriptNotice::ReasoningDropped { .. } => "reasoning_dropped",
        }
    }

    /// `TranscriptNotice` as the JSON a message carries.
    pub fn to_json(&self) -> JsonValue {
        let mut entries = vec![("kind".to_string(), JsonValue::Text(self.kind().to_string()))];
        let mut push = |key: &str, value: JsonValue| entries.push((key.to_string(), value));
        match self {
            TranscriptNotice::CacheMiss { missed_tokens, missed_cost, idle_minutes, model_changed } => {
                push("missedTokens", JsonValue::Number(*missed_tokens));
                push("missedCost", JsonValue::Number(*missed_cost));
                if let Some(idle_minutes) = idle_minutes {
                    push("idleMinutes", JsonValue::Number(*idle_minutes));
                }
                if let Some(model_changed) = model_changed {
                    push("modelChanged", JsonValue::Bool(*model_changed));
                }
            }
            TranscriptNotice::CacheWarm { cost, note } => {
                push("cost", JsonValue::Number(*cost));
                if let Some(note) = note {
                    push("note", JsonValue::Text(note.clone()));
                }
            }
            TranscriptNotice::SummaryCost { source, tokens, cost } => {
                push("source", JsonValue::Text(source.clone()));
                push("tokens", JsonValue::Number(*tokens));
                push("cost", JsonValue::Number(*cost));
            }
            TranscriptNotice::ReasoningDropped { provider, count, reasons } => {
                push("provider", JsonValue::Text(provider.clone()));
                push("count", JsonValue::Number(*count));
                if let Some(reasons) = reasons {
                    push("reasons", JsonValue::Array(reasons.iter().map(|reason| JsonValue::Text(reason.clone())).collect()));
                }
            }
        }
        JsonValue::Object(entries)
    }
}

fn number_field(entries: &[(String, JsonValue)], key: &str) -> Option<f64> {
    match entries.iter().find(|(name, _)| name == key).map(|(_, value)| value) {
        Some(JsonValue::Number(value)) => Some(*value),
        _ => None,
    }
}

fn text_field(entries: &[(String, JsonValue)], key: &str) -> Option<String> {
    match entries.iter().find(|(name, _)| name == key).map(|(_, value)| value) {
        Some(JsonValue::Text(text)) => Some(text.clone()),
        _ => None,
    }
}

/// One notice out of the JSON a message carries.
pub fn parse_notice(value: &JsonValue) -> Option<TranscriptNotice> {
    let JsonValue::Object(entries) = value else { return None };
    match text_field(entries, "kind")?.as_str() {
        "cache_miss" => Some(TranscriptNotice::CacheMiss {
            missed_tokens: number_field(entries, "missedTokens")?,
            missed_cost: number_field(entries, "missedCost")?,
            idle_minutes: number_field(entries, "idleMinutes"),
            model_changed: match entries.iter().find(|(name, _)| name == "modelChanged").map(|(_, value)| value) {
                Some(JsonValue::Bool(changed)) => Some(*changed),
                _ => None,
            },
        }),
        "cache_warm" => Some(TranscriptNotice::CacheWarm {
            cost: number_field(entries, "cost")?,
            note: text_field(entries, "note"),
        }),
        "summary_cost" => Some(TranscriptNotice::SummaryCost {
            source: text_field(entries, "source")?,
            tokens: number_field(entries, "tokens")?,
            cost: number_field(entries, "cost")?,
        }),
        "reasoning_dropped" => Some(TranscriptNotice::ReasoningDropped {
            provider: text_field(entries, "provider")?,
            count: number_field(entries, "count")?,
            reasons: match entries.iter().find(|(name, _)| name == "reasons").map(|(_, value)| value) {
                Some(JsonValue::Array(reasons)) => Some(
                    reasons
                        .iter()
                        .filter_map(|reason| match reason {
                            JsonValue::Text(text) => Some(text.clone()),
                            _ => None,
                        })
                        .collect(),
                ),
                _ => None,
            },
        }),
        _ => None,
    }
}

/// pi's `notices` settings (1.6.1), one per kind of notice, in its /settings order.
pub const NOTICE_SETTING_KEYS: [&str; 4] = ["cacheMisses", "cacheWarming", "compactionCosts", "reasoningDrops"];

/// Which notices to show, every key filled in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoticeSettings {
    pub cache_misses: bool,
    pub cache_warming: bool,
    pub compaction_costs: bool,
    pub reasoning_drops: bool,
}

/// pi's `SETTINGS_DEFAULTS.notices`: all off.
pub const DEFAULT_NOTICE_SETTINGS: NoticeSettings = NoticeSettings {
    cache_misses: false,
    cache_warming: false,
    compaction_costs: false,
    reasoning_drops: false,
};

/// The setting that shows each kind of notice.
pub fn notice_setting_of_kind(kind: &str) -> Option<&'static str> {
    match kind {
        "cache_miss" => Some("cacheMisses"),
        "cache_warm" => Some("cacheWarming"),
        "summary_cost" => Some("compactionCosts"),
        "reasoning_dropped" => Some("reasoningDrops"),
        _ => None,
    }
}

/// Whether this kind of notice is on in `settings`.
pub fn notice_enabled(settings: NoticeSettings, kind: &str) -> bool {
    match notice_setting_of_kind(kind) {
        Some("cacheMisses") => settings.cache_misses,
        Some("cacheWarming") => settings.cache_warming,
        Some("compactionCosts") => settings.compaction_costs,
        Some("reasoningDrops") => settings.reasoning_drops,
        _ => false,
    }
}

pub fn is_notice_setting_key(value: &str) -> bool {
    NOTICE_SETTING_KEYS.contains(&value)
}

/// The property a chat message carries its notices in; never part of pi's message.
pub const TRANSCRIPT_NOTICES_KEY: &str = "transcriptNotices";

/// `getTranscriptNotices(message)`: the notices a chat message carries, empty for
/// one without.
pub fn get_transcript_notices(message: &JsonValue) -> Vec<TranscriptNotice> {
    let JsonValue::Object(entries) = message else { return Vec::new() };
    match entries.iter().find(|(key, _)| key == TRANSCRIPT_NOTICES_KEY).map(|(_, value)| value) {
        Some(JsonValue::Array(notices)) => notices.iter().filter_map(parse_notice).collect(),
        _ => Vec::new(),
    }
}

/// `withTranscriptNotices(message, notices)`: a copy carrying them, the message
/// itself when there are none.
pub fn with_transcript_notices(message: &JsonValue, notices: &[TranscriptNotice]) -> JsonValue {
    if notices.is_empty() {
        return message.clone();
    }
    let mut entries = match message {
        JsonValue::Object(entries) => entries.clone(),
        _ => Vec::new(),
    };
    let value = JsonValue::Array(notices.iter().map(TranscriptNotice::to_json).collect());
    match entries.iter_mut().find(|(key, _)| key == TRANSCRIPT_NOTICES_KEY) {
        Some(entry) => entry.1 = value,
        None => entries.push((TRANSCRIPT_NOTICES_KEY.to_string(), value)),
    }
    JsonValue::Object(entries)
}

/// pi's TUI `formatTokens()`: 950, 8.5k, 85k, 1.2M (these notices and a reply's
/// usage line).
pub fn format_notice_tokens(count: f64) -> String {
    if count < 1000.0 {
        // `count.toString()`: whole numbers have no decimal point.
        if count.fract() == 0.0 {
            format!("{}", count as i64)
        } else {
            format!("{count}")
        }
    } else if count < 10_000.0 {
        format!("{}k", js_to_fixed(count / 1000.0, 1))
    } else if count < 1_000_000.0 {
        // `Math.round()`: halves go up.
        format!("{}k", (count / 1000.0 + 0.5).floor() as i64)
    } else if count < 10_000_000.0 {
        format!("{}M", js_to_fixed(count / 1_000_000.0, 1))
    } else {
        format!("{}M", (count / 1_000_000.0 + 0.5).floor() as i64)
    }
}

/// `number.toFixed(digits)`: the double's exact decimal value, rounded at
/// `digits` with halves away from zero (`(0.125).toFixed(2)` is `"0.13"`, while
/// `(0.015).toFixed(2)` is `"0.01"` — that double is just below 0.015).
pub fn js_to_fixed(value: f64, digits: usize) -> String {
    if value.is_nan() {
        return "NaN".to_string();
    }
    if value.is_infinite() {
        return if value > 0.0 { "Infinity" } else { "-Infinity" }.to_string();
    }
    let negative = value < 0.0;
    // Twenty digits of headroom: the exact expansion needs no more at this size.
    let exact = format!("{:.*}", digits + 20, value.abs());
    let (mut integer, fraction) = match exact.split_once('.') {
        Some((integer, fraction)) => (integer.to_string(), fraction.to_string()),
        None => (exact.clone(), String::new()),
    };
    let mut kept: Vec<u8> = fraction.bytes().take(digits).collect();
    kept.resize(digits, b'0');
    let tail: Vec<u8> = fraction.bytes().skip(digits).collect();
    // `>= b'5'` is "at least half a unit": a tie rounds away from zero.
    let round_up = tail.first().is_some_and(|digit| *digit >= b'5');
    if round_up {
        let mut carry = true;
        for digit in kept.iter_mut().rev() {
            if !carry {
                break;
            }
            if *digit == b'9' {
                *digit = b'0';
            } else {
                *digit += 1;
                carry = false;
            }
        }
        if carry {
            integer = increment_decimal(&integer);
        }
    }
    let fraction = String::from_utf8_lossy(&kept).into_owned();
    format!("{}{integer}.{fraction}", if negative { "-" } else { "" })
}

fn increment_decimal(value: &str) -> String {
    let mut digits: Vec<u8> = value.bytes().collect();
    for digit in digits.iter_mut().rev() {
        if *digit == b'9' {
            *digit = b'0';
        } else {
            *digit += 1;
            return String::from_utf8_lossy(&digits).into_owned();
        }
    }
    format!("1{}", String::from_utf8_lossy(&digits))
}

/// The TUI's cost suffix: shown from a cent up, two decimals.
pub fn format_notice_cost(cost: f64) -> Option<String> {
    (cost >= 0.01).then(|| format!("${}", js_to_fixed(cost, 2)))
}

/// The TUI's cache-warming cost: six decimals, trailing zeros past the third dropped.
pub fn format_cache_warm_cost(cost: f64) -> String {
    format!("${}", drop_trailing_zeros(&js_to_fixed(cost, 6)))
}

/// `(\.\d{3}\d*?)0+$` → `$1`: at least three decimals stay.
fn drop_trailing_zeros(fixed: &str) -> String {
    let Some(dot) = fixed.find('.') else { return fixed.to_string() };
    let fraction = &fixed[dot + 1..];
    if fraction.len() <= 3 || !fraction.ends_with('0') {
        return fixed.to_string();
    }
    let trimmed = fraction.trim_end_matches('0');
    let keep = trimmed.len().max(3);
    format!("{}.{}", &fixed[..dot], &fraction[..keep])
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CacheMissSummary {
    pub count: usize,
    pub missed_tokens: f64,
    pub missed_cost: f64,
}

/// `summarizeCacheMisses(messages)`: the cache misses of `messages` added up, for
/// a folded Process details header; `None` when there are none.
pub fn summarize_cache_misses(messages: &[JsonValue]) -> Option<CacheMissSummary> {
    let mut summary: Option<CacheMissSummary> = None;
    for message in messages {
        for notice in get_transcript_notices(message) {
            let TranscriptNotice::CacheMiss { missed_tokens, missed_cost, .. } = notice else { continue };
            let entry = summary.get_or_insert(CacheMissSummary {
                count: 0,
                missed_tokens: 0.0,
                missed_cost: 0.0,
            });
            entry.count += 1;
            entry.missed_tokens += missed_tokens;
            entry.missed_cost += missed_cost;
        }
    }
    summary
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message_with(notices: &[JsonValue]) -> JsonValue {
        JsonValue::Object(vec![
            ("role".to_string(), JsonValue::Text("assistant".to_string())),
            (TRANSCRIPT_NOTICES_KEY.to_string(), JsonValue::Array(notices.to_vec())),
        ])
    }

    fn cache_miss(tokens: f64, cost: f64) -> JsonValue {
        JsonValue::Object(vec![
            ("kind".to_string(), JsonValue::Text("cache_miss".to_string())),
            ("missedTokens".to_string(), JsonValue::Number(tokens)),
            ("missedCost".to_string(), JsonValue::Number(cost)),
        ])
    }

    #[test]
    fn notices_match_source() {
        assert_eq!(format_notice_tokens(950.0), "950");
        assert_eq!(format_notice_tokens(8_500.0), "8.5k");
        assert_eq!(format_notice_tokens(85_000.0), "85k");
        assert_eq!(format_notice_tokens(1_200_000.0), "1.2M");
        assert_eq!(format_notice_tokens(12_000_000.0), "12M");
        // `toFixed(1)` keeps a trailing zero and rounds halves away from zero.
        assert_eq!(format_notice_tokens(9_960.0), "10.0k");
        // 9.95 is stored just below 9.95, so `toFixed(1)` gives 9.9.
        assert_eq!(format_notice_tokens(9_950.0), "9.9k");
        assert_eq!(format_notice_tokens(1_050_000.0), "1.1M");
        assert_eq!(format_notice_cost(0.001), None);
        assert_eq!(format_notice_cost(0.01).as_deref(), Some("$0.01"));
        assert_eq!(format_notice_cost(1.234).as_deref(), Some("$1.23"));
        assert_eq!(format_notice_cost(0.015).as_deref(), Some("$0.01"));
        assert_eq!(format_notice_cost(0.125).as_deref(), Some("$0.13"));
        assert_eq!(js_to_fixed(-0.125, 2), "-0.13");
        assert_eq!(format_cache_warm_cost(0.0012), "$0.0012");
        assert_eq!(format_cache_warm_cost(0.01), "$0.010");
        assert_eq!(format_cache_warm_cost(1.0), "$1.000");
    }

    #[test]
    fn settings_and_kinds_match_source() {
        assert_eq!(notice_setting_of_kind("cache_miss"), Some("cacheMisses"));
        assert_eq!(notice_setting_of_kind("cache_warm"), Some("cacheWarming"));
        assert_eq!(notice_setting_of_kind("summary_cost"), Some("compactionCosts"));
        assert_eq!(notice_setting_of_kind("reasoning_dropped"), Some("reasoningDrops"));
        assert_eq!(notice_setting_of_kind("other"), None);
        assert!(is_notice_setting_key("reasoningDrops"));
        assert!(!is_notice_setting_key("cache_miss"));
        assert_eq!(NOTICE_SETTING_KEYS, ["cacheMisses", "cacheWarming", "compactionCosts", "reasoningDrops"]);
        assert_eq!(
            DEFAULT_NOTICE_SETTINGS,
            NoticeSettings {
                cache_misses: false,
                cache_warming: false,
                compaction_costs: false,
                reasoning_drops: false,
            }
        );
        assert!(!notice_enabled(DEFAULT_NOTICE_SETTINGS, "cache_miss"));
        assert!(notice_enabled(
            NoticeSettings { cache_misses: true, ..DEFAULT_NOTICE_SETTINGS },
            "cache_miss"
        ));
    }

    #[test]
    fn a_message_carries_its_notices() {
        let message = message_with(&[cache_miss(100.0, 0.5)]);
        let notices = get_transcript_notices(&message);
        assert_eq!(notices.len(), 1);
        assert_eq!(notices[0].kind(), "cache_miss");
        assert_eq!(
            notices[0],
            TranscriptNotice::CacheMiss {
                missed_tokens: 100.0,
                missed_cost: 0.5,
                idle_minutes: None,
                model_changed: None,
            }
        );
        // A message without them, and a non-object, carry none.
        assert!(get_transcript_notices(&JsonValue::Object(vec![])).is_empty());
        assert!(get_transcript_notices(&JsonValue::Null).is_empty());
        // Adding them keeps the message's other fields.
        let plain = JsonValue::Object(vec![("role".to_string(), JsonValue::Text("assistant".to_string()))]);
        let carried = with_transcript_notices(&plain, &notices);
        assert_eq!(get_transcript_notices(&carried), notices);
        // No notices: the message itself.
        assert_eq!(with_transcript_notices(&plain, &[]), plain);
    }

    #[test]
    fn summary_adds_up_cache_misses() {
        let messages = vec![
            message_with(&[cache_miss(100.0, 0.5)]),
            JsonValue::Object(vec![("role".to_string(), JsonValue::Text("user".to_string()))]),
            message_with(&[
                cache_miss(50.0, 0.25),
                JsonValue::Object(vec![("kind".to_string(), JsonValue::Text("cache_warm".to_string()))]),
            ]),
        ];
        let summary = summarize_cache_misses(&messages).unwrap();
        assert_eq!(summary.count, 2);
        assert_eq!(summary.missed_tokens, 150.0);
        assert_eq!(summary.missed_cost, 0.75);
        assert!(summarize_cache_misses(&messages[1..2]).is_none());
    }

    #[test]
    fn every_kind_survives_a_round_trip() {
        let notices = vec![
            TranscriptNotice::CacheMiss {
                missed_tokens: 10.0,
                missed_cost: 0.1,
                idle_minutes: Some(5.0),
                model_changed: Some(true),
            },
            TranscriptNotice::CacheWarm { cost: 0.001, note: Some("warm".to_string()) },
            TranscriptNotice::SummaryCost {
                source: "compaction".to_string(),
                tokens: 20.0,
                cost: 0.2,
            },
            TranscriptNotice::ReasoningDropped {
                provider: "anthropic".to_string(),
                count: 2.0,
                reasons: Some(vec!["redacted".to_string()]),
            },
        ];
        let carried = with_transcript_notices(&JsonValue::Object(vec![]), &notices);
        assert_eq!(get_transcript_notices(&carried), notices);
    }
}
