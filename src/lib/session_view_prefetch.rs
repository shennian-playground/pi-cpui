//! Translated from pi-web lib/session-view-prefetch.ts, function by function, as far
//! as it is not the network.
//!
//! A session picked in the sidebar opens from the view cache
//! (lib/session-view-cache.ts): its first history window is read before the chat
//! switches to it, so the chat mounts with its messages instead of a
//! "Loading session..." frame. The old session stays on screen while the read runs,
//! at most `SELECT_WAIT_MS`.
//!
//! `fetch`, the promises and the timers are the host's; the URL, the snapshot a read
//! gives, the staleness test and the select's order are below.

use crate::lib::agent_client::encode_uri_component;
use crate::lib::session_view_cache::{SessionViewSnapshot, SnapshotModel};
use crate::lib::tool_fields::JsonValue;

/// Longest a pick keeps the old session on screen while its view is read.
pub const SELECT_WAIT_MS: f64 = 200.0;
/// A row hovered this long is read ahead; moving across rows reads none.
pub const HOVER_PREFETCH_MS: f64 = 100.0;

/// The fields of a `GET /api/sessions/[id]` reply a view snapshot keeps.
#[derive(Clone, Debug, PartialEq)]
pub struct SessionViewRead {
    pub snapshot_revision: Option<String>,
    /// `"summary"` when the server sent the summary tree format.
    pub tree_format: Option<String>,
    pub tree: JsonValue,
    pub leaf_id: Option<String>,
    pub labels: Option<Vec<(String, String)>>,
    pub context: SessionViewReadContext,
    pub stats: Option<JsonValue>,
    pub total_active_ms: Option<f64>,
}

/// `SessionViewRead["context"]`.
#[derive(Clone, Debug, PartialEq)]
pub struct SessionViewReadContext {
    pub messages: Vec<JsonValue>,
    pub entry_ids: Option<Vec<String>>,
    pub oldest_entry_id: Option<String>,
    pub has_more: bool,
    pub turns_before: Option<i64>,
    pub thinking_level: String,
    pub model: Option<SnapshotModel>,
}

/// `sessionViewReadUrl()`: the read the chat makes when it opens a session; `force`
/// also checks the file for appends.
pub fn session_view_read_url(session_id: &str, force: bool) -> String {
    let mut params = vec![
        ("deferThinking", "1"),
        ("deferMedia", "1"),
        ("deferUploads", "1"),
        ("tree", "summary"),
    ];
    if force {
        params.push(("force", "1"));
    }
    let query = params
        .iter()
        .map(|(key, value)| format!("{}={}", encode_uri_component(key), encode_uri_component(value)))
        .collect::<Vec<String>>()
        .join("&");
    format!("/api/sessions/{}?{}", encode_uri_component(session_id), query)
}

/// `snapshotOfSessionRead()`: the snapshot a read gives, or `None` for a read the
/// cache cannot validate later.
pub fn snapshot_of_session_read(
    session_id: &str,
    read: &SessionViewRead,
) -> Option<SessionViewSnapshot> {
    if read.tree_format.as_deref() != Some("summary") {
        return None;
    }
    let revision = read.snapshot_revision.clone().filter(|value| !value.is_empty())?;
    let entry_ids = read.context.entry_ids.clone().unwrap_or_default();
    Some(SessionViewSnapshot {
        session_id: session_id.to_string(),
        revision,
        messages: read.context.messages.clone(),
        loaded_entry_ids: entry_ids.clone(),
        entry_ids,
        leaf_id: read.leaf_id.clone(),
        oldest_entry_id: read.context.oldest_entry_id.clone(),
        has_more: read.context.has_more,
        turns_before: read.context.turns_before.unwrap_or(0),
        summary_tree: Some(read.tree.clone()),
        labels: read.labels.clone(),
        thinking_level: read.context.thinking_level.clone(),
        model: read.context.model.clone(),
        stats: read.stats.clone(),
        total_active_ms: read.total_active_ms,
        saved_at: 0.0,
    })
}

