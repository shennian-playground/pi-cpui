//! Translated from pi-web lib/unread-markers.ts, function by function: the
//! sidebar's unread markers (#1559). Each browser sets its own; what is shared
//! is a read: when someone actually looking at a page (`lib/user-attention.ts`)
//! has seen a session, the server stamps `readAt` for it in the ui state, and
//! every browser drops the markers it set before then. Both times are the
//! server's clock (`serverNow`), never this machine's.
//! `UNREAD_SESSIONS_STORAGE_KEY = "pi-web:unread-session-ids"`,
//! `UnreadMarks` = session id → when the marker was set (server epoch ms);
//! `isTime(value)` — a finite number `>= 0`;
//! `parseUnreadMarks(raw)` — no value → empty; an unparsable value → empty; an
//! array → each string id with markedAt 0 (the id list older builds wrote
//! reads with markedAt 0, so any read clears it); an object → each entry whose
//! value is a time; `serializeUnreadMarks(marks)` — null when empty ("the key
//! is removed"), else `JSON.stringify` of the object;
//! `sameMarksOr(previous, next)` — `previous` itself when the size and every
//! entry agree ("an adoption must not re-render, or write back"), else `next`;
//! `applyUnreadMarksStorageEvent(event, setUnreadMarks)` — another key's write
//! changes nothing (`event.key !== null && event.key !== KEY`); else replaces
//! through `sameMarksOr`; `isMarkRead(markedAt, readAt)` — `readAt !==
//! undefined && readAt >= markedAt`; `withoutReadMarks(marks, readAt)` —
//! `marks` itself when no `readAt` or empty, else a copy without the marks a
//! read covers (only own keys of `readAt` count); `unreadIdsOf(marks, readAt)`
//! — the keys of the remaining marks; `manualMarkTime(serverNow, readAt)` —
//! `serverNow`, but at least `readAt + 1` (a later read still clears it);
//! `needsRead({readAt, modifiedMs, marked, pending})` — true when marked,
//! pending, or never read; else `modifiedMs !== undefined && modifiedMs >
//! readAt`; and `createServerClock(clientNow)` — `offset` starts at 0; `note(
//! serverNow, sentAt, receivedAt)` ignores non-times or non-finite stamps and
//! sets `offset = serverNow - (sentAt + receivedAt) / 2`; `toServer(clientMs)`
//! is `clientMs + offset` (before any poll the two clocks are taken as one).
//!
//! TODO(untranslated): `localStorage` and the `storage` event — the browser;
//! every rule, the JSON shapes and the clock arithmetic are here.

pub const MODULE: &str = "lib/unread-markers.ts";

/// The storage key the markers live under.
pub const UNREAD_SESSIONS_STORAGE_KEY: &str = "pi-web:unread-session-ids";

/// Session id → when the marker was set, in server epoch ms.
pub type UnreadMarks = std::collections::HashMap<String, f64>;

/// `isTime(value)`: a finite number `>= 0`.
pub fn is_time(value: f64) -> bool {
    value.is_finite() && value >= 0.0
}

/// `parseUnreadMarks(raw)`: the stored markers.
pub fn parse_unread_marks(raw: Option<&str>) -> UnreadMarks {
    let mut marks = UnreadMarks::new();
    let Some(raw) = raw else {
        return marks;
    };
    if raw.is_empty() {
        return marks;
    }
    match parse_json_value(raw) {
        Some(JsonValue::Array(items)) => {
            for item in items {
                if let JsonValue::String(id) = item {
                    marks.insert(id, 0.0);
                }
            }
        }
        Some(JsonValue::Object(entries)) => {
            for (id, at) in entries {
                if let JsonValue::Number(at) = at {
                    if is_time(at) {
                        marks.insert(id, at);
                    }
                }
            }
        }
        _ => {}
    }
    marks
}

/// A tiny JSON value model for the marker storage.
#[derive(Debug, Clone, PartialEq)]
enum JsonValue {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<JsonValue>),
    Object(Vec<(String, JsonValue)>),
    Other,
}

