//! Translated from pi-web lib/session-delete.ts, function by function, as far as it
//! is not the file system.
//!
//! Deleting session files: `DELETE /api/sessions/[id]` (a row's Delete) and
//! `POST /api/sessions/delete` (a project group's "Delete all sessions"). Each named
//! session goes with every subagent session below it, persisted or live. A session
//! left behind whose header names a deleted one as its parent is re-pointed at the
//! nearest ancestor still there (`parentSession` is display metadata only, so the
//! rewrite is safe). Open wrappers are shut down, subagents before their parents,
//! before the files go; then the pins and archive times of every deleted id are
//! forgotten.
//!
//! One call lists the catalogue and reads each folder once, however many sessions it
//! deletes: a project's hundreds of sessions deleted one request each would read every
//! file of the folder once per session.

use std::collections::HashMap;

use crate::lib::session_path::{session_path_key, PathPlatform};

/// `MAX_SESSION_DELETE_IDS`: most ids one `POST /api/sessions/delete` takes; the
/// sidebar sends a bigger project in parts.
pub const MAX_SESSION_DELETE_IDS: usize = 500;

/// `SessionDeleteResult`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SessionDeleteResult {
    /// Every session removed: the named ones and the subagent sessions below them.
    pub deleted: Vec<String>,
    /// Named ids with neither a file nor a cached path.
    pub missing: Vec<String>,
    /// Named ids kept because a session of theirs runs (`keepRunning` only).
    pub running: Vec<String>,
}

/// `addChild()`: the subagent sessions below a parent, in the order they are seen.
pub fn add_child(
    children_by_parent: &mut HashMap<String, Vec<String>>,
    parent_id: &str,
    child_id: &str,
) {
    children_by_parent
        .entry(parent_id.to_string())
        .or_default()
        .push(child_id.to_string());
}

/// The named sessions that have a file, in the order the request lists them, and the
/// ids that have none (`new Set(ids)` dedupes them).
pub fn delete_targets(
    ids: &[String],
    resolve_session_path: impl Fn(&str) -> Option<String>,
) -> (Vec<(String, String)>, Vec<String>) {
    let mut seen: Vec<String> = Vec::new();
    let mut targets: Vec<(String, String)> = Vec::new();
    let mut missing: Vec<String> = Vec::new();
    for id in ids {
        if seen.contains(id) {
            continue;
        }
        seen.push(id.clone());
        match resolve_session_path(id) {
            Some(path) => targets.push((id.clone(), path)),
            None => missing.push(id.clone()),
        }
    }
    (targets, missing)
}

/// What one call deletes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeletePlan {
    /// The ids to delete, in the order the source records them: each family's
    /// subagent sessions before their parent.
    pub deleted_session_ids: Vec<String>,
    /// Named ids kept because a session of theirs runs (`keepRunning` only).
    pub running: Vec<String>,
}

/// The families of `targets`, children before their parents, as
/// `deleteSessions()` builds them. With `keep_running`, a named session is left alone
/// when it or a subagent below it runs: a bulk delete the user confirmed a moment ago
/// must not stop a run that started since.
pub fn plan_delete_families(
    targets: &[String],
    children_by_parent: &HashMap<String, Vec<String>>,
    running_ids: &[String],
    keep_running: bool,
) -> DeletePlan {
    let running: Vec<String> = if keep_running {
        running_ids.to_vec()
    } else {
        Vec::new()
    };
    let mut plan = DeletePlan::default();
    for id in targets {
        if plan.deleted_session_ids.contains(id) {
            continue;
        }
        let mut family: Vec<String> = Vec::new();
        let mut seen: Vec<String> = Vec::new();
        fn visit(
            session_id: &str,
            children_by_parent: &HashMap<String, Vec<String>>,
            deleted: &[String],
            seen: &mut Vec<String>,
            family: &mut Vec<String>,
        ) {
            if seen.iter().any(|id| id == session_id)
                || deleted.iter().any(|id| id == session_id)
            {
                return;
            }
            seen.push(session_id.to_string());
            if let Some(children) = children_by_parent.get(session_id) {
                for child_id in children {
                    visit(child_id, children_by_parent, deleted, seen, family);
                }
            }
            family.push(session_id.to_string());
        }
        visit(
            id,
            children_by_parent,
            &plan.deleted_session_ids,
            &mut seen,
            &mut family,
        );
        if family.iter().any(|session_id| running.contains(session_id)) {
            plan.running.push(id.clone());
            continue;
        }
        plan.deleted_session_ids.extend(family);
    }
    plan
}

