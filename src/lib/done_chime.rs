//! Translated from pi-web lib/done-chime.ts.
//!
//! One completion, one chime per browser. Each page that chimes writes the
//! session's id and time to localStorage; a page skips a completion some page
//! already chimed for. Best-effort, not a lock.

use std::collections::HashMap;

pub const DONE_CHIME_STORAGE_KEY: &str = "pi-web:done-chimes";
/// Two pages showing the same session get its `agent_end` together: the second
/// one skips a chime for that session this recent.
pub const DONE_CHIME_SAME_EVENT_MS: u64 = 3_000;
/// Claims older than this are dropped when the record is written.
pub const DONE_CHIME_RECORD_MS: u64 = 24 * 60 * 60 * 1000;
pub const DONE_CHIME_RECORD_MAX: usize = 200;

/// The `Storage` subset the chime record uses.
pub trait DoneChimeStorage {
    fn get_item(&self, key: &str) -> Option<String>;
    fn set_item(&mut self, key: &str, value: &str);
}

pub type DoneChimeRecord = HashMap<String, f64>;

fn json_escape(value: &str) -> String {
    let mut out = String::from("\"");
    for character in value.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn parse_json_string(text: &str, start: usize) -> Option<(String, usize)> {
    let bytes = text.as_bytes();
    let mut out = String::new();
    let mut index = start + 1;
    while index < bytes.len() {
        match bytes[index] {
            b'"' => return Some((out, index + 1)),
            b'\\' => {
                index += 1;
                let escaped = *bytes.get(index)?;
                match escaped {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        let hex = text.get(index + 1..index + 5)?;
                        let code = u32::from_str_radix(hex, 16).ok()?;
                        out.push(char::from_u32(code)?);
                        index += 4;
                    }
                    _ => return None,
                }
            }
            _ => out.push(bytes[index] as char),
        }
        index += 1;
    }
    None
}

/// The minimal `JSON.parse` + filter of `readRecord`: an object of
/// string -> finite number. Any parse failure reads as `{}`.
pub fn parse_chime_record(raw: &str) -> DoneChimeRecord {
    let trimmed = raw.trim();
    if !trimmed.starts_with('{') || !trimmed.ends_with('}') {
        return DoneChimeRecord::new();
    }
    let inner = &trimmed[1..trimmed.len() - 1];
    let mut record = DoneChimeRecord::new();
    let mut cursor = 0usize;
    let bytes = inner.as_bytes();
    while cursor < bytes.len() {
        while cursor < bytes.len() && matches!(bytes[cursor], b' ' | b'\t' | b'\n' | b'\r' | b',') {
            cursor += 1;
        }
        if cursor >= bytes.len() {
            break;
        }
        if bytes[cursor] != b'"' {
            return DoneChimeRecord::new();
        }
        let (key, next) = match parse_json_string(inner, cursor) {
            Some(parsed) => parsed,
            None => return DoneChimeRecord::new(),
        };
        cursor = next;
        while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
            cursor += 1;
        }
        if cursor >= bytes.len() || bytes[cursor] != b':' {
            return DoneChimeRecord::new();
        }
        cursor += 1;
        while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
            cursor += 1;
        }
        let start = cursor;
        while cursor < bytes.len() && !matches!(bytes[cursor], b',' | b'}' | b' ' | b'\t' | b'\n' | b'\r') {
            cursor += 1;
        }
        let number: f64 = inner[start..cursor].parse().unwrap_or(f64::NAN);
        if number.is_finite() {
            record.insert(key, number);
        }
        while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
            cursor += 1;
        }
    }
    record
}

fn read_record(storage: &dyn DoneChimeStorage) -> DoneChimeRecord {
    match storage.get_item(DONE_CHIME_STORAGE_KEY) {
        Some(raw) if !raw.is_empty() => parse_chime_record(&raw),
        _ => DoneChimeRecord::new(),
    }
}

fn serialize_record(record: &DoneChimeRecord) -> String {
    let mut entries: Vec<(&String, &f64)> = record.iter().collect();
    entries.sort_by(|a, b| b.1.partial_cmp(a.1).unwrap_or(std::cmp::Ordering::Equal));
    let body: Vec<String> = entries
        .iter()
        .map(|(id, at)| {
            let number = if at.fract() == 0.0 { format!("{}", **at as i64) } else { format!("{at}") };
            format!("{}:{}", json_escape(id), number)
        })
        .collect();
    format!("{{{}}}", body.join(","))
}