fn parse_json_value(text: &str) -> Option<JsonValue> {
    let trimmed = text.trim();
    let bytes = trimmed.as_bytes();
    match bytes.first()? {
        b'{' => {
            let entries = parse_object(trimmed)?;
            Some(JsonValue::Object(entries))
        }
        b'[' => {
            let inner = trimmed.strip_prefix('[')?.strip_suffix(']')?;
            let mut items = Vec::new();
            let mut index = 0usize;
            let inner_bytes = inner.as_bytes();
            loop {
                while index < inner_bytes.len()
                    && (inner_bytes[index].is_ascii_whitespace() || inner_bytes[index] == b',')
                {
                    index += 1;
                }
                if index >= inner_bytes.len() {
                    break;
                }
                let (value, next) = parse_value_at(inner, index)?;
                items.push(value);
                index = next;
            }
            Some(JsonValue::Array(items))
        }
        _ => None,
    }
}

fn parse_value_at(text: &str, start: usize) -> Option<(JsonValue, usize)> {
    let bytes = text.as_bytes();
    match bytes.get(start)? {
        b'"' => {
            let (value, next) = parse_json_string(text, start)?;
            Some((JsonValue::String(value), next))
        }
        b'{' => {
            let end = matching_end(text, start, b'{', b'}')?;
            let entries = parse_object(&text[start..=end])?;
            Some((JsonValue::Object(entries), end + 1))
        }
        b'[' => {
            let end = matching_end(text, start, b'[', b']')?;
            let inner = &text[start + 1..end];
            let mut items = Vec::new();
            let mut index = 0usize;
            loop {
                while index < inner.len()
                    && (inner.as_bytes()[index].is_ascii_whitespace()
                        || inner.as_bytes()[index] == b',')
                {
                    index += 1;
                }
                if index >= inner.len() {
                    break;
                }
                let (value, next) = parse_value_at(inner, index)?;
                items.push(value);
                index = next;
            }
            Some((JsonValue::Array(items), end + 1))
        }
        _ => {
            // A number, boolean or null: read up to the next delimiter.
            let mut end = start;
            while end < bytes.len() && !matches!(bytes[end], b',' | b'}' | b']') {
                end += 1;
            }
            let token = text[start..end].trim();
            let value = if let Ok(number) = token.parse::<f64>() {
                JsonValue::Number(number)
            } else if token == "true" || token == "false" {
                JsonValue::Bool(token == "true")
            } else if token == "null" {
                JsonValue::Null
            } else {
                JsonValue::Other
            };
            Some((value, end))
        }
    }
}

fn matching_end(text: &str, start: usize, open: u8, close: u8) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut depth = 0usize;
    let mut index = start;
    while index < bytes.len() {
        match bytes[index] {
            b'"' => {
                let (_, next) = parse_json_string(text, index)?;
                index = next;
                continue;
            }
            byte if byte == open => depth += 1,
            byte if byte == close => {
                depth -= 1;
                if depth == 0 {
                    return Some(index);
                }
            }
            _ => {}
        }
        index += 1;
    }
    None
}

fn parse_object(text: &str) -> Option<Vec<(String, JsonValue)>> {
    let inner = text.trim().strip_prefix('{')?.strip_suffix('}')?;
    let mut entries = Vec::new();
    let mut index = 0usize;
    let bytes = inner.as_bytes();
    loop {
        while index < bytes.len() && (bytes[index].is_ascii_whitespace() || bytes[index] == b',') {
            index += 1;
        }
        if index >= bytes.len() {
            break;
        }
        let (key, next) = parse_json_string(inner, index)?;
        index = next;
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        if bytes.get(index) != Some(&b':') {
            return None;
        }
        index += 1;
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        let (value, next) = parse_value_at(inner, index)?;
        entries.push((key, value));
        index = next;
    }
    Some(entries)
}

fn parse_json_string(text: &str, start: usize) -> Option<(String, usize)> {
    let bytes = text.as_bytes();
    if bytes.get(start) != Some(&b'"') {
        return None;
    }
    let mut out = String::new();
    let mut index = start + 1;
    while index < bytes.len() {
        match bytes[index] {
            b'"' => return Some((out, index + 1)),
            b'\\' => {
                index += 1;
                let escape = *bytes.get(index)?;
                match escape {
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'u' => {
                        let hex = text.get(index + 1..index + 5)?;
                        let code = u32::from_str_radix(hex, 16).ok()?;
                        out.push(char::from_u32(code)?);
                        index += 5;
                        continue;
                    }
                    other => out.push(other as char),
                }
                index += 1;
            }
            byte => {
                let len = if byte < 0x80 {
                    1
                } else if byte & 0xe0 == 0xc0 {
                    2
                } else if byte & 0xf0 == 0xe0 {
                    3
                } else {
                    4
                };
                out.push_str(text.get(index..index + len)?);
                index += len;
            }
        }
    }
    None
}