/// `survivingParent()`: a session left behind whose parent goes is re-attached to the
/// nearest ancestor that stays (cascade re-parent). `read_parent_session` reads a
/// deleted file's header for its `parentSession` — a subagent's file may be gone
/// already, and then it re-attaches nothing.
pub fn surviving_parent(
    start: Option<&str>,
    deleted_path_keys: &HashMap<String, String>,
    parent_path_by_key: &mut HashMap<String, Option<String>>,
    platform: PathPlatform,
    read_parent_session: impl Fn(&str) -> Option<String>,
) -> Option<String> {
    let mut seen: Vec<String> = Vec::new();
    let mut current = start.map(str::to_string);
    while let Some(path) = current {
        let key = session_path_key(&path, platform);
        let Some(deleted_path) = deleted_path_keys.get(&key) else {
            return Some(path);
        };
        if seen.contains(&key) {
            return None;
        }
        seen.push(key.clone());
        if !parent_path_by_key.contains_key(&key) {
            let parent = read_parent_session(deleted_path);
            parent_path_by_key.insert(key.clone(), parent);
        }
        current = parent_path_by_key.get(&key).cloned().flatten();
    }
    None
}

/// Whether a file left behind needs the header rewrite: it names a deleted session as
/// its parent.
pub fn needs_reparent(
    child_parent: Option<&str>,
    deleted_path_keys: &HashMap<String, String>,
    platform: PathPlatform,
) -> bool {
    child_parent
        .is_some_and(|parent| deleted_path_keys.contains_key(&session_path_key(parent, platform)))
}

/// `SUBAGENT_META_TYPE`, whose home is `subagents.rs`.
pub use crate::lib::subagents::SUBAGENT_META_TYPE;

// TODO(untranslated): the file work of `deleteSessions()` — `readdirSync`,
// `readFileSync`, `JSON.parse` of a header and of each entry, the header's
// `parentSession` rewrite, the subagent meta entry's `parentSessionId`/
// `parentSessionPath` rewrite, `writeSessionFileAtomicSync` and `unlinkSync`, plus
// `resolveSessionPath`/`listAllSessions`/`mergeSessionLists`/`getRpcSessionInfos`
// (session-reader.ts), `abortSubagent`/`getRpcSession`/`getRunningRpcSessionIds`
// (rpc-manager.ts), `invalidate*Cache`, `forgetSessionUiState` (session-ui-state.ts)
// and `errorMessage` (errors.ts). The families, their order, the re-parenting walk and
// the `ENOENT`-only tolerance are above; the host reads, rewrites and unlinks.

#[cfg(test)]
mod tests {
    use super::*;

    fn children(pairs: &[(&str, &str)]) -> HashMap<String, Vec<String>> {
        let mut children: HashMap<String, Vec<String>> = HashMap::new();
        for (parent, child) in pairs {
            add_child(&mut children, parent, child);
        }
        children
    }