fn number_field<'a>(entries: &'a [(String, JsonValue)], key: &str) -> Option<f64> {
    match entries.iter().find(|(name, _)| name == key) {
        Some((_, JsonValue::Number(number))) => Some(*number),
        _ => None,
    }
}

fn text_field<'a>(entries: &'a [(String, JsonValue)], key: &str) -> Option<&'a str> {
    match entries.iter().find(|(name, _)| name == key) {
        Some((_, JsonValue::Text(text))) => Some(text),
        _ => None,
    }
}

/// `lastActivityOf()`: newest user/assistant message time in a snapshot's window, the
/// clock the sidebar's `modified` uses.
pub fn last_activity_of(snapshot: &SessionViewSnapshot) -> Option<f64> {
    let mut latest: Option<f64> = None;
    for message in &snapshot.messages {
        let JsonValue::Object(entries) = message else {
            continue;
        };
        if !matches!(text_field(entries, "role"), Some("user") | Some("assistant")) {
            continue;
        }
        if let Some(time) = number_field(entries, "timestamp") {
            if time.is_finite() && latest.is_none_or(|latest| time > latest) {
                latest = Some(time);
            }
        }
    }
    latest
}

/// `snapshotMayBeStale()`: whether the session saw activity after its cached window.
/// The sidebar's `modified` is the session's last user/assistant message time, so a
/// newer one means the window misses messages — typically a run that went on after
/// the chat left the session.
pub fn snapshot_may_be_stale(snapshot: &SessionViewSnapshot, last_activity_ms: Option<f64>) -> bool {
    let Some(last_activity_ms) = last_activity_ms else {
        return false;
    };
    if !last_activity_ms.is_finite() {
        return false;
    }
    match last_activity_of(snapshot) {
        None => true,
        Some(cached) => last_activity_ms > cached,
    }
}

/// What a pick does once its view is settled: the cached window is the newest, or the
/// read (a prefetch or a revalidation) is still running.
#[derive(Clone, Debug, PartialEq)]
pub enum SessionViewPick {
    /// The cached window is usable as it is: select now.
    SelectNow,
    /// A read is in flight: select when it finishes, or after `max_wait_ms`, unless
    /// another pick or navigation came first.
    Wait { max_wait_ms: f64, revalidate: bool },
}

/// `selectWhenSessionViewReady()`'s decision, before the read runs: a cached view
/// older than `last_activity_ms` (the sidebar's `modified`) is re-read first within
/// the same wait, so the chat paints the newest messages once instead of painting the
/// old window and then the new one.
pub fn session_view_pick(
    cached: Option<&SessionViewSnapshot>,
    last_activity_ms: Option<f64>,
    max_wait_ms: Option<f64>,
) -> SessionViewPick {
    match cached {
        Some(snapshot) if !snapshot_may_be_stale(snapshot, last_activity_ms) => {
            SessionViewPick::SelectNow
        }
        Some(_) => SessionViewPick::Wait {
            max_wait_ms: max_wait_ms.unwrap_or(SELECT_WAIT_MS),
            revalidate: true,
        },
        None => SessionViewPick::Wait {
            max_wait_ms: max_wait_ms.unwrap_or(SELECT_WAIT_MS),
            revalidate: false,
        },
    }
}

/// `revalidateSessionView()`'s store gate: only a snapshot that still sits on the
/// cache entry the revalidation started from, and whose revision differs, replaces it.
/// `current_unchanged` is `current === base` (both may be absent).
pub fn revalidate_should_store(
    current_unchanged: bool,
    current_revision: Option<&str>,
    snapshot_revision: &str,
) -> bool {
    if !current_unchanged {
        return false;
    }
    if let Some(current) = current_revision {
        if current == snapshot_revision {
            return false;
        }
    }
    true
}

/// `prefetchSessionView()`'s store gate: a read that produced a snapshot is stored
/// only when nothing was cached meanwhile (a wider window may have landed).
pub fn prefetch_should_store(snapshot_present: bool, already_cached: bool) -> bool {
    snapshot_present && !already_cached
}

/// `noteSessionNavigation()` / `selectWhenSessionViewReady()`'s `++navigationEpoch`.
pub fn next_navigation_epoch(epoch: u64) -> u64 {
    epoch + 1
}