fn json_escape(value: &str) -> String {
    let mut out = String::new();
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch => out.push(ch),
        }
    }
    out
}

/// `serializeUnreadMarks(marks)`: null when there is nothing to keep.
pub fn serialize_unread_marks(marks: &UnreadMarks) -> Option<String> {
    if marks.is_empty() {
        return None;
    }
    let entries: Vec<String> = marks
        .iter()
        .map(|(id, at)| {
            let number = if at.fract() == 0.0 {
                format!("{}", *at as i64)
            } else {
                format!("{at}")
            };
            format!("\"{}\":{number}", json_escape(id))
        })
        .collect();
    Some(format!("{{{}}}", entries.join(",")))
}

/// `sameMarksOr(previous, next)`: `previous` itself while `next` holds the
/// same markers, else `next`.
pub fn same_marks_or(previous: UnreadMarks, next: UnreadMarks) -> UnreadMarks {
    if previous.len() != next.len() {
        return next;
    }
    for (id, at) in &next {
        if previous.get(id) != Some(at) {
            return next;
        }
    }
    previous
}

/// The storage event fields the handler reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageEventLike {
    /// `None` is `event.key === null` (a cleared storage).
    pub key: Option<String>,
    pub new_value: Option<String>,
}

/// `applyUnreadMarksStorageEvent(event, setUnreadMarks)`: another tab's write
/// of this key replaces the set; another key changes nothing.
pub fn apply_unread_marks_storage_event(
    event: &StorageEventLike,
    previous: UnreadMarks,
) -> Option<UnreadMarks> {
    if let Some(key) = &event.key {
        if key != UNREAD_SESSIONS_STORAGE_KEY {
            return None;
        }
    }
    let next = parse_unread_marks(event.new_value.as_deref());
    Some(same_marks_or(previous, next))
}

/// `isMarkRead(markedAt, readAt)`: someone saw the session at or after the
/// marker was set.
pub fn is_mark_read(marked_at: f64, read_at: Option<f64>) -> bool {
    match read_at {
        Some(read_at) => read_at >= marked_at,
        None => false,
    }
}

/// `withoutReadMarks(marks, readAt)`: the markers no read covers; `marks`
/// itself when every one stays.
pub fn without_read_marks(
    marks: &UnreadMarks,
    read_at: Option<&std::collections::HashMap<String, f64>>,
) -> UnreadMarks {
    let Some(read_at) = read_at else {
        return marks.clone();
    };
    if marks.is_empty() {
        return marks.clone();
    }
    let mut next: Option<UnreadMarks> = None;
    for (id, at) in marks {
        if !is_mark_read(*at, read_at.get(id).copied()) {
            continue;
        }
        let copy = next.get_or_insert_with(|| marks.clone());
        copy.remove(id);
    }
    next.unwrap_or_else(|| marks.clone())
}

/// `unreadIdsOf(marks, readAt)`: the ids the rows show as unread.
pub fn unread_ids_of(
    marks: &UnreadMarks,
    read_at: Option<&std::collections::HashMap<String, f64>>,
) -> std::collections::HashSet<String> {
    without_read_marks(marks, read_at).into_keys().collect()
}

/// `manualMarkTime(serverNow, readAt)`: now on the server's clock, but after
/// the session's last read.
pub fn manual_mark_time(server_now: f64, read_at: Option<f64>) -> f64 {
    match read_at {
        None => server_now,
        Some(read_at) => server_now.max(read_at + 1.0),
    }
}

/// The fields `needsRead` reads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReadNeed {
    pub read_at: Option<f64>,
    pub modified_ms: Option<f64>,
    pub marked: bool,
    pub pending: bool,
}

