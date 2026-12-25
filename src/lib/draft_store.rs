//! Translated from pi-web lib/draft-store.ts.
//!
//! A session's draft text outlives a reload. Memory is the source of truth
//! while the page lives; localStorage is a write-through copy, read once per
//! key. Images are never stored; one storage key per draft.
//!
//! TODO(untranslated): scheduleStoredDraft's `setTimeout`/`pagehide`/
//! `visibilitychange` flush triggers and `getBrowserStorage` are browser host
//! APIs. This store exposes `flush(now)`; the host schedules it.

use std::collections::{HashMap, HashSet};

use crate::lib::image_attachments::{is_base64_image_within_limits, MAX_ATTACHED_IMAGES};
use crate::lib::session_reference_target::{SessionReferenceTarget, MAX_SESSION_REFERENCES};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatDraftImage {
    pub data: String,
    pub mime_type: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChatDraft {
    pub value: String,
    pub images: Vec<ChatDraftImage>,
    /// Quoted sessions, kept in memory only, like the images.
    pub references: Option<Vec<SessionReferenceTarget>>,
}

pub const PARKED_NEW_SESSION_PREFIX: &str = "parked-new:";
pub const NEW_SESSION_PREFIX: &str = "new:";
pub const STORAGE_PREFIX: &str = "pi-web:draft:";
/// Stored drafts kept, the most recently written first.
pub const MAX_STORED_DRAFTS: usize = 50;
/// Longer text stays in memory only, and its older stored copy is removed.
pub const MAX_STORED_DRAFT_LENGTH: usize = 20_000;
pub const STORE_INTERVAL_MS: u64 = 300;

pub trait DraftStorage {
    fn length(&self) -> usize;
    fn key(&self, index: usize) -> Option<String>;
    fn get_item(&self, key: &str) -> Option<String>;
    fn set_item(&mut self, key: &str, value: &str);
    fn remove_item(&mut self, key: &str);
}

/// `parkedNewSessionDraftKey(cwd)`.
pub fn parked_new_session_draft_key(cwd: &str) -> String {
    format!("{PARKED_NEW_SESSION_PREFIX}{cwd}")
}

/// `isStoredDraftKey`: a fresh composer's per-composer id is never reloaded.
pub fn is_stored_draft_key(key: &str) -> bool {
    !key.starts_with(NEW_SESSION_PREFIX) && !key.starts_with(PARKED_NEW_SESSION_PREFIX)
}

fn json_string(value: &str) -> String {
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
                match *bytes.get(index)? {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        let hex = text.get(index + 1..index + 5)?;
                        out.push(char::from_u32(u32::from_str_radix(hex, 16).ok()?)?);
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

/// The `{ text, at }` payload written by `writeStoredDraft`.
#[derive(Clone, Debug, PartialEq)]
pub struct StoredDraftPayload {
    pub text: String,
    pub at: f64,
}

/// Parse the written JSON. `None` for a malformed/foreign value.
pub fn parse_stored_draft(raw: &str) -> Option<StoredDraftPayload> {
    let trimmed = raw.trim();
    if !trimmed.starts_with('{') || !trimmed.ends_with('}') {
        return None;
    }
    let inner = &trimmed[1..trimmed.len() - 1];
    let bytes = inner.as_bytes();
    let mut text: Option<String> = None;
    let mut at: Option<f64> = None;
    let mut cursor = 0usize;
    while cursor < bytes.len() {
        while cursor < bytes.len() && matches!(bytes[cursor], b' ' | b'\t' | b'\n' | b'\r' | b',') {
            cursor += 1;
        }
        if cursor >= bytes.len() {
            break;
        }
        if bytes[cursor] != b'"' {
            return None;
        }
        let (key, next) = parse_json_string(inner, cursor)?;
        cursor = next;
        while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
            cursor += 1;
        }
        if bytes.get(cursor) != Some(&b':') {
            return None;
        }
        cursor += 1;
        while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
            cursor += 1;
        }
        if bytes.get(cursor) == Some(&b'"') {
            let (value, next) = parse_json_string(inner, cursor)?;
            if key == "text" {
                text = Some(value);
            }
            cursor = next;
        } else {
            let start = cursor;
            while cursor < bytes.len() && !matches!(bytes[cursor], b',' | b'}' | b' ' | b'\t' | b'\n' | b'\r') {
                cursor += 1;
            }
            if key == "at" {
                at = inner[start..cursor].parse().ok();
            }
        }
        while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
            cursor += 1;
        }
    }
    Some(StoredDraftPayload { text: text?, at: at.unwrap_or(0.0) })
}

