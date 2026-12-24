//! Translated from pi-web lib/rpc-session-lifecycle.ts, function by function.
//!
//! Each session id's wrapper starts and closes, recorded for the Debug panel by
//! the registry (`lib/rpc-manager.ts`) and by the wrapper itself when it closes.
//! On `globalThis` in the source, so a hot reload keeps it; bounded, oldest
//! first, never dropping an id that still has a wrapper. Here the registry is a
//! value the caller keeps and passes in — one per process, owned by the host.

/// `const SESSION_LIFECYCLE_LIMIT = 1000;`
pub const SESSION_LIFECYCLE_LIMIT: usize = 1000;

/// The `Symbol.for` key the source stores the map under.
pub const SESSION_LIFECYCLE_KEY: &str = "pi-web:session-lifecycle";

/// `DebugSessionLifecycle`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DebugSessionLifecycle {
    /// How many wrappers this id has had.
    pub starts: u64,
    /// When the first one started.
    pub first_started_at: i64,
    /// When the latest one started.
    pub last_started_at: i64,
    /// When the latest one closed; `None` while it is up.
    pub last_closed_at: Option<i64>,
}

/// `readSessionLifecycles()`: the map, in insertion order (the source's `Map`
/// order: a re-started id moves to the end).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SessionLifecycleRegistry {
    entries: Vec<(String, DebugSessionLifecycle)>,
}

impl SessionLifecycleRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, session_id: &str) -> Option<&DebugSessionLifecycle> {
        self.entries
            .iter()
            .find(|(id, _)| id == session_id)
            .map(|(_, lifecycle)| lifecycle)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(|(id, _)| id.as_str())
    }

    /// `recordSessionStart()`: `starts` counts up, `firstStartedAt` keeps the
    /// first start, `lastClosedAt` survives the restart. The id moves to the end
    /// of the map (delete + set). `is_live` answers the source's
    /// `globalThis.__piSessions?.has(id)`: whether a wrapper is still up.
    pub fn record_start(
        &mut self,
        session_id: &str,
        now: i64,
        is_live: impl Fn(&str) -> bool,
    ) {
        let previous = self.get(session_id).cloned();
        self.entries.retain(|(id, _)| id != session_id);
        self.entries.push((
            session_id.to_string(),
            DebugSessionLifecycle {
                starts: previous.as_ref().map(|lifecycle| lifecycle.starts).unwrap_or(0) + 1,
                first_started_at: previous
                    .as_ref()
                    .map(|lifecycle| lifecycle.first_started_at)
                    .unwrap_or(now),
                last_started_at: now,
                last_closed_at: previous.and_then(|lifecycle| lifecycle.last_closed_at),
            },
        ));
        self.evict_oldest(session_id, is_live);
    }

    /// The source's bounded-eviction loop: while the map is over the limit, drop
    /// the oldest id that is neither the one just started nor still live.
    fn evict_oldest(&mut self, keep: &str, is_live: impl Fn(&str) -> bool) {
        if self.entries.len() <= SESSION_LIFECYCLE_LIMIT {
            return;
        }
        let order: Vec<String> = self.keys().map(str::to_string).collect();
        for id in order {
            if self.entries.len() <= SESSION_LIFECYCLE_LIMIT {
                break;
            }
            if id != keep && !is_live(&id) {
                self.entries.retain(|(entry_id, _)| entry_id != &id);
            }
        }
    }

    /// `recordSessionClosed()`: stamps the close time of the id's lifecycle, if
    /// the panel has one. Called from `finishDispose()`: it must never throw past
    /// `resolveDisposed()`, so a missing id is a no-op.
    pub fn record_closed(&mut self, session_id: &str, now: i64) -> bool {
        match self.entries.iter_mut().find(|(id, _)| id == session_id) {
            Some((_, lifecycle)) => {
                lifecycle.last_closed_at = Some(now);
                true
            }
            None => false,
        }
    }
}

/// `recordSessionStart()` over a registry the host owns.
pub fn record_session_start(
    registry: &mut SessionLifecycleRegistry,
    session_id: &str,
    now: i64,
    is_live: impl Fn(&str) -> bool,
) {
    registry.record_start(session_id, now, is_live);
}

/// `recordSessionClosed()` over a registry the host owns.
pub fn record_session_closed(
    registry: &mut SessionLifecycleRegistry,
    session_id: &str,
    now: i64,
) -> bool {
    registry.record_closed(session_id, now)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dead(_id: &str) -> bool {
        false
    }

    #[test]
    fn a_restart_counts_up_and_keeps_the_first_start() {
        let mut registry = SessionLifecycleRegistry::new();
        registry.record_start("s1", 100, dead);
        registry.record_start("s1", 200, dead);
        let lifecycle = registry.get("s1").unwrap();
        assert_eq!(lifecycle.starts, 2);
        assert_eq!(lifecycle.first_started_at, 100);
        assert_eq!(lifecycle.last_started_at, 200);
        assert_eq!(lifecycle.last_closed_at, None);
    }

    #[test]
    fn a_close_stamps_the_latest_close_and_a_missing_id_is_a_no_op() {
        let mut registry = SessionLifecycleRegistry::new();
        registry.record_start("s1", 100, dead);
        assert!(record_session_closed(&mut registry, "s1", 150));
        assert_eq!(registry.get("s1").unwrap().last_closed_at, Some(150));
        assert!(!record_session_closed(&mut registry, "missing", 160));
        // A restart after a close keeps the close time, as the source copies it.
        record_session_start(&mut registry, "s1", 200, dead);
        let lifecycle = registry.get("s1").unwrap();
        assert_eq!(lifecycle.starts, 2);
        assert_eq!(lifecycle.last_closed_at, Some(150));
    }

    #[test]
    fn a_restarted_id_moves_to_the_end_of_the_map() {
        let mut registry = SessionLifecycleRegistry::new();
        registry.record_start("a", 1, dead);
        registry.record_start("b", 2, dead);
        registry.record_start("a", 3, dead);
        assert_eq!(registry.keys().collect::<Vec<_>>(), ["b", "a"]);
    }

    #[test]
    fn the_map_is_bounded_oldest_first_but_never_drops_a_live_wrapper() {
        let mut registry = SessionLifecycleRegistry::new();
        registry.record_start("live", 0, |id| id == "live");
        for index in 0..SESSION_LIFECYCLE_LIMIT + 2 {
            registry.record_start(&format!("s{}", index), index as i64, |id| id == "live");
        }
        assert_eq!(registry.len(), SESSION_LIFECYCLE_LIMIT);
        assert!(registry.get("live").is_some());
        assert!(registry.get("s0").is_none());
        assert!(registry.get("s1").is_none());
        assert!(registry
            .get(&format!("s{}", SESSION_LIFECYCLE_LIMIT + 1))
            .is_some());
    }

    #[test]
    fn the_symbol_key_and_limit_match_the_source() {
        assert_eq!(SESSION_LIFECYCLE_KEY, "pi-web:session-lifecycle");
        assert_eq!(SESSION_LIFECYCLE_LIMIT, 1000);
    }
}