/// The waiting pick's last check: `epoch === navigationEpoch`.
pub fn select_epoch_applies(epoch: u64, navigation_epoch: u64) -> bool {
    epoch == navigation_epoch
}

// TODO(untranslated): revalidateSessionView / prefetchSessionView /
// prefetchSessionViewOnHover / cancelHoverPrefetch / noteSessionNavigation /
// selectWhenSessionViewReady — `fetch()`, `Promise.race`/`finally`, `setTimeout`/
// `clearTimeout` and the `flights`/`revalidations`/`hoverTimer`/`navigationEpoch`
// module state are the page's. The read's URL and snapshot, the staleness test, the
// epochs and the two store gates are above.

#[cfg(test)]
mod tests {
    use super::*;

    fn message(role: &str, timestamp: Option<f64>) -> JsonValue {
        JsonValue::Object(vec![
            ("role".to_string(), JsonValue::Text(role.to_string())),
            (
                "timestamp".to_string(),
                timestamp.map(JsonValue::Number).unwrap_or(JsonValue::Null),
            ),
        ])
    }

    fn snapshot(messages: Vec<JsonValue>) -> SessionViewSnapshot {
        SessionViewSnapshot {
            session_id: "s1".into(),
            revision: "rev-1".into(),
            messages,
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
            saved_at: 0.0,
        }
    }

    fn read(tree_format: Option<&str>, revision: Option<&str>) -> SessionViewRead {
        SessionViewRead {
            snapshot_revision: revision.map(str::to_string),
            tree_format: tree_format.map(str::to_string),
            tree: JsonValue::Object(Vec::new()),
            leaf_id: Some("leaf".into()),
            labels: Some(vec![("e1".into(), "Label".into())]),
            context: SessionViewReadContext {
                messages: vec![message("user", Some(5.0))],
                entry_ids: Some(vec!["e1".into(), "e2".into()]),
                oldest_entry_id: Some("e1".into()),
                has_more: true,
                turns_before: Some(2),
                thinking_level: "high".into(),
                model: Some(SnapshotModel {
                    provider: "anthropic".into(),
                    model_id: "claude".into(),
                }),
            },
            stats: Some(JsonValue::Object(Vec::new())),
            total_active_ms: Some(1234.0),
        }
    }

    #[test]
    fn the_read_url_asks_for_the_summary_tree_and_defers_the_heavy_parts() {
        assert_eq!(
            session_view_read_url("abc-123", false),
            "/api/sessions/abc-123?deferThinking=1&deferMedia=1&deferUploads=1&tree=summary"
        );
        assert_eq!(
            session_view_read_url("a/b", true),
            "/api/sessions/a%2Fb?deferThinking=1&deferMedia=1&deferUploads=1&tree=summary&force=1"
        );
    }

    #[test]
    fn a_summary_read_becomes_a_snapshot_and_another_does_not() {
        let snapshot = snapshot_of_session_read("s1", &read(Some("summary"), Some("rev-9"))).unwrap();
        assert_eq!(snapshot.session_id, "s1");
        assert_eq!(snapshot.revision, "rev-9");
        assert_eq!(snapshot.entry_ids, vec!["e1", "e2"]);
        assert_eq!(snapshot.loaded_entry_ids, vec!["e1", "e2"]);
        assert_eq!(snapshot.leaf_id.as_deref(), Some("leaf"));
        assert_eq!(snapshot.oldest_entry_id.as_deref(), Some("e1"));
        assert!(snapshot.has_more);
        assert_eq!(snapshot.turns_before, 2);
        assert_eq!(snapshot.thinking_level, "high");
        assert_eq!(snapshot.total_active_ms, Some(1234.0));
        assert_eq!(
            snapshot.labels,
            Some(vec![("e1".to_string(), "Label".to_string())])
        );
        assert_eq!(snapshot.saved_at, 0.0);

        assert!(snapshot_of_session_read("s1", &read(None, Some("rev"))).is_none());
        assert!(snapshot_of_session_read("s1", &read(Some("full"), Some("rev"))).is_none());
        assert!(snapshot_of_session_read("s1", &read(Some("summary"), None)).is_none());
        assert!(snapshot_of_session_read("s1", &read(Some("summary"), Some(""))).is_none());
        // A read without entry ids has an empty window.
        let mut no_ids = read(Some("summary"), Some("rev"));
        no_ids.context.entry_ids = None;
        assert!(snapshot_of_session_read("s1", &no_ids).unwrap().entry_ids.is_empty());
    }