/// The release handle `holdStoredDraft` returns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredDraftHold {
    pub key: String,
}

pub struct DraftStore {
    drafts: HashMap<String, ChatDraft>,
    /// Keys whose stored copy this page has read or replaced.
    seeded_keys: HashSet<String>,
    pending_stores: HashSet<String>,
    /// Keys kept out of storage, with how many holds each has.
    store_holds: HashMap<String, usize>,
    storage: Option<Box<dyn DraftStorage>>,
}

impl DraftStore {
    pub fn new(storage: Option<Box<dyn DraftStorage>>) -> Self {
        Self {
            drafts: HashMap::new(),
            seeded_keys: HashSet::new(),
            pending_stores: HashSet::new(),
            store_holds: HashMap::new(),
            storage,
        }
    }

    fn read_stored_draft(&mut self, key: &str) -> Option<ChatDraft> {
        if self.seeded_keys.contains(key) || !is_stored_draft_key(key) {
            return None;
        }
        self.seeded_keys.insert(key.to_string());
        let storage = self.storage.as_ref()?;
        let raw = storage.get_item(&format!("{STORAGE_PREFIX}{key}"))?;
        let payload = parse_stored_draft(&raw)?;
        // `text.length` counts UTF-16 units.
        if payload.text.is_empty() || payload.text.encode_utf16().count() > MAX_STORED_DRAFT_LENGTH {
            return None;
        }
        let draft = ChatDraft { value: payload.text, images: Vec::new(), references: None };
        self.drafts.insert(key.to_string(), draft.clone());
        Some(draft)
    }

    fn stored_draft_time(storage: &dyn DraftStorage, storage_key: &str) -> f64 {
        storage
            .get_item(storage_key)
            .and_then(|raw| parse_stored_draft(&raw))
            .map(|payload| payload.at)
            .filter(|at| at.is_finite())
            .unwrap_or(0.0)
    }

    fn stored_draft_keys(storage: &dyn DraftStorage) -> Vec<String> {
        let mut keys = Vec::new();
        for index in 0..storage.length() {
            if let Some(key) = storage.key(index) {
                if key.starts_with(STORAGE_PREFIX) {
                    keys.push(key);
                }
            }
        }
        keys
    }

    fn evict_old_stored_drafts(storage: &mut dyn DraftStorage) {
        let keys = Self::stored_draft_keys(storage);
        if keys.len() <= MAX_STORED_DRAFTS {
            return;
        }
        let mut timed: Vec<(String, f64)> = keys
            .into_iter()
            .map(|key| {
                let at = Self::stored_draft_time(storage, &key);
                (key, at)
            })
            .collect();
        timed.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        for (key, _) in timed.into_iter().skip(MAX_STORED_DRAFTS) {
            storage.remove_item(&key);
        }
    }

