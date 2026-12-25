//! Translated from pi-web lib/session-view-cache.ts, function by function.
//!
//! Bounded in-memory snapshot of one session's rendered view, so switching back to a
//! recently visited session shows history immediately while a background freshness
//! check runs.
//!
//! Constraints (deliberate):
//! - Page-memory only. Never localStorage/IndexedDB/Service Worker, never sent
//!   anywhere. Cleared by a full page reload by design.
//! - LRU: at most `MAX_SESSIONS` sessions and `MAX_TOTAL_BYTES` serialized bytes;
//!   oversize or error snapshots are simply not cached.
//! - Only *settled history* is cached: the confirmed message window, entry ids,
//!   active leaf, pagination cursor, summary tree, and display stats. Never streaming
//!   state, queued messages, run state, or SSE objects.
//!
//! The cache is an instance here (`globalThis.__piSessionViewCache` is the page's one
//! Map) and `Date.now()` is passed in as `now`.

use crate::lib::session_revision::json_escape;
use crate::lib::tool_fields::JsonValue;

/// A JSON string: `json_escape()` escapes, the quotes are this module's.
fn json_string(value: &str) -> String {
    format!("\"{}\"", json_escape(value))
}

/// `MAX_SESSIONS`.
pub const MAX_SESSIONS: usize = 8;
/// `MAX_TOTAL_BYTES`: 32 MB.
pub const MAX_TOTAL_BYTES: usize = 32 * 1024 * 1024;
/// `TTL_MS`: ten minutes.
pub const TTL_MS: f64 = 10.0 * 60_000.0;

/// The model a snapshot shows, `{ provider, modelId }`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SnapshotModel {
    pub provider: String,
    pub model_id: String,
}

/// `SessionViewSnapshot`: what one cached session holds.
#[derive(Clone, Debug, PartialEq)]
pub struct SessionViewSnapshot {
    pub session_id: String,
    /// Opaque server revision the snapshot was validated against.
    pub revision: String,
    pub messages: Vec<JsonValue>,
    pub entry_ids: Vec<String>,
    pub leaf_id: Option<String>,
    /// Oldest entry id currently loaded — the pagination cursor.
    pub oldest_entry_id: Option<String>,
    pub has_more: bool,
    /// Turns before `oldest_entry_id` (the server's `turnsBefore`).
    pub turns_before: i64,
    /// Summary-format branch tree (no bodies) when the server sent one.
    pub summary_tree: Option<JsonValue>,
    /// pi's entry labels, by the id of the entry each marks, when the session has any.
    pub labels: Option<Vec<(String, String)>>,
    pub thinking_level: String,
    pub model: Option<SnapshotModel>,
    pub stats: Option<JsonValue>,
    pub total_active_ms: Option<f64>,
    /// Ids of history pages the user already paged in beyond the first window.
    pub loaded_entry_ids: Vec<String>,
    pub saved_at: f64,
}

fn write_json(value: &JsonValue, out: &mut String) {
    match value {
        JsonValue::Null => out.push_str("null"),
        JsonValue::Bool(value) => out.push_str(if *value { "true" } else { "false" }),
        JsonValue::Number(number) => {
            if number.fract() == 0.0 && number.is_finite() && number.abs() < 1e21 {
                out.push_str(&format!("{}", *number as i64));
            } else {
                out.push_str(&format!("{}", number));
            }
        }
        JsonValue::Text(text) => out.push_str(&json_string(text)),
        JsonValue::Array(items) => {
            out.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                write_json(item, out);
            }
            out.push(']');
        }
        JsonValue::Object(entries) => {
            out.push('{');
            for (index, (key, value)) in entries.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                out.push_str(&json_string(key));
                out.push(':');
                write_json(value, out);
            }
            out.push('}');
        }
    }
}

fn push_string_field(out: &mut String, first: &mut bool, key: &str, value: &str) {
    if !*first {
        out.push(',');
    }
    *first = false;
    out.push_str(&json_string(key));
    out.push(':');
    out.push_str(&json_string(value));
}

fn push_raw_field(out: &mut String, first: &mut bool, key: &str, raw: &str) {
    if !*first {
        out.push(',');
    }
    *first = false;
    out.push_str(&json_string(key));
    out.push(':');
    out.push_str(raw);
}

