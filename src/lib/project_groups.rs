//! Translated from pi-web lib/project-groups.ts, function by function:
//! `RecentProject` (`{ key, root }` — `key` the stable server-provided
//! identity used for comparison and map keys, `root` the original project path
//! used for display and filesystem operations), `getRecentProjects(sessions)`
//! (the latest session per `workspaceKeyOf(session)`, skips a session with no
//! `projectRoot ?? cwd`, replaces the entry when `session.modified` is greater
//! — the comparison is a plain string `>` — then sorts by `modified`
//! descending with `localeCompare` and maps to `{ key, root }`) and
//! `getProjectActivity(sessions, runningSessionIds, unreadSessionIds)` (counts
//! per stable key: a session with no key is skipped, an unknown key starts
//! `{ running: 0, unread: 0 }`, a running id increments `running`, an unread
//! id increments `unread`; a key with neither still gets an entry).
//!
//! TODO(untranslated): none — the module is grouping and sorting; the
//! `workspaceKeyOf` and `SessionInfo` shapes from lib/workspace-memory.ts and
//! lib/types.ts are other lines' files and are parameters here.

pub const MODULE: &str = "lib/project-groups.ts";

/// A project row: its stable key and the path it shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecentProject {
    pub key: String,
    pub root: String,
}

/// The three fields of a `SessionInfo` this module reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionLike {
    pub id: String,
    pub project_root: Option<String>,
    pub cwd: Option<String>,
    pub modified: String,
}

impl SessionLike {
    /// `session.projectRoot ?? session.cwd`.
    pub fn project_root(&self) -> Option<&str> {
        self.project_root.as_deref().or(self.cwd.as_deref())
    }
}

/// The project an entry belongs to: the latest `modified` per key, then sorted
/// newest first (by `localeCompare`, i.e. plain string order here) and mapped
/// to `{ key, root }`.
pub fn get_recent_projects(
    sessions: &[SessionLike],
    workspace_key_of: impl Fn(&SessionLike) -> Option<String>,
) -> Vec<RecentProject> {
    let mut latest: Vec<(String, String, String)> = Vec::new();
    for session in sessions {
        let Some(root) = session.project_root() else {
            continue;
        };
        if root.is_empty() {
            continue;
        }
        let Some(key) = workspace_key_of(session) else {
            continue;
        };
        match latest.iter_mut().find(|(known, _, _)| *known == key) {
            Some(entry) => {
                if session.modified > entry.2 {
                    entry.1 = root.to_string();
                    entry.2 = session.modified.clone();
                }
            }
            None => latest.push((key, root.to_string(), session.modified.clone())),
        }
    }
    latest.sort_by(|a, b| b.2.cmp(&a.2));
    latest
        .into_iter()
        .map(|(key, root, _)| RecentProject { key, root })
        .collect()
}

/// One project's activity counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ProjectActivity {
    pub running: u64,
    pub unread: u64,
}

