//! Translated from pi-web
//! app/api/sessions/stats/route.ts
//! (route core).
//!
//! The agent switcher's
//! per-agent usage: the
//! totals the stats popover
//! shows, for the main
//! session and each subagent
//! at once. Reads like
//! GET /api/sessions/[id] (a
//! live wrapper's entries,
//! else the cached file) and
//! never starts an
//! AgentSession. The switcher
//! polls this while an agent
//! runs, so a summary is
//! reused until its session
//! gains an entry.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/sessions/stats/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const SESSIONS_STATS_DYNAMIC: &str = "force-dynamic";

/// `Cache-Control: no-store`,
/// from `NO_STORE`.
pub const SESSIONS_STATS_CACHE_CONTROL: &str = "no-store";

/// The id limit and the
/// yield cadence, from
/// lib/session-stats.ts.
pub const MAX_SESSION_STATS_IDS: usize = 200;
pub const SESSION_STATS_BATCH_SIZE: usize = 20;

/// The answer's key.
pub const STATS_RESPONSE_KEY: &str = "stats";

/// The ids, deduped in
/// first-seen order:
/// `[...new Set(ids)]`.
pub fn unique_ids(ids: &[String]) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    for id in ids {
        if !seen.contains(id) {
            seen.push(id.clone());
        }
    }
    seen
}

/// `readSummary`'s cache
/// check:
/// `cached.entryCount ===
/// entries.length &&
/// cached.lastEntryId ===
/// lastEntryId &&
/// cached.leafId === leafId`.
pub fn summary_cached(
    cached_entry_count: usize,
    entry_count: usize,
    cached_last_entry_id: Option<&str>,
    last_entry_id: Option<&str>,
    cached_leaf_id: Option<&str>,
    leaf_id: Option<&str>,
) -> bool {
    cached_entry_count == entry_count
        && cached_last_entry_id == last_entry_id
        && cached_leaf_id == leaf_id
}

/// `lastEntryId` of
/// `entries.at(-1)?.id`.
pub fn last_entry_id(entries: &[Option<String>]) -> Option<String> {
    entries.last().and_then(|entry| entry.clone())
}

/// The yield rule:
/// `(index + 1) %
/// SESSION_STATS_BATCH_SIZE
/// === 0 && index + 1 <
/// uniqueIds.length`.
pub fn stats_yield(index: usize, total: usize) -> bool {
    (index + 1) % SESSION_STATS_BATCH_SIZE == 0
        && index + 1 < total
}

/// The POST flow, in source
/// order: IdsRefused, Answered
/// (per-id failures left out),
/// ReadFailed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionsStatsDecision {
    IdsRefused,
    Answered,
    ReadFailed,
}

pub fn sessions_stats_decision(ids_refused: bool, read_ok: bool) -> SessionsStatsDecision {
    if ids_refused {
        return SessionsStatsDecision::IdsRefused;
    }
    if read_ok {
        SessionsStatsDecision::Answered
    } else {
        SessionsStatsDecision::ReadFailed
    }
}

// TODO(untranslated): readSessionIdsRequest/
// NO_STORE (lib/session-ids-request.ts),
// getRpcSession (lib/rpc-manager.ts),
// resolveSessionPath/
// openSessionManager/getEntries/
// getLeafId/getSessionSettings
// (lib/session-reader.ts),
// computeSessionStats/
// SessionUsageSummary
// (lib/session-stats.ts),
// computeSessionTotalActiveMs
// (lib/session-timing.ts),
// sideOwnEntries
// (lib/side-session.ts),
// setImmediate, and
// NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn unique_ids_dedupe() {
        assert_eq!(
            unique_ids(&["a".into(), "b".into(), "a".into()]),
            vec!["a".to_string(), "b".to_string()]
        );
        assert!(unique_ids(&[]).is_empty());
    }
    #[test]
    fn summary_cache_rules() {
        assert!(summary_cached(1, 1, Some("x"), Some("x"), Some("y"), Some("y")));
        assert!(!summary_cached(1, 2, Some("x"), Some("x"), Some("y"), Some("y")));
        assert!(!summary_cached(1, 1, Some("x"), Some("z"), Some("y"), Some("y")));
        assert!(!summary_cached(1, 1, Some("x"), Some("x"), Some("y"), Some("z")));
        assert!(!summary_cached(1, 1, None, Some("x"), Some("y"), Some("y")));
    }
    #[test]
    fn last_entry_and_yield() {
        assert_eq!(last_entry_id(&[Some("a".into()), Some("b".into())]), Some("b".to_string()));
        assert_eq!(last_entry_id(&[Some("a".into()), None]), None);
        assert_eq!(last_entry_id(&[]), None);
        assert!(stats_yield(19, 21));
        assert!(!stats_yield(19, 20));
        assert!(!stats_yield(18, 21));
    }
    #[test]
    fn decision_and_constants() {
        assert_eq!(sessions_stats_decision(true, true), SessionsStatsDecision::IdsRefused);
        assert_eq!(sessions_stats_decision(false, true), SessionsStatsDecision::Answered);
        assert_eq!(sessions_stats_decision(false, false), SessionsStatsDecision::ReadFailed);
        assert_eq!(MAX_SESSION_STATS_IDS, 200);
        assert_eq!(SESSION_STATS_BATCH_SIZE, 20);
        assert_eq!(STATS_RESPONSE_KEY, "stats");
        assert_eq!(SESSIONS_STATS_CACHE_CONTROL, "no-store");
        assert_eq!(SESSIONS_STATS_DYNAMIC, "force-dynamic");
    }
}