fn push_string_array(out: &mut String, values: &[String]) {
    out.push('[');
    for (index, value) in values.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        out.push_str(&json_string(value));
    }
    out.push(']');
}

/// `JSON.stringify(snapshot).length`: the snapshot's size as the cache measures it,
/// once, when it is stored (its messages are never mutated in place).
pub fn snapshot_bytes(snapshot: &SessionViewSnapshot) -> usize {
    let mut out = String::new();
    let mut first = true;
    out.push('{');
    push_string_field(&mut out, &mut first, "sessionId", &snapshot.session_id);
    push_string_field(&mut out, &mut first, "revision", &snapshot.revision);
    out.push_str(if first { "" } else { "," });
    first = false;
    out.push_str(&json_string("messages"));
    out.push(':');
    write_json(&JsonValue::Array(snapshot.messages.clone()), &mut out);
    out.push(',');
    out.push_str(&json_string("entryIds"));
    out.push(':');
    push_string_array(&mut out, &snapshot.entry_ids);
    match &snapshot.leaf_id {
        Some(leaf_id) => push_string_field(&mut out, &mut first, "leafId", leaf_id),
        None => push_raw_field(&mut out, &mut first, "leafId", "null"),
    }
    match &snapshot.oldest_entry_id {
        Some(oldest) => push_string_field(&mut out, &mut first, "oldestEntryId", oldest),
        None => push_raw_field(&mut out, &mut first, "oldestEntryId", "null"),
    }
    push_raw_field(
        &mut out,
        &mut first,
        "hasMore",
        if snapshot.has_more { "true" } else { "false" },
    );
    push_raw_field(
        &mut out,
        &mut first,
        "turnsBefore",
        &format!("{}", snapshot.turns_before),
    );
    if let Some(tree) = &snapshot.summary_tree {
        out.push(',');
        out.push_str(&json_string("summaryTree"));
        out.push(':');
        write_json(tree, &mut out);
    }
    if let Some(labels) = &snapshot.labels {
        out.push(',');
        out.push_str(&json_string("labels"));
        out.push('{');
        for (index, (key, value)) in labels.iter().enumerate() {
            if index > 0 {
                out.push(',');
            }
            out.push_str(&json_string(key));
            out.push(':');
            out.push_str(&json_string(value));
        }
        out.push('}');
    }
    push_string_field(
        &mut out,
        &mut first,
        "thinkingLevel",
        &snapshot.thinking_level,
    );
    match &snapshot.model {
        Some(model) => {
            out.push(',');
            out.push_str(&json_string("model"));
            out.push_str(":{");
            out.push_str(&json_string("provider"));
            out.push(':');
            out.push_str(&json_string(&model.provider));
            out.push(',');
            out.push_str(&json_string("modelId"));
            out.push(':');
            out.push_str(&json_string(&model.model_id));
            out.push('}');
        }
        None => push_raw_field(&mut out, &mut first, "model", "null"),
    }
    if let Some(stats) = &snapshot.stats {
        out.push(',');
        out.push_str(&json_string("stats"));
        out.push(':');
        write_json(stats, &mut out);
    }
    if let Some(total_active_ms) = snapshot.total_active_ms {
        push_raw_field(
            &mut out,
            &mut first,
            "totalActiveMs",
            &format!("{}", total_active_ms),
        );
    }
    out.push(',');
    out.push_str(&json_string("loadedEntryIds"));
    out.push(':');
    push_string_array(&mut out, &snapshot.loaded_entry_ids);
    push_raw_field(&mut out, &mut first, "savedAt", &format!("{}", snapshot.saved_at));
    out.push('}');
    // `JSON.stringify(snapshot).length` counts UTF-16 units.
    out.encode_utf16().count()
}

/// One stored snapshot and the size measured when it went in.
#[derive(Clone, Debug, PartialEq)]
struct StoredSnapshot {
    snapshot: SessionViewSnapshot,
    bytes: usize,
}

/// The cache `globalThis.__piSessionViewCache` holds: a `Map`, whose insertion order
/// is the LRU order (a use re-inserts the key).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SessionViewCache {
    entries: Vec<(String, StoredSnapshot)>,
}