    fn write_stored_draft(&mut self, key: &str, now: f64) {
        let Some(mut storage) = self.storage.take() else {
            return;
        };
        let storage_key = format!("{STORAGE_PREFIX}{key}");
        let text = self.drafts.get(key).map(|draft| draft.value.clone()).unwrap_or_default();
        if text.is_empty() || text.encode_utf16().count() > MAX_STORED_DRAFT_LENGTH {
            storage.remove_item(&storage_key);
            self.storage = Some(storage);
            return;
        }
        let added = storage.get_item(&storage_key).is_none();
        let at = if now.fract() == 0.0 { format!("{}", now as i64) } else { format!("{now}") };
        storage.set_item(&storage_key, &format!("{{\"text\":{},\"at\":{at}}}", json_string(&text)));
        if added {
            Self::evict_old_stored_drafts(storage.as_mut());
        }
        self.storage = Some(storage);
    }

    /// `flushStoredDrafts`: write the drafts changed since the last write.
    pub fn flush(&mut self, now: f64) {
        let keys: Vec<String> = self.pending_stores.drain().collect();
        for key in keys {
            self.write_stored_draft(&key, now);
        }
    }

    fn schedule_stored_draft(&mut self, key: &str) {
        if !is_stored_draft_key(key) || self.store_holds.contains_key(key) || self.storage.is_none() {
            return;
        }
        self.pending_stores.insert(key.to_string());
    }

    /// `removeStoredDraft`: written at once so a reload after a send does not
    /// bring the text back.
    fn remove_stored_draft(&mut self, key: &str) {
        self.pending_stores.remove(key);
        if !is_stored_draft_key(key) {
            return;
        }
        if let Some(storage) = self.storage.as_mut() {
            storage.remove_item(&format!("{STORAGE_PREFIX}{key}"));
        }
    }

    /// `holdStoredDraft`: keep a key's draft out of storage until released.
    pub fn hold_stored_draft(&mut self, key: &str) -> StoredDraftHold {
        *self.store_holds.entry(key.to_string()).or_insert(0) += 1;
        self.remove_stored_draft(key);
        StoredDraftHold { key: key.to_string() }
    }

    /// Run the release returned with a hold; only the last hold stores again.
    pub fn release_stored_draft(&mut self, hold: StoredDraftHold) {
        let holds = self.store_holds.get(&hold.key).copied().unwrap_or(1).saturating_sub(1);
        if holds > 0 {
            self.store_holds.insert(hold.key, holds);
            return;
        }
        self.store_holds.remove(&hold.key);
        if self.drafts.get(&hold.key).map(|draft| !draft.value.is_empty()).unwrap_or(false) {
            self.schedule_stored_draft(&hold.key);
        }
    }

    /// `clearStoredDrafts`: remove every stored draft; memory drafts stay.
    pub fn clear_stored_drafts(&mut self) {
        self.pending_stores.clear();
        if let Some(storage) = self.storage.as_mut() {
            for key in Self::stored_draft_keys(storage.as_ref()) {
                storage.remove_item(&key);
            }
        }
    }

    pub fn get_draft(&mut self, key: &str) -> Option<ChatDraft> {
        let draft = match self.drafts.get(key).cloned() {
            Some(draft) => Some(draft),
            None => self.read_stored_draft(key),
        };
        draft.map(|draft| clone_draft(&draft))
    }

    pub fn set_draft(&mut self, key: &str, draft: ChatDraft) {
        if is_empty_draft(&draft) {
            self.clear_draft(key);
            return;
        }
        self.seeded_keys.insert(key.to_string());
        let previous_value = self.drafts.get(key).map(|draft| draft.value.clone());
        self.drafts.insert(key.to_string(), clone_draft(&draft));
        if draft.value.is_empty() {
            self.remove_stored_draft(key);
        } else if previous_value.as_deref() != Some(draft.value.as_str()) {
            self.schedule_stored_draft(key);
        }
    }

    pub fn clear_draft(&mut self, key: &str) {
        self.seeded_keys.insert(key.to_string());
        self.drafts.remove(key);
        self.remove_stored_draft(key);
    }

    pub fn pending_stores(&self) -> &HashSet<String> {
        &self.pending_stores
    }
}