/// `needsRead(input)`: whether opening or returning to a session should record
/// a read.
pub fn needs_read(input: ReadNeed) -> bool {
    if input.marked || input.pending || input.read_at.is_none() {
        return true;
    }
    match (input.modified_ms, input.read_at) {
        (Some(modified), Some(read_at)) => modified > read_at,
        _ => false,
    }
}

/// This page's estimate of the server's clock.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ServerClock {
    offset: f64,
}

impl ServerClock {
    pub fn new() -> Self {
        ServerClock { offset: 0.0 }
    }

    /// `note(serverNow, sentAt, receivedAt)`: one poll's answer.
    pub fn note(&mut self, server_now: f64, sent_at: f64, received_at: f64) {
        if !is_time(server_now) || !sent_at.is_finite() || !received_at.is_finite() {
            return;
        }
        self.offset = server_now - (sent_at + received_at) / 2.0;
    }

    /// `toServer(clientMs)`: the client time on the server's clock.
    pub fn to_server(&self, client_ms: f64) -> f64 {
        client_ms + self.offset
    }

    /// The offset itself (a test seam).
    pub fn offset(&self) -> f64 {
        self.offset
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn marks(entries: &[(&str, f64)]) -> UnreadMarks {
        entries
            .iter()
            .map(|(id, at)| ((*id).to_string(), *at))
            .collect()
    }

    #[test]
    fn the_storage_key_matches_source() {
        assert_eq!(UNREAD_SESSIONS_STORAGE_KEY, "pi-web:unread-session-ids");
    }

    #[test]
    fn the_time_check_matches_source() {
        assert!(is_time(0.0));
        assert!(is_time(1.5));
        assert!(!is_time(-1.0));
        assert!(!is_time(f64::NAN));
        assert!(!is_time(f64::INFINITY));
    }

    #[test]
    fn the_parser_reads_objects_and_old_id_lists() {
        // No value or malformed: no markers.
        assert!(parse_unread_marks(None).is_empty());
        assert!(parse_unread_marks(Some("")).is_empty());
        assert!(parse_unread_marks(Some("not json")).is_empty());
        // The current shape: id → markedAt.
        let parsed = parse_unread_marks(Some("{\"a\":100,\"b\":250}"));
        assert_eq!(parsed, marks(&[("a", 100.0), ("b", 250.0)]));
        // A non-time value is dropped.
        let parsed = parse_unread_marks(Some("{\"a\":-5,\"b\":10}"));
        assert_eq!(parsed, marks(&[("b", 10.0)]));
        // The old id list reads with markedAt 0.
        let parsed = parse_unread_marks(Some("[\"a\",\"b\",3]"));
        assert_eq!(parsed, marks(&[("a", 0.0), ("b", 0.0)]));
    }

    #[test]
    fn serializing_an_empty_map_answers_null() {
        assert_eq!(serialize_unread_marks(&UnreadMarks::new()), None);
        let text = serialize_unread_marks(&marks(&[("a", 100.0)])).unwrap();
        assert_eq!(text, "{\"a\":100}");
        // Round-trips.
        assert_eq!(
            parse_unread_marks(Some(&text)),
            marks(&[("a", 100.0)])
        );
    }

    #[test]
    fn same_marks_or_keeps_the_same_map() {
        let previous = marks(&[("a", 1.0)]);
        // Same content: the previous map comes back.
        let next = marks(&[("a", 1.0)]);
        assert_eq!(same_marks_or(previous.clone(), next), previous);
        // A different time or a different size: the next map.
        let changed = marks(&[("a", 2.0)]);
        assert_eq!(same_marks_or(previous.clone(), changed.clone()), changed);
        let bigger = marks(&[("a", 1.0), ("b", 3.0)]);
        assert_eq!(same_marks_or(previous, bigger.clone()), bigger);
    }

    #[test]
    fn the_storage_event_only_adopts_this_key() {
        let previous = marks(&[("a", 1.0)]);
        // Another key: nothing changes.
        let event = StorageEventLike {
            key: Some("other".into()),
            new_value: Some("{\"b\":2}".into()),
        };
        assert_eq!(apply_unread_marks_storage_event(&event, previous.clone()), None);
        // A null key (storage cleared) adopts the new value.
        let event = StorageEventLike {
            key: None,
            new_value: Some("{\"b\":2}".into()),
        };
        assert_eq!(
            apply_unread_marks_storage_event(&event, previous.clone()),
            Some(marks(&[("b", 2.0)]))
        );
        // The same markers: the previous map.
        let event = StorageEventLike {
            key: Some(UNREAD_SESSIONS_STORAGE_KEY.into()),
            new_value: Some("{\"a\":1}".into()),
        };
        assert_eq!(
            apply_unread_marks_storage_event(&event, previous.clone()),
            Some(previous)
        );
    }

    #[test]
    fn a_read_covers_a_mark_at_or_before_it() {
        assert!(is_mark_read(100.0, Some(100.0)));
        assert!(is_mark_read(100.0, Some(150.0)));
        assert!(!is_mark_read(100.0, Some(99.0)));
        assert!(!is_mark_read(100.0, None));
    }

    #[test]
    fn the_unread_set_drops_read_marks() {
        let all = marks(&[("a", 100.0), ("b", 200.0), ("c", 300.0)]);
        let read_at: std::collections::HashMap<String, f64> =
            [("a".to_string(), 100.0), ("b".to_string(), 150.0)]
                .into_iter()
                .collect();
        let remaining = without_read_marks(&all, Some(&read_at));
        assert_eq!(remaining, marks(&[("c", 300.0)]));
        assert_eq!(
            unread_ids_of(&all, Some(&read_at)),
            ["c".to_string()].into_iter().collect()
        );
        // No read times at all: everything stays.
        assert_eq!(without_read_marks(&all, None), all);
        // A read map without an entry does not clear that mark.
        let empty: std::collections::HashMap<String, f64> = Default::default();
        assert_eq!(without_read_marks(&all, Some(&empty)), all);
    }

    #[test]
    fn the_manual_mark_is_after_the_last_read() {
        assert_eq!(manual_mark_time(500.0, None), 500.0);
        // A read older than now: now wins.
        assert_eq!(manual_mark_time(500.0, Some(400.0)), 500.0);
        // A read in the future (clock estimate off): one past it.
        assert_eq!(manual_mark_time(500.0, Some(900.0)), 901.0);
    }

    #[test]
    fn the_read_need_matches_source() {
        // Never read.
        assert!(needs_read(ReadNeed {
            read_at: None,
            modified_ms: None,
            marked: false,
            pending: false,
        }));
        // Marked here.
        assert!(needs_read(ReadNeed {
            read_at: Some(100.0),
            modified_ms: Some(50.0),
            marked: true,
            pending: false,
        }));
        // A run finished here while nobody was looking.
        assert!(needs_read(ReadNeed {
            read_at: Some(100.0),
            modified_ms: Some(50.0),
            marked: false,
            pending: true,
        }));
        // Changed since the last read.
        assert!(needs_read(ReadNeed {
            read_at: Some(100.0),
            modified_ms: Some(150.0),
            marked: false,
            pending: false,
        }));
        // Unchanged since its last read: not written again.
        assert!(!needs_read(ReadNeed {
            read_at: Some(100.0),
            modified_ms: Some(100.0),
            marked: false,
            pending: false,
        }));
        assert!(!needs_read(ReadNeed {
            read_at: Some(100.0),
            modified_ms: None,
            marked: false,
            pending: false,
        }));
    }

    #[test]
    fn the_server_clock_matches_source() {
        let mut clock = ServerClock::new();
        // Before any poll the clocks are taken as one.
        assert_eq!(clock.to_server(1000.0), 1000.0);
        // A poll answered in the middle of the round trip: server says 5000,
        // sent at 1000 and received at 2000 → offset 5000 - 1500 = 3500.
        clock.note(5000.0, 1000.0, 2000.0);
        assert_eq!(clock.offset(), 3500.0);
        assert_eq!(clock.to_server(1000.0), 4500.0);
        // A non-time or non-finite stamp is ignored.
        clock.note(-1.0, 1000.0, 2000.0);
        assert_eq!(clock.offset(), 3500.0);
        clock.note(5000.0, f64::NAN, 2000.0);
        assert_eq!(clock.offset(), 3500.0);
    }
}