impl SessionViewCache {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    fn position(&self, session_id: &str) -> Option<usize> {
        self.entries
            .iter()
            .position(|(id, _)| id == session_id)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn contains(&self, session_id: &str) -> bool {
        self.position(session_id).is_some()
    }

    /// The session ids, in LRU order (the oldest first).
    pub fn session_ids(&self) -> Vec<String> {
        self.entries.iter().map(|(id, _)| id.clone()).collect()
    }

    fn delete(&mut self, session_id: &str) {
        if let Some(position) = self.position(session_id) {
            self.entries.remove(position);
        }
    }

    /// `getSessionViewSnapshot()`: the snapshot, with an LRU touch.
    pub fn get(&mut self, session_id: &str, now: f64) -> Option<&SessionViewSnapshot> {
        let snapshot = self.peek(session_id, now)?.clone();
        self.delete(session_id);
        self.entries.push((
            session_id.to_string(),
            StoredSnapshot {
                bytes: snapshot_bytes(&snapshot),
                snapshot,
            },
        ));
        self.entries.last().map(|(_, stored)| &stored.snapshot)
    }

    /// `peekSessionViewSnapshot()`: the cached snapshot without counting as a use (a
    /// prefetch's check). A snapshot past the TTL is dropped.
    pub fn peek(&mut self, session_id: &str, now: f64) -> Option<&SessionViewSnapshot> {
        let position = self.position(session_id)?;
        if now - self.entries[position].1.snapshot.saved_at > TTL_MS {
            self.entries.remove(position);
            return None;
        }
        self.entries.get(position).map(|(_, stored)| &stored.snapshot)
    }

    /// `evictToFit()`: at most `MAX_SESSIONS` sessions, then at most
    /// `MAX_TOTAL_BYTES` bytes, the oldest first.
    fn evict_to_fit(&mut self) {
        while self.entries.len() > MAX_SESSIONS {
            self.entries.remove(0);
        }
        let mut total: usize = self
            .entries
            .iter()
            .map(|(_, stored)| stored.bytes)
            .sum();
        while total > MAX_TOTAL_BYTES && !self.entries.is_empty() {
            let (_, removed) = self.entries.remove(0);
            total -= removed.bytes;
        }
    }

    /// `setSessionViewSnapshot()`: `false` when the snapshot was refused (no id or
    /// revision, or oversize).
    pub fn set(&mut self, mut snapshot: SessionViewSnapshot, now: f64) -> bool {
        if snapshot.session_id.is_empty() || snapshot.revision.is_empty() {
            return false;
        }
        self.delete(&snapshot.session_id);
        snapshot.saved_at = now;
        let bytes = snapshot_bytes(&snapshot);
        if bytes > MAX_TOTAL_BYTES {
            return false;
        }
        let session_id = snapshot.session_id.clone();
        self.entries.push((
            session_id.clone(),
            StoredSnapshot { snapshot, bytes },
        ));
        self.evict_to_fit();
        self.contains(&session_id)
    }

    /// `deleteSessionViewSnapshot()`.
    pub fn delete_session(&mut self, session_id: &str) {
        self.delete(session_id);
    }

    /// `clearSessionViewCache()`.
    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

/// `snapshotCoversLoadedEntries()`: true when a cached window still covers every
/// entry the UI has loaded.
pub fn snapshot_covers_loaded_entries(
    snapshot: &SessionViewSnapshot,
    loaded_entry_ids: &[String],
) -> bool {
    if loaded_entry_ids.is_empty() {
        return true;
    }
    loaded_entry_ids.iter().all(|id| {
        snapshot.entry_ids.contains(id) || snapshot.loaded_entry_ids.contains(id)
    })
}

// TODO(untranslated): `globalThis.__piSessionViewCache` and
// `resetSessionViewCacheForTests()` — the module-level Map is the page's; here the
// page owns a `SessionViewCache`, and dropping it is the reset.

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot(session_id: &str) -> SessionViewSnapshot {
        SessionViewSnapshot {
            session_id: session_id.to_string(),
            revision: "rev-1".to_string(),
            messages: Vec::new(),
            entry_ids: Vec::new(),
            leaf_id: None,
            oldest_entry_id: None,
            has_more: false,
            turns_before: 0,
            summary_tree: None,
            labels: None,
            thinking_level: "medium".to_string(),
            model: None,
            stats: None,
            total_active_ms: None,
            loaded_entry_ids: Vec::new(),
            saved_at: 0.0,
        }
    }