fn clone_draft(draft: &ChatDraft) -> ChatDraft {
    ChatDraft {
        value: draft.value.clone(),
        images: draft.images.clone(),
        references: draft.references.as_ref().map(|references| references.clone()),
    }
}

fn is_empty_draft(draft: &ChatDraft) -> bool {
    draft.value.is_empty()
        && draft.images.is_empty()
        && draft.references.as_ref().map(Vec::is_empty).unwrap_or(true)
}

/// `mergeRestoredSubmissionText`: submitted text before current text.
pub fn merge_restored_submission_text(submitted: &str, current: &str) -> String {
    if submitted.trim().is_empty() {
        return current.to_string();
    }
    if current.trim().is_empty() {
        return submitted.to_string();
    }
    format!("{submitted}\n\n{current}")
}

fn merge_draft_references(
    first: Option<&[SessionReferenceTarget]>,
    second: Option<&[SessionReferenceTarget]>,
) -> Option<Vec<SessionReferenceTarget>> {
    let mut merged = Vec::new();
    let mut seen = HashSet::new();
    for reference in first.unwrap_or(&[]).iter().chain(second.unwrap_or(&[]).iter()) {
        if !seen.insert(reference.id.clone()) {
            continue;
        }
        merged.push(reference.clone());
        if merged.len() >= MAX_SESSION_REFERENCES {
            break;
        }
    }
    if merged.is_empty() {
        None
    } else {
        Some(merged)
    }
}

/// `mergeRestoredSubmissionDraft`.
pub fn merge_restored_submission_draft(
    submitted_text: &str,
    submitted_images: Option<&[ChatDraftImage]>,
    current_text: &str,
    current_images: &[ChatDraftImage],
    submitted_references: Option<&[SessionReferenceTarget]>,
    current_references: Option<&[SessionReferenceTarget]>,
) -> ChatDraft {
    let images: Vec<ChatDraftImage> = submitted_images
        .unwrap_or(&[])
        .iter()
        .chain(current_images.iter())
        .filter(|image| is_base64_image_within_limits(&image.data, &image.mime_type))
        .take(MAX_ATTACHED_IMAGES)
        .map(|image| ChatDraftImage { data: image.data.clone(), mime_type: image.mime_type.clone() })
        .collect();
    let references = merge_draft_references(submitted_references, current_references);
    ChatDraft {
        value: merge_restored_submission_text(submitted_text, current_text),
        images,
        references,
    }
}

impl DraftStore {
    /// `restoreDraftSubmission`: merge a submission into the key's draft.
    pub fn restore_draft_submission(&mut self, key: &str, text: &str, images: Option<&[ChatDraftImage]>) -> ChatDraft {
        let current = self
            .get_draft(key)
            .unwrap_or(ChatDraft { value: String::new(), images: Vec::new(), references: None });
        let restored = merge_restored_submission_draft(
            text,
            images,
            &current.value,
            &current.images,
            None,
            current.references.as_deref(),
        );
        self.set_draft(key, restored.clone());
        restored
    }

    /// `rekeyDraft`: move/merge a draft to a new key.
    pub fn rekey_draft(&mut self, previous_key: &str, next_key: &str, current_draft: Option<&ChatDraft>) -> Option<ChatDraft> {
        if previous_key == next_key {
            return match current_draft {
                Some(draft) => Some(clone_draft(draft)),
                None => self.get_draft(next_key),
            };
        }
        let stored_previous = self.get_draft(previous_key);
        let previous = match current_draft {
            Some(draft) if !is_empty_draft(draft) => Some(clone_draft(draft)),
            _ => stored_previous,
        };
        let next = self.get_draft(next_key);
        self.clear_draft(previous_key);
        let Some(previous) = previous else {
            return next;
        };
        let merged = match next {
            Some(next) => merge_restored_submission_draft(
                &next.value,
                Some(&next.images),
                &previous.value,
                &previous.images,
                next.references.as_deref(),
                previous.references.as_deref(),
            ),
            None => previous,
        };
        self.set_draft(next_key, merged.clone());
        Some(clone_draft(&merged))
    }
}