/// `getProjectActivity`: per stable key, the number of running and unread
/// sessions. A session with no key is skipped; a key with no running or unread
/// session still gets a zeroed entry.
pub fn get_project_activity(
    sessions: &[SessionLike],
    running_session_ids: &[String],
    unread_session_ids: &[String],
    workspace_key_of: impl Fn(&SessionLike) -> Option<String>,
) -> Vec<(String, ProjectActivity)> {
    let mut counts: Vec<(String, ProjectActivity)> = Vec::new();
    for session in sessions {
        let Some(key) = workspace_key_of(session) else {
            continue;
        };
        if key.is_empty() {
            continue;
        }
        let index = match counts.iter().position(|(known, _)| *known == key) {
            Some(index) => index,
            None => {
                counts.push((key.clone(), ProjectActivity::default()));
                counts.len() - 1
            }
        };
        if running_session_ids.iter().any(|id| id == &session.id) {
            counts[index].1.running += 1;
        }
        if unread_session_ids.iter().any(|id| id == &session.id) {
            counts[index].1.unread += 1;
        }
    }
    counts
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(id: &str, root: Option<&str>, cwd: Option<&str>, modified: &str) -> SessionLike {
        SessionLike {
            id: id.to_string(),
            project_root: root.map(|root| root.to_string()),
            cwd: cwd.map(|cwd| cwd.to_string()),
            modified: modified.to_string(),
        }
    }

    fn key_of(session: &SessionLike) -> Option<String> {
        session.project_root().map(|root| root.to_lowercase())
    }

    #[test]
    fn the_latest_session_per_project_wins() {
        let sessions = vec![
            session("s1", Some("/repo"), None, "2026-01-01"),
            session("s2", Some("/repo"), None, "2026-01-03"),
            session("s3", Some("/other"), None, "2026-01-02"),
        ];
        let recent = get_recent_projects(&sessions, key_of);
        assert_eq!(recent.len(), 2);
        // Newest first.
        assert_eq!(recent[0].key, "/repo");
        assert_eq!(recent[1].key, "/other");
        // The root of the newest session of that project.
        assert_eq!(recent[0].root, "/repo");
    }

    #[test]
    fn a_session_without_a_path_is_skipped() {
        let sessions = vec![
            session("s1", None, None, "2026-01-01"),
            session("s2", None, Some("/cwd"), "2026-01-02"),
        ];
        let recent = get_recent_projects(&sessions, key_of);
        assert_eq!(recent.len(), 1);
        assert_eq!(recent[0].root, "/cwd");
    }

    #[test]
    fn a_project_root_beats_the_cwd() {
        let sessions = vec![session("s1", Some("/root"), Some("/cwd"), "2026-01-01")];
        let recent = get_recent_projects(&sessions, key_of);
        assert_eq!(recent[0].root, "/root");
    }

    #[test]
    fn the_activity_counts_per_key() {
        let sessions = vec![
            session("s1", Some("/repo"), None, "2026-01-01"),
            session("s2", Some("/repo"), None, "2026-01-02"),
            session("s3", Some("/other"), None, "2026-01-03"),
        ];
        let activity = get_project_activity(
            &sessions,
            &["s1".to_string()],
            &["s1".to_string(), "s2".to_string()],
            key_of,
        );
        let repo = activity
            .iter()
            .find(|(key, _)| key == "/repo")
            .unwrap()
            .1;
        assert_eq!(repo.running, 1);
        assert_eq!(repo.unread, 2);
        // A project with neither running nor unread sessions still gets an entry.
        let other = activity
            .iter()
            .find(|(key, _)| key == "/other")
            .unwrap()
            .1;
        assert_eq!(other, ProjectActivity::default());
    }

    #[test]
    fn a_session_with_no_key_is_not_counted() {
        let sessions = vec![session("s1", None, None, "2026-01-01")];
        let activity = get_project_activity(&sessions, &["s1".to_string()], &[], key_of);
        assert!(activity.is_empty());

        // A key that is an empty string is skipped too.
        let sessions = vec![session("s1", Some(""), None, "2026-01-01")];
        let activity = get_project_activity(
            &sessions,
            &[],
            &[],
            |_| Some(String::new()),
        );
        assert!(activity.is_empty());
    }
}

#[cfg(test)]
mod project_groups_depth_tests {
    use super::*;

    fn session(id: &str, root: Option<&str>, cwd: Option<&str>, modified: &str) -> SessionLike {
        SessionLike {
            id: id.to_string(),
            project_root: root.map(|root| root.to_string()),
            cwd: cwd.map(|cwd| cwd.to_string()),
            modified: modified.to_string(),
        }
    }

    fn key_of(session: &SessionLike) -> Option<String> {
        session.project_root().map(|root| root.to_lowercase())
    }

    #[test]
    fn equal_modified_keeps_the_first_root_and_later_greater_replaces() {
        let sessions = vec![
            session("s1", Some("/Repo"), None, "2026-01-02"),
            session("s2", Some("/repo2"), None, "2026-01-02"),
            session("s3", Some("/repo3"), None, "2026-01-01"),
        ];
        let recent = get_recent_projects(&sessions, key_of);
        assert_eq!(recent.len(), 3); assert_eq!(recent[0], RecentProject { key: "/repo".into(), root: "/Repo".into() });
    }

    #[test]
    fn empty_roots_and_keys_follow_source_guards() {
        // Empty root is falsy in JS and skipped.
        let sessions = vec![
            session("s1", Some(""), Some("/fallback"), "2026-01-01"),
            session("s2", None, Some(""), "2026-01-02"),
        ];
        // `project_root ?? cwd` keeps Some("") (nullish coalescing), so both
        // roots are empty and skipped.
        assert!(get_recent_projects(&sessions, key_of).is_empty());
        // getRecentProjects keeps an empty workspace key (Map accepts "").
        let sessions = vec![session("s1", Some("/repo"), None, "2026-01-01")];
        let recent = get_recent_projects(&sessions, |_| Some(String::new()));
        assert_eq!(recent, vec![RecentProject { key: String::new(), root: "/repo".into() }]);
        // getProjectActivity skips an empty key (`if (!key) continue`).
        let activity = get_project_activity(&sessions, &[], &[], |_| Some(String::new()));
        assert!(activity.is_empty());
    }

    #[test]
    fn activity_counts_duplicate_ids_once_per_session_and_keeps_zero_entries() {
        let sessions = vec![
            session("s1", Some("/a"), None, "1"),
            session("s1", Some("/a"), None, "2"),
            session("s2", Some("/b"), None, "3"),
        ];
        let activity = get_project_activity(
            &sessions,
            &["s1".to_string()],
            &["s1".to_string(), "s1".to_string()],
            key_of,
        );
        assert_eq!(
            activity,
            vec![
                ("/a".to_string(), ProjectActivity { running: 2, unread: 2 }),
                ("/b".to_string(), ProjectActivity { running: 0, unread: 0 }),
            ]
        );
    }
}
