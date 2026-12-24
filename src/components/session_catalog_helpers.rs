//! Translated from pi-web components/session-catalog-helpers.ts (core).

/// `MODULE` mirrors the file's source path.
pub const MODULE: &str = "components/session-catalog-helpers.ts";

/// The keys `mergeCatalogRow` resets from the refreshed row instead of letting a
/// spread decide: catalogue rows omit optional keys instead of setting them to
/// `undefined`, so a plain spread can never clear one that stopped being true.
pub const MERGE_RESET_KEYS: [&str; 4] = ["detailsPending", "relation", "branch", "isWorktree"];

/// One session's fields, as far as the merge and the reload check look at them.
/// `None` means the key is absent (JS `undefined`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SessionInfoLike {
    pub id: String,
    pub details_pending: Option<bool>,
    pub relation: Option<String>,
    pub branch: Option<String>,
    pub is_worktree: Option<bool>,
    /// Locally applied fields such as an auto-generated title: they survive the
    /// merge until the next listing carries them.
    pub title: Option<String>,
}

/// `mergeCatalogRow(current, refreshed)`: `{ ...current, ...refreshed }` with
/// the four optional keys taken from `refreshed` explicitly — a hydrated row
/// drops `detailsPending`, a session that left a worktree drops
/// `branch`/`isWorktree`, and a fork whose parent went away drops `relation`.
pub fn merge_catalog_row(
    current: &SessionInfoLike,
    refreshed: &SessionInfoLike,
) -> SessionInfoLike {
    SessionInfoLike {
        // A spread copies what the refreshed row carries; its `id` wins.
        id: refreshed.id.clone(),
        details_pending: refreshed.details_pending,
        relation: refreshed.relation.clone(),
        branch: refreshed.branch.clone(),
        is_worktree: refreshed.is_worktree,
        // Only the refreshed row's title overrides the local one, and only when
        // it has one (the spread copies `title: undefined` too, but a listing
        // that omits the key leaves the local value).
        title: refreshed.title.clone().or_else(|| current.title.clone()),
    }
}

/// `checkUnlistedRunningSessions`'s answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnlistedCheck {
    pub should_reload: bool,
    pub next_checked_after_initial_load: bool,
}

/// `checkUnlistedRunningSessions`: while the initial `?summary=1` fetch is still
/// in flight (`loading`), `allSessions` is still empty, so a reload would
/// supersede the fast summary with a full `/api/sessions` scan. Once loading
/// flips to false, every currently running session is inspected once — catching
/// any that started after the summary snapshot — and only newly-running ones
/// thereafter.
pub fn check_unlisted_running_sessions(
    loading: bool,
    checked_after_initial_load: bool,
    running_session_ids: &[String],
    newly_running_session_ids: &[String],
    listed_session_ids: &[String],
) -> UnlistedCheck {
    if loading {
        return UnlistedCheck {
            should_reload: false,
            next_checked_after_initial_load: checked_after_initial_load,
        };
    }
    let candidates = if checked_after_initial_load {
        newly_running_session_ids
    } else {
        running_session_ids
    };
    for id in candidates {
        if !listed_session_ids.contains(id) {
            return UnlistedCheck {
                should_reload: true,
                next_checked_after_initial_load: true,
            };
        }
    }
    UnlistedCheck {
        should_reload: false,
        next_checked_after_initial_load: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn module_matches_source() { assert!(MODULE.contains('/')); }
    #[test]
    fn merge_resets_optional_keys() {
        let current = SessionInfoLike {
            id: "s".into(),
            details_pending: Some(true),
            relation: Some("fork".into()),
            branch: Some("b".into()),
            is_worktree: Some(true),
            title: Some("local title".into()),
        };
        let refreshed = SessionInfoLike { id: "s".into(), ..Default::default() };
        let merged = merge_catalog_row(&current, &refreshed);
        assert_eq!(merged.details_pending, None);
        assert_eq!(merged.relation, None);
        assert_eq!(merged.branch, None);
        assert_eq!(merged.is_worktree, None);
        // The locally applied title survives a row that does not carry one.
        assert_eq!(merged.title.as_deref(), Some("local title"));
        let refreshed = SessionInfoLike { id: "s".into(), title: Some("server title".into()), ..Default::default() };
        assert_eq!(merge_catalog_row(&current, &refreshed).title.as_deref(), Some("server title"));
        assert_eq!(MERGE_RESET_KEYS, ["detailsPending", "relation", "branch", "isWorktree"]);
    }
    #[test]
    fn reload_waits_for_the_summary() {
        let running = vec!["a".to_string()];
        let check = check_unlisted_running_sessions(true, false, &running, &[], &[]);
        assert!(!check.should_reload);
        // The flag is passed through while loading.
        let check = check_unlisted_running_sessions(true, true, &running, &[], &[]);
        assert!(check.next_checked_after_initial_load);
    }
    #[test]
    fn first_pass_checks_every_running_session() {
        let running = vec!["a".to_string(), "b".to_string()];
        let listed = vec!["a".to_string()];
        let check = check_unlisted_running_sessions(false, false, &running, &[], &listed);
        assert!(check.should_reload);
        assert!(check.next_checked_after_initial_load);
        let listed = vec!["a".to_string(), "b".to_string()];
        let check = check_unlisted_running_sessions(false, false, &running, &[], &listed);
        assert!(!check.should_reload);
    }
    #[test]
    fn later_passes_check_only_new_ones() {
        let running = vec!["a".to_string(), "b".to_string()];
        let listed = vec!["a".to_string(), "b".to_string()];
        let check = check_unlisted_running_sessions(false, true, &running, &[], &listed);
        assert!(!check.should_reload);
        let check = check_unlisted_running_sessions(false, true, &running, &["c".to_string()], &listed);
        assert!(check.should_reload);
    }
}