    fn ids(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn a_target_without_a_file_is_missing() {
        let (targets, missing) = delete_targets(&ids(&["a", "b", "a"]), |id| {
            (id == "a").then(|| format!("/s/{}.jsonl", id))
        });
        assert_eq!(targets, vec![("a".to_string(), "/s/a.jsonl".to_string())]);
        assert_eq!(missing, vec!["b".to_string()]);
        assert_eq!(MAX_SESSION_DELETE_IDS, 500);
    }

    #[test]
    fn a_family_deletes_its_subagents_before_its_parent() {
        // root <- child <- grandchild, root <- second
        let children_by_parent = children(&[("root", "child"), ("child", "grand"), ("root", "second")]);
        let plan = plan_delete_families(&ids(&["root"]), &children_by_parent, &[], false);
        assert_eq!(
            plan.deleted_session_ids,
            ids(&["grand", "child", "second", "root"])
        );
        assert!(plan.running.is_empty());
    }

    #[test]
    fn a_second_target_already_deleted_is_skipped() {
        let children_by_parent = children(&[("root", "child")]);
        let plan = plan_delete_families(&ids(&["root", "child", "other"]), &children_by_parent, &[], false);
        assert_eq!(
            plan.deleted_session_ids,
            ids(&["child", "root", "other"])
        );
    }

    #[test]
    fn a_running_family_is_kept_whole() {
        let children_by_parent = children(&[("root", "child"), ("other", "nested")]);
        let plan = plan_delete_families(
            &ids(&["root", "other"]),
            &children_by_parent,
            &["nested".to_string()],
            true,
        );
        assert_eq!(plan.deleted_session_ids, ids(&["child", "root"]));
        assert_eq!(plan.running, ids(&["other"]));
        // Without `keepRunning`, the run is no reason to keep anything.
        let all = plan_delete_families(
            &ids(&["root", "other"]),
            &children_by_parent,
            &["nested".to_string()],
            false,
        );
        assert_eq!(
            all.deleted_session_ids,
            ids(&["child", "root", "nested", "other"])
        );
        assert!(all.running.is_empty());
    }

    #[test]
    fn a_cycle_of_parents_ends_the_walk() {
        let deleted_path_keys: HashMap<String, String> = [
            ("/s/a.jsonl".to_string(), "/s/a.jsonl".to_string()),
            ("/s/b.jsonl".to_string(), "/s/b.jsonl".to_string()),
        ]
        .into_iter()
        .collect();
        let mut parent_path_by_key: HashMap<String, Option<String>> = HashMap::new();
        // a's parent is b, b's parent is a.
        let surviving = surviving_parent(
            Some("/s/a.jsonl"),
            &deleted_path_keys,
            &mut parent_path_by_key,
            PathPlatform::Posix,
            |path| {
                Some(match path {
                    "/s/a.jsonl" => "/s/b.jsonl".to_string(),
                    _ => "/s/a.jsonl".to_string(),
                })
            },
        );
        assert_eq!(surviving, None);
    }

    #[test]
    fn a_surviving_parent_is_the_nearest_ancestor_left() {
        let deleted_path_keys: HashMap<String, String> = [
            ("/s/mid.jsonl".to_string(), "/s/mid.jsonl".to_string()),
            ("/s/leaf.jsonl".to_string(), "/s/leaf.jsonl".to_string()),
        ]
        .into_iter()
        .collect();
        let mut parent_path_by_key: HashMap<String, Option<String>> = HashMap::new();
        let surviving = surviving_parent(
            Some("/s/leaf.jsonl"),
            &deleted_path_keys,
            &mut parent_path_by_key,
            PathPlatform::Posix,
            |path| match path {
                "/s/leaf.jsonl" => Some("/s/mid.jsonl".to_string()),
                _ => Some("/s/root.jsonl".to_string()),
            },
        );
        assert_eq!(surviving.as_deref(), Some("/s/root.jsonl"));
        // Nothing left at all: the walk ends with no parent.
        let mut only_deleted: HashMap<String, Option<String>> = HashMap::new();
        assert_eq!(
            surviving_parent(
                Some("/s/leaf.jsonl"),
                &deleted_path_keys,
                &mut only_deleted,
                PathPlatform::Posix,
                |_| None
            ),
            None
        );
        // A parent that is not deleted is returned as it is, without a read.
        assert_eq!(
            surviving_parent(
                Some("/s/root.jsonl"),
                &deleted_path_keys,
                &mut HashMap::new(),
                PathPlatform::Posix,
                |_| panic!("the file is not read")
            )
            .as_deref(),
            Some("/s/root.jsonl")
        );
        assert_eq!(
            surviving_parent(
                None,
                &deleted_path_keys,
                &mut HashMap::new(),
                PathPlatform::Posix,
                |_| None
            ),
            None
        );
    }

    #[test]
    fn only_a_file_whose_parent_went_needs_a_rewrite() {
        let deleted_path_keys: HashMap<String, String> =
            [("/s/gone.jsonl".to_string(), "/s/gone.jsonl".to_string())]
                .into_iter()
                .collect();
        assert!(needs_reparent(
            Some("/s/gone.jsonl"),
            &deleted_path_keys,
            PathPlatform::Posix
        ));
        assert!(!needs_reparent(
            Some("/s/kept.jsonl"),
            &deleted_path_keys,
            PathPlatform::Posix
        ));
        assert!(!needs_reparent(None, &deleted_path_keys, PathPlatform::Posix));
        assert_eq!(SUBAGENT_META_TYPE, "pi-web:subagent");
    }
}

#[cfg(test)]
mod session_delete_depth_tests {
    use super::*;