/// `claimDoneChime(sessionIds, since, now, storage)`: true when one id has no
/// chime at or after `since`, and that id is recorded as chimed `now`.
pub fn claim_done_chime(
    session_ids: &[String],
    since: f64,
    now: f64,
    storage: Option<&mut dyn DoneChimeStorage>,
) -> bool {
    if session_ids.is_empty() {
        return false;
    }
    let Some(storage) = storage else {
        return true;
    };
    let mut record = read_record(storage);
    let unclaimed: Vec<&String> = session_ids
        .iter()
        .filter(|id| !matches!(record.get(*id), Some(at) if *at >= since))
        .collect();
    if unclaimed.is_empty() {
        return false;
    }
    for id in &unclaimed {
        record.insert((*id).clone(), now);
    }
    record.retain(|_, at| now - *at <= DONE_CHIME_RECORD_MS as f64);
    let mut kept: Vec<(String, f64)> = record.into_iter().collect();
    kept.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    kept.truncate(DONE_CHIME_RECORD_MAX);
    let kept: DoneChimeRecord = kept.into_iter().collect();
    storage.set_item(DONE_CHIME_STORAGE_KEY, &serialize_record(&kept));
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[derive(Default)]
    struct MemoryStorage {
        values: HashMap<String, String>,
    }
    impl DoneChimeStorage for MemoryStorage {
        fn get_item(&self, key: &str) -> Option<String> {
            self.values.get(key).cloned()
        }
        fn set_item(&mut self, key: &str, value: &str) {
            self.values.insert(key.to_string(), value.to_string());
        }
    }

    fn ids(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn parses_a_record_and_drops_non_numbers() {
        let record = parse_chime_record("{\"a\":1,\"b\":2.5,\"c\":\"x\",\"d\":true}");
        assert_eq!(record.get("a"), Some(&1.0));
        assert_eq!(record.get("b"), Some(&2.5));
        assert!(!record.contains_key("c"));
        assert!(!record.contains_key("d"));
        assert!(parse_chime_record("[]").is_empty());
        assert!(parse_chime_record("not json").is_empty());
    }

    #[test]
    fn serializes_most_recent_first_as_numbers() {
        let mut record = DoneChimeRecord::new();
        record.insert("old".into(), 1.0);
        record.insert("new".into(), 2.0);
        assert_eq!(serialize_record(&record), "{\"new\":2,\"old\":1}");
    }

    #[test]
    fn empty_session_list_never_chimes() {
        assert!(!claim_done_chime(&[], 0.0, 10.0, None));
    }

    #[test]
    fn missing_storage_always_chimes() {
        assert!(claim_done_chime(&ids(&["s"]), 0.0, 10.0, None));
    }

    #[test]
    fn claims_only_unclaimed_completions() {
        let mut storage = MemoryStorage::default();
        assert!(claim_done_chime(&ids(&["s1"]), 900.0, 2_000.0, Some(&mut storage)));
        assert!(!claim_done_chime(&ids(&["s1"]), 900.0, 2_100.0, Some(&mut storage)));
        // A completion whose `since` is after the recorded chime is new.
        assert!(claim_done_chime(&ids(&["s1"]), 2_050.0, 2_200.0, Some(&mut storage)));
    }

    #[test]
    fn one_unclaimed_id_chimes_for_the_batch_and_records_all() {
        let mut storage = MemoryStorage::default();
        assert!(claim_done_chime(&ids(&["s1", "s2"]), 0.0, 100.0, Some(&mut storage)));
        let record = parse_chime_record(&storage.values[DONE_CHIME_STORAGE_KEY]);
        assert_eq!(record.get("s1"), Some(&100.0));
        assert_eq!(record.get("s2"), Some(&100.0));
        assert!(!claim_done_chime(&ids(&["s1", "s2"]), 1.0, 200.0, Some(&mut storage)));
    }

    #[test]
    fn old_claims_expire_and_recent_ones_stay() {
        let mut storage = MemoryStorage::default();
        storage.values.insert(
            DONE_CHIME_STORAGE_KEY.to_string(),
            format!("{{\"old\":0,\"recent\":{}}}", DONE_CHIME_RECORD_MS as f64 + 10.0),
        );
        assert!(claim_done_chime(&ids(&["new"]), 0.0, DONE_CHIME_RECORD_MS as f64 + 20.0, Some(&mut storage)));
        let record = parse_chime_record(&storage.values[DONE_CHIME_STORAGE_KEY]);
        assert!(!record.contains_key("old"));
        assert!(record.contains_key("recent"));
        assert!(record.contains_key("new"));
    }

    #[test]
    fn record_is_capped_to_two_hundred_entries() {
        let mut storage = MemoryStorage::default();
        let mut record = DoneChimeRecord::new();
        for index in 0..DONE_CHIME_RECORD_MAX + 20 {
            record.insert(format!("s{index}"), index as f64);
        }
        storage.values.insert(DONE_CHIME_STORAGE_KEY.to_string(), serialize_record(&record));
        assert!(claim_done_chime(&ids(&["fresh"]), 0.0, 1_000.0, Some(&mut storage)));
        let record = parse_chime_record(&storage.values[DONE_CHIME_STORAGE_KEY]);
        assert_eq!(record.len(), DONE_CHIME_RECORD_MAX);
        assert!(record.contains_key("fresh"));
    }
}