    #[test]
    fn the_last_activity_is_the_newest_user_or_assistant_time() {
        assert_eq!(last_activity_of(&snapshot(Vec::new())), None);
        let messages = vec![
            message("user", Some(10.0)),
            message("assistant", Some(30.0)),
            message("toolResult", Some(99.0)),
            message("assistant", Some(20.0)),
            message("user", None),
        ];
        assert_eq!(last_activity_of(&snapshot(messages)), Some(30.0));
    }

    #[test]
    fn a_newer_sidebar_activity_makes_the_window_stale() {
        let cached = snapshot(vec![message("assistant", Some(30.0))]);
        assert!(!snapshot_may_be_stale(&cached, None));
        assert!(!snapshot_may_be_stale(&cached, Some(f64::NAN)));
        assert!(!snapshot_may_be_stale(&cached, Some(30.0)));
        assert!(snapshot_may_be_stale(&cached, Some(31.0)));
        // A window with no user or assistant message is always stale.
        assert!(snapshot_may_be_stale(&snapshot(Vec::new()), Some(1.0)));
    }

    #[test]
    fn a_pick_selects_at_once_or_waits_for_its_read() {
        let cached = snapshot(vec![message("assistant", Some(30.0))]);
        assert_eq!(
            session_view_pick(Some(&cached), Some(30.0), None),
            SessionViewPick::SelectNow
        );
        assert_eq!(
            session_view_pick(Some(&cached), Some(40.0), None),
            SessionViewPick::Wait {
                max_wait_ms: SELECT_WAIT_MS,
                revalidate: true
            }
        );
        assert_eq!(
            session_view_pick(None, Some(40.0), Some(50.0)),
            SessionViewPick::Wait {
                max_wait_ms: 50.0,
                revalidate: false
            }
        );
        assert_eq!(SELECT_WAIT_MS, 200.0);
        assert_eq!(HOVER_PREFETCH_MS, 100.0);
    }
}

#[cfg(test)]
mod session_view_prefetch_depth_tests {
    use super::*;

    #[test]
    fn a_revalidation_stores_only_when_it_still_owns_the_entry() {
        assert!(!revalidate_should_store(false, None, "new"));
        // The same revision is already represented.
        assert!(!revalidate_should_store(true, Some("same"), "same"));
        assert!(revalidate_should_store(true, Some("old"), "new"));
        assert!(revalidate_should_store(true, None, "new"));
    }

    #[test]
    fn a_prefetch_does_not_replace_a_window_stored_meanwhile() {
        assert!(!prefetch_should_store(false, false));
        assert!(!prefetch_should_store(false, true));
        assert!(!prefetch_should_store(true, true));
        assert!(prefetch_should_store(true, false));
    }

    #[test]
    fn a_pick_is_dropped_by_a_later_navigation() {
        let epoch = next_navigation_epoch(4);
        assert_eq!(epoch, 5);
        assert!(select_epoch_applies(epoch, 5));
        // Another pick (`++navigationEpoch`) invalidates this one.
        let newer = next_navigation_epoch(5);
        assert!(!select_epoch_applies(epoch, newer));
    }
}

/// The prefetch module state `resetSessionViewPrefetchForTests` clears:
/// in-flight flights, revalidations, the hover timer, the epoch.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SessionViewPrefetchState {
    pub flights: Vec<String>,
    pub revalidations: Vec<String>,
    pub hover_timer_armed: bool,
    pub navigation_epoch: u64,
}

impl SessionViewPrefetchState {
    /// `resetSessionViewPrefetchForTests`.
    pub fn reset_session_view_prefetch_for_tests(&mut self) {
        *self = Self::default();
    }
}