impl Default for DraftStore {
    fn default() -> Self {
        Self::new(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct MemoryStorage {
        values: HashMap<String, String>,
        order: Vec<String>,
    }
    impl DraftStorage for MemoryStorage {
        fn length(&self) -> usize {
            self.order.len()
        }
        fn key(&self, index: usize) -> Option<String> {
            self.order.get(index).cloned()
        }
        fn get_item(&self, key: &str) -> Option<String> {
            self.values.get(key).cloned()
        }
        fn set_item(&mut self, key: &str, value: &str) {
            if !self.values.contains_key(key) {
                self.order.push(key.to_string());
            }
            self.values.insert(key.to_string(), value.to_string());
        }
        fn remove_item(&mut self, key: &str) {
            self.values.remove(key);
            self.order.retain(|existing| existing != key);
        }
    }

    fn image(data: &str, mime: &str) -> ChatDraftImage {
        ChatDraftImage { data: data.into(), mime_type: mime.into() }
    }

    fn reference(id: &str) -> SessionReferenceTarget {
        SessionReferenceTarget { id: id.into(), title: id.into(), cwd: None, modified: None }
    }

    fn draft(value: &str) -> ChatDraft {
        ChatDraft { value: value.into(), images: Vec::new(), references: None }
    }

    #[test]
    fn keys_match_source() {
        assert_eq!(parked_new_session_draft_key("/x"), "parked-new:/x");
        assert!(is_stored_draft_key("session-1"));
        assert!(!is_stored_draft_key("new:abc:/x"));
        assert!(!is_stored_draft_key("parked-new:/x"));
    }

    #[test]
    fn parses_a_stored_payload() {
        assert_eq!(
            parse_stored_draft("{\"text\":\"hi\",\"at\":12}"),
            Some(StoredDraftPayload { text: "hi".into(), at: 12.0 })
        );
        assert_eq!(parse_stored_draft("{\"text\":\"a\\\"b\",\"at\":1}").unwrap().text, "a\"b");
        assert_eq!(parse_stored_draft("[]"), None);
        assert_eq!(parse_stored_draft("{\"at\":1}"), None);
    }

    #[test]
    fn set_get_clear_round_trip_in_memory() {
        let mut store = DraftStore::default();
        store.set_draft("s", draft("hello"));
        assert_eq!(store.get_draft("s").unwrap().value, "hello");
        store.clear_draft("s");
        assert!(store.get_draft("s").is_none());
    }

    #[test]
    fn empty_draft_clears_the_key() {
        let mut store = DraftStore::default();
        store.set_draft("s", draft("x"));
        store.set_draft("s", ChatDraft { value: String::new(), images: Vec::new(), references: None });
        assert!(store.get_draft("s").is_none());
    }

    #[test]
    fn changed_text_is_scheduled_and_flushed_to_storage() {
        let mut store = DraftStore::new(Some(Box::new(MemoryStorage::default())));
        store.set_draft("s", draft("hi"));
        assert!(store.pending_stores().contains("s"));
        store.flush(100.0);
        assert!(store.pending_stores().is_empty());
        let mut fresh = DraftStore::new(store.storage.take());
        let loaded = fresh.get_draft("s").unwrap();
        assert_eq!(loaded.value, "hi");
        assert!(loaded.images.is_empty());
    }

    #[test]
    fn unchanged_value_is_not_rescheduled() {
        let mut store = DraftStore::new(Some(Box::new(MemoryStorage::default())));
        store.set_draft("s", draft("same"));
        store.flush(1.0);
        store.set_draft("s", draft("same"));
        assert!(store.pending_stores().is_empty());
    }

    #[test]
    fn fresh_composer_keys_are_never_stored() {
        let mut store = DraftStore::new(Some(Box::new(MemoryStorage::default())));
        store.set_draft("new:abc:/x", draft("temp"));
        assert!(store.pending_stores().is_empty());
        store.flush(1.0);
        let mut fresh = DraftStore::new(store.storage.take());
        assert!(fresh.get_draft("new:abc:/x").is_none());
    }

    #[test]
    fn oversized_and_empty_text_remove_the_stored_copy() {
        let mut store = DraftStore::new(Some(Box::new(MemoryStorage::default())));
        store.set_draft("s", draft("ok"));
        store.flush(1.0);
        let long = "x".repeat(MAX_STORED_DRAFT_LENGTH + 1);
        store.set_draft("s", draft(&long));
        store.flush(2.0);
        let mut fresh = DraftStore::new(store.storage.take());
        assert!(fresh.get_draft("s").is_none());

        let mut store = DraftStore::new(Some(Box::new(MemoryStorage::default())));
        store.set_draft("s", draft("ok"));
        store.flush(1.0);
        store.set_draft("s", ChatDraft { value: String::new(), images: vec![image("aGVsbG8=", "image/png")], references: None });
        store.flush(2.0);
        let fresh = DraftStore::new(store.storage.take());
        assert!(!fresh.drafts.contains_key("s"));
    }

    #[test]
    fn a_hold_removes_now_and_release_reschedules() {
        let mut store = DraftStore::new(Some(Box::new(MemoryStorage::default())));
        store.set_draft("s", draft("keep"));
        store.flush(1.0);
        let hold = store.hold_stored_draft("s");
        store.set_draft("s", draft("kept"));
        assert!(!store.pending_stores().contains("s"));
        store.release_stored_draft(hold);
        assert!(store.pending_stores().contains("s"));
        store.flush(2.0);
        let mut fresh = DraftStore::new(store.storage.take());
        assert_eq!(fresh.get_draft("s").unwrap().value, "kept");
    }

    #[test]
    fn nested_holds_require_each_release() {
        let mut store = DraftStore::new(Some(Box::new(MemoryStorage::default())));
        store.set_draft("s", draft("v"));
        let first = store.hold_stored_draft("s");
        let second = store.hold_stored_draft("s");
        store.release_stored_draft(first);
        assert!(!store.pending_stores().contains("s"));
        store.release_stored_draft(second);
        assert!(store.pending_stores().contains("s"));
    }

    #[test]
    fn clear_stored_drafts_removes_copies_but_keeps_memory() {
        let mut store = DraftStore::new(Some(Box::new(MemoryStorage::default())));
        store.set_draft("s", draft("v"));
        store.flush(1.0);
        store.clear_stored_drafts();
        assert!(store.get_draft("s").is_some());
        store.drafts.clear();
        let mut fresh = DraftStore::new(store.storage.take());
        assert!(fresh.get_draft("s").is_none());
    }

    #[test]
    fn restore_submission_orders_text_and_caps_images() {
        assert_eq!(merge_restored_submission_text("", "current"), "current");
        assert_eq!(merge_restored_submission_text("sub", "  "), "sub");
        assert_eq!(merge_restored_submission_text("sub", "current"), "sub\n\ncurrent");
        let images: Vec<ChatDraftImage> = (0..15).map(|_| image("aGVsbG8=", "image/png")).collect();
        let merged = merge_restored_submission_draft("a", None, "b", &images, None, None);
        assert_eq!(merged.value, "a\n\nb");
        assert_eq!(merged.images.len(), MAX_ATTACHED_IMAGES);
    }

    #[test]
    fn invalid_images_are_dropped() {
        let merged = merge_restored_submission_draft(
            "a",
            Some(&[image("aGVsbG8=", "text/plain")]),
            "",
            &[],
            None,
            None,
        );
        assert!(merged.images.is_empty());
    }

    #[test]
    fn references_merge_dedupe_and_cap() {
        let first: Vec<SessionReferenceTarget> = (0..10).map(|index| reference(&format!("r{index}"))).collect();
        let merged = merge_restored_submission_draft("a", None, "", &[], Some(&first), Some(&first[..2]));
        let references = merged.references.unwrap();
        assert_eq!(references.len(), MAX_SESSION_REFERENCES);
        assert_eq!(references[0].id, "r0");
    }

    #[test]
    fn restore_draft_submission_merges_with_the_existing_draft() {
        let mut store = DraftStore::default();
        store.set_draft("s", draft("typed"));
        let restored = store.restore_draft_submission("s", "sent", None);
        assert_eq!(restored.value, "sent\n\ntyped");
        assert_eq!(store.get_draft("s").unwrap().value, "sent\n\ntyped");
    }

    #[test]
    fn rekey_moves_and_merges_drafts() {
        let mut store = DraftStore::default();
        store.set_draft("old", draft("previous"));
        store.set_draft("new", draft("next"));
        let merged = store.rekey_draft("old", "new", None).unwrap();
        assert_eq!(merged.value, "next\n\nprevious");
        assert!(store.get_draft("old").is_none());
        assert_eq!(store.get_draft("new").unwrap().value, "next\n\nprevious");
    }

    #[test]
    fn rekey_same_key_is_a_clone() {
        let mut store = DraftStore::default();
        store.set_draft("k", draft("v"));
        assert_eq!(store.rekey_draft("k", "k", None).unwrap().value, "v");
        let current = store.get_draft("k").unwrap();
        assert_eq!(store.rekey_draft("k", "k", Some(&current)).unwrap().value, "v");
    }

    #[test]
    fn rekey_without_previous_draft_returns_next() {
        let mut store = DraftStore::default();
        store.set_draft("next", draft("n"));
        let result = store.rekey_draft("missing", "next", None).unwrap();
        assert_eq!(result.value, "n");
    }
}

#[cfg(test)]
mod draft_store_depth_tests {
    use super::*;

    #[derive(Default)]
    struct Storage {
        values: HashMap<String, String>,
        order: Vec<String>,
    }

    impl DraftStorage for Storage {
        fn length(&self) -> usize {
            self.order.len()
        }
        fn key(&self, index: usize) -> Option<String> {
            self.order.get(index).cloned()
        }
        fn get_item(&self, key: &str) -> Option<String> {
            self.values.get(key).cloned()
        }
        fn set_item(&mut self, key: &str, value: &str) {
            if !self.values.contains_key(key) {
                self.order.push(key.to_string());
            }
            self.values.insert(key.to_string(), value.to_string());
        }
        fn remove_item(&mut self, key: &str) {
            self.values.remove(key);
            self.order.retain(|existing| existing != key);
        }
    }

    fn draft(value: &str) -> ChatDraft {
        ChatDraft { value: value.into(), images: Vec::new(), references: None }
    }

    #[test]
    fn the_length_limit_counts_utf16_units() {
        // 10_001 astral characters are 20_002 UTF-16 units: over the limit even
        // though `chars().count()` is 10_001.
        let text = "😀".repeat(MAX_STORED_DRAFT_LENGTH / 2 + 1);
        assert_eq!(text.encode_utf16().count(), MAX_STORED_DRAFT_LENGTH + 2);
        let mut store = DraftStore::new(Some(Box::new(Storage::default())));
        store.set_draft("s", draft(&text));
        store.flush(1.0);
        let state = store.storage.as_ref().unwrap();
        assert!(state.get_item("pi-web:draft:s").is_none());
        // One unit under the limit is stored.
        let ok = format!("a{}", "😀".repeat(MAX_STORED_DRAFT_LENGTH / 2 - 1));
        assert_eq!(ok.encode_utf16().count(), MAX_STORED_DRAFT_LENGTH - 1);
        store.set_draft("s", draft(&ok));
        store.flush(2.0);
        assert!(store.storage.as_ref().unwrap().get_item("pi-web:draft:s").is_some());
    }

    #[test]
    fn a_hold_removes_the_stored_copy_and_only_the_last_release_restores_it() {
        let mut store = DraftStore::new(Some(Box::new(Storage::default())));
        store.set_draft("s", draft("hello"));
        store.flush(1.0);
        assert!(store.storage.as_ref().unwrap().get_item("pi-web:draft:s").is_some());
        let first = store.hold_stored_draft("s");
        assert!(store.storage.as_ref().unwrap().get_item("pi-web:draft:s").is_none());
        let second = store.hold_stored_draft("s");
        store.release_stored_draft(first);
        store.flush(2.0);
        assert!(store.storage.as_ref().unwrap().get_item("pi-web:draft:s").is_none());
        store.release_stored_draft(second);
        assert!(store.pending_stores().contains("s"));
        store.flush(3.0);
        assert!(store.storage.as_ref().unwrap().get_item("pi-web:draft:s").is_some());
    }

    #[test]
    fn an_empty_text_removes_the_stored_copy_but_keeps_images_in_memory() {
        let mut store = DraftStore::new(Some(Box::new(Storage::default())));
        store.set_draft("s", draft("text"));
        store.flush(1.0);
        let image = ChatDraftImage { data: "aGVsbG8=".into(), mime_type: "image/png".into() };
        store.set_draft(
            "s",
            ChatDraft { value: String::new(), images: vec![image.clone()], references: None },
        );
        store.flush(2.0);
        assert!(store.storage.as_ref().unwrap().get_item("pi-web:draft:s").is_none());
        assert_eq!(store.get_draft("s").unwrap().images, vec![image]);
    }

    #[test]
    fn a_malformed_or_non_finite_timestamp_sorts_as_zero() {
        let storage = Storage::default();
        assert_eq!(DraftStore::stored_draft_time(&storage, "missing"), 0.0);
        let mut storage = Storage::default();
        storage.set_item("k", "{\"text\":\"x\",\"at\":12.5}");
        assert_eq!(DraftStore::stored_draft_time(&storage, "k"), 12.5);
        storage.set_item("k", "{\"text\":\"x\",\"at\":\"nope\"}");
        assert_eq!(DraftStore::stored_draft_time(&storage, "k"), 0.0);
        storage.set_item("k", "{\"text\":\"x\",\"at\":1e999}");
        assert_eq!(DraftStore::stored_draft_time(&storage, "k"), 0.0);
    }

    #[test]
    fn merging_text_only_joins_when_both_sides_have_content() {
        assert_eq!(merge_restored_submission_text("", "cur"), "cur");
        assert_eq!(merge_restored_submission_text("  \n", "cur"), "cur");
        assert_eq!(merge_restored_submission_text("sub", "  "), "sub");
        assert_eq!(merge_restored_submission_text("sub", "cur"), "sub\n\ncur");
    }

    #[test]
    fn rekey_merges_next_first_and_limits_references() {
        let mut store = DraftStore::default();
        let reference = |id: &str| SessionReferenceTarget {
            id: id.into(),
            title: id.into(),
            cwd: None,
            modified: None,
        };
        let next = ChatDraft {
            value: "next".into(),
            images: Vec::new(),
            references: Some(vec![reference("a")]),
        };
        let previous = ChatDraft {
            value: "prev".into(),
            images: Vec::new(),
            references: Some(vec![reference("a"), reference("b")]),
        };
        store.set_draft("next", next);
        let merged = store.rekey_draft("prev", "next", Some(&previous)).unwrap();
        assert_eq!(merged.value, "next\n\nprev");
        assert_eq!(
            merged.references.unwrap().iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
            vec!["a", "b"]
        );
        assert!(store.get_draft("prev").is_none());
    }
}