    fn ids(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn a_missing_target_is_listed_once_in_request_order() {
        let (targets, missing) = delete_targets(
            &ids(&["b", "a", "b", "c", "a", "d"]),
            |id| (id == "a" || id == "d").then(|| format!("/s/{id}.jsonl")),
        );
        assert_eq!(
            targets,
            vec![
                ("a".to_string(), "/s/a.jsonl".to_string()),
                ("d".to_string(), "/s/d.jsonl".to_string())
            ]
        );
        assert_eq!(missing, ids(&["b", "c"]));
    }

    #[test]
    fn a_family_with_no_children_is_its_target_alone() {
        let plan = plan_delete_families(&ids(&["solo"]), &HashMap::new(), &[], false);
        assert_eq!(plan.deleted_session_ids, ids(&["solo"]));
        assert!(plan.running.is_empty());
        assert!(plan_delete_families(&[], &HashMap::new(), &[], true)
            .deleted_session_ids
            .is_empty());
    }

    #[test]
    fn a_shared_child_is_deleted_only_under_its_first_family() {
        let mut children: HashMap<String, Vec<String>> = HashMap::new();
        add_child(&mut children, "a", "shared");
        add_child(&mut children, "b", "shared");
        let plan = plan_delete_families(&ids(&["a", "b"]), &children, &[], false);
        // `a` visits shared and a; `b` then sees shared already deleted.
        assert_eq!(plan.deleted_session_ids, ids(&["shared", "a", "b"]));
    }

    #[test]
    fn a_running_descendant_keeps_the_whole_family_even_when_named_last() {
        let mut children: HashMap<String, Vec<String>> = HashMap::new();
        add_child(&mut children, "parent", "child");
        add_child(&mut children, "child", "grandchild");
        let plan = plan_delete_families(
            &ids(&["parent"]),
            &children,
            &["grandchild".to_string()],
            true,
        );
        assert!(plan.deleted_session_ids.is_empty());
        assert_eq!(plan.running, ids(&["parent"]));
        // The same ids without `keepRunning` all go.
        let plan = plan_delete_families(
            &ids(&["parent"]),
            &children,
            &["grandchild".to_string()],
            false,
        );
        assert_eq!(
            plan.deleted_session_ids,
            ids(&["grandchild", "child", "parent"])
        );
    }

    #[test]
    fn the_parent_walk_reads_each_deleted_file_at_most_once() {
        let deleted: HashMap<String, String> = [
            ("/s/a".to_string(), "/s/a".to_string()),
            ("/s/b".to_string(), "/s/b".to_string()),
        ]
        .into_iter()
        .collect();
        let mut cache: HashMap<String, Option<String>> = HashMap::new();
        let calls = std::cell::Cell::new(0);
        let read = |path: &str| {
            calls.set(calls.get() + 1);
            match path {
                "/s/a" => Some("/s/b".to_string()),
                _ => Some("/s/keep".to_string()),
            }
        };
        assert_eq!(
            surviving_parent(Some("/s/a"), &deleted, &mut cache, PathPlatform::Posix, read)
                .as_deref(),
            Some("/s/keep")
        );
        assert_eq!(calls.get(), 2);
        // A second walk reuses the cached parent and reads nothing.
        assert_eq!(
            surviving_parent(Some("/s/a"), &deleted, &mut cache, PathPlatform::Posix, |_| {
                panic!("cached")
            })
            .as_deref(),
            Some("/s/keep")
        );
    }

    #[test]
    fn only_a_parent_that_is_in_the_deleted_key_map_needs_a_rewrite() {
        let deleted: HashMap<String, String> = [("/s/x".to_string(), "/s/REAL".to_string())]
            .into_iter()
            .collect();
        assert!(needs_reparent(
            Some("/s/x"),
            &deleted,
            PathPlatform::Posix
        ));
        // The key map's value is the real path; only the key is matched.
        assert!(!needs_reparent(
            Some("/s/REAL"),
            &deleted,
            PathPlatform::Posix
        ));
    }
}