    #[test]
    fn a_snapshot_is_stored_with_its_size_and_read_back() {
        let mut cache = SessionViewCache::new();
        assert!(cache.set(snapshot("s1"), 1_000.0));
        assert!(cache.contains("s1"));
        let read = cache.peek("s1", 1_000.0).unwrap();
        assert_eq!(read.revision, "rev-1");
        assert_eq!(read.saved_at, 1_000.0);
        assert_eq!(cache.len(), 1);
        // No id or no revision: refused.
        assert!(!cache.set(snapshot(""), 1_000.0));
        let mut no_revision = snapshot("s2");
        no_revision.revision = String::new();
        assert!(!cache.set(no_revision, 1_000.0));
        assert!(!cache.contains("s2"));
    }

    #[test]
    fn a_snapshot_past_its_ttl_is_dropped() {
        let mut cache = SessionViewCache::new();
        cache.set(snapshot("s1"), 0.0);
        assert!(cache.peek("s1", TTL_MS).is_some());
        assert!(cache.peek("s1", TTL_MS + 1.0).is_none());
        assert!(!cache.contains("s1"));
        assert_eq!(TTL_MS, 600_000.0);
    }

    #[test]
    fn a_read_makes_the_snapshot_the_newest() {
        let mut cache = SessionViewCache::new();
        cache.set(snapshot("s1"), 1.0);
        cache.set(snapshot("s2"), 2.0);
        assert_eq!(cache.session_ids(), vec!["s1", "s2"]);
        cache.get("s1", 2.0);
        assert_eq!(cache.session_ids(), vec!["s2", "s1"]);
        // A peek is not a use.
        cache.peek("s2", 2.0);
        assert_eq!(cache.session_ids(), vec!["s2", "s1"]);
    }

    #[test]
    fn the_oldest_snapshots_are_evicted_first() {
        let mut cache = SessionViewCache::new();
        for index in 0..MAX_SESSIONS + 2 {
            cache.set(snapshot(&format!("s{}", index)), index as f64);
        }
        assert_eq!(cache.len(), MAX_SESSIONS);
        assert_eq!(cache.session_ids()[0], "s2");
        assert!(!cache.contains("s0"));
    }

    #[test]
    fn an_oversize_snapshot_is_refused() {
        let mut cache = SessionViewCache::new();
        let mut huge = snapshot("huge");
        huge.summary_tree = Some(JsonValue::Text("x".repeat(MAX_TOTAL_BYTES)));
        assert!(!cache.set(huge, 1.0));
        assert!(!cache.contains("huge"));
    }

    #[test]
    fn deleting_and_clearing_forget_snapshots() {
        let mut cache = SessionViewCache::new();
        cache.set(snapshot("s1"), 1.0);
        cache.set(snapshot("s2"), 2.0);
        cache.delete_session("s1");
        assert_eq!(cache.session_ids(), vec!["s2"]);
        cache.clear();
        assert!(cache.is_empty());
    }

    #[test]
    fn a_cached_window_covers_the_entries_it_holds() {
        let mut snapshot = snapshot("s1");
        snapshot.entry_ids = vec!["e1".to_string(), "e2".to_string()];
        snapshot.loaded_entry_ids = vec!["e0".to_string()];
        assert!(snapshot_covers_loaded_entries(&snapshot, &[]));
        assert!(snapshot_covers_loaded_entries(
            &snapshot,
            &["e1".to_string(), "e0".to_string()]
        ));
        assert!(!snapshot_covers_loaded_entries(&snapshot, &["e9".to_string()]));
    }

    #[test]
    fn the_size_is_the_json_the_source_measures() {
        let mut snapshot = snapshot("s1");
        snapshot.leaf_id = Some("e2".to_string());
        snapshot.has_more = true;
        snapshot.turns_before = 3;
        snapshot.model = Some(SnapshotModel {
            provider: "anthropic".to_string(),
            model_id: "claude".to_string(),
        });
        snapshot.messages = vec![JsonValue::Object(vec![(
            "role".to_string(),
            JsonValue::Text("user".to_string()),
        )])];
        let json = "{\"sessionId\":\"s1\",\"revision\":\"rev-1\",\"messages\":[{\"role\":\"user\"}],\"entryIds\":[],\"leafId\":\"e2\",\"oldestEntryId\":null,\"hasMore\":true,\"turnsBefore\":3,\"thinkingLevel\":\"medium\",\"model\":{\"provider\":\"anthropic\",\"modelId\":\"claude\"},\"loadedEntryIds\":[],\"savedAt\":0}";
        assert_eq!(snapshot_bytes(&snapshot), json.chars().count());
    }
}

#[cfg(test)]
mod session_view_cache_depth_tests {
    use super::*;

    fn snapshot(id: &str, at: f64) -> SessionViewSnapshot {
        SessionViewSnapshot {
            session_id: id.into(),
            revision: "r".into(),
            messages: Vec::new(),
            entry_ids: Vec::new(),
            leaf_id: None,
            oldest_entry_id: None,
            has_more: false,
            turns_before: 0,
            summary_tree: None,
            labels: None,
            thinking_level: "medium".into(),
            model: None,
            stats: None,
            total_active_ms: None,
            loaded_entry_ids: Vec::new(),
            saved_at: at,
        }
    }

    #[test]
    fn an_empty_id_or_revision_is_refused_and_deletes_nothing() {
        let mut cache = SessionViewCache::new();
        assert!(!cache.set(snapshot("", 0.0), 1.0));
        assert!(!cache.set(snapshot("s", 0.0).with_revision(""), 1.0));
        assert!(cache.is_empty());
    }

    impl SessionViewSnapshot {
        fn with_revision(mut self, revision: &str) -> Self {
            self.revision = revision.into();
            self
        }
    }

    #[test]
    fn the_ttl_expires_strictly_after_ten_minutes() {
        let mut cache = SessionViewCache::new();
        assert!(cache.set(snapshot("s", 0.0), 100.0));
        assert!(cache.peek("s", 100.0 + TTL_MS).is_some());
        assert!(cache.peek("s", 100.0 + TTL_MS + 1.0).is_none());
        assert!(!cache.contains("s"));
    }

    #[test]
    fn a_get_touches_the_lru_order_and_a_peek_does_not() {
        let mut cache = SessionViewCache::new();
        for id in ["a", "b", "c"] {
            assert!(cache.set(snapshot(id, 0.0), 1.0));
        }
        cache.peek("a", 2.0);
        assert_eq!(cache.session_ids(), vec!["a", "b", "c"]);
        cache.get("a", 2.0);
        assert_eq!(cache.session_ids(), vec!["b", "c", "a"]);
        cache.delete_session("a");
        assert!(!cache.contains("a"));
        cache.clear();
        assert!(cache.is_empty());
    }

    #[test]
    fn more_than_eight_sessions_evicts_the_oldest() {
        let mut cache = SessionViewCache::new();
        for index in 0..10 {
            assert!(cache.set(snapshot(&format!("s{index}"), 0.0), 1.0));
        }
        assert_eq!(cache.len(), MAX_SESSIONS);
        assert!(!cache.contains("s0"));
        assert!(!cache.contains("s1"));
        assert!(cache.contains("s9"));
        assert_eq!(MAX_SESSIONS, 8);
        assert_eq!(MAX_TOTAL_BYTES, 32 * 1024 * 1024);
        assert_eq!(TTL_MS, 600_000.0);
    }

    #[test]
    fn the_size_counts_utf16_units_of_text() {
        let mut item = snapshot("s", 0.0);
        item.thinking_level = "😀".into();
        let with_emoji = snapshot_bytes(&item);
        item.thinking_level = "aa".into();
        assert_eq!(with_emoji, snapshot_bytes(&item));
    }

    #[test]
    fn a_window_covers_loaded_ids_from_either_list() {
        let mut item = snapshot("s", 0.0);
        item.entry_ids = vec!["a".into()];
        item.loaded_entry_ids = vec!["b".into()];
        assert!(snapshot_covers_loaded_entries(&item, &[]));
        assert!(snapshot_covers_loaded_entries(&item, &["a".into()]));
        assert!(snapshot_covers_loaded_entries(&item, &["a".into(), "b".into()]));
        assert!(!snapshot_covers_loaded_entries(&item, &["c".into()]));
    }
}
