//! Translated from pi-web lib/project-groups.ts.

use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, PartialEq)]
pub struct RecentProject {
    pub key: String,
    pub root: String,
}

#[derive(Clone, Debug)]
pub struct ProjectSession {
    pub id: String,
    pub key: String,
    pub root: String,
    pub modified: String,
}

pub fn get_recent_projects(sessions: &[ProjectSession]) -> Vec<RecentProject> {
    let mut latest: HashMap<String, (String, String)> = HashMap::new();
    for session in sessions {
        if session.root.is_empty() {
            continue;
        }
        let replace = latest.get(&session.key).is_none_or(|(_, modified)| session.modified > *modified);
        if replace {
            latest.insert(session.key.clone(), (session.root.clone(), session.modified.clone()));
        }
    }
    let mut projects: Vec<(String, String, String)> = latest
        .into_iter()
        .map(|(key, (root, modified))| (key, root, modified))
        .collect();
    projects.sort_by(|a, b| b.2.cmp(&a.2));
    projects.into_iter().map(|(key, root, _)| RecentProject { key, root }).collect()
}

pub fn get_project_activity(
    sessions: &[ProjectSession],
    running: &HashSet<String>,
    unread: &HashSet<String>,
) -> HashMap<String, (usize, usize)> {
    let mut counts: HashMap<String, (usize, usize)> = HashMap::new();
    for session in sessions {
        if session.key.is_empty() {
            continue;
        }
        let entry = counts.entry(session.key.clone()).or_default();
        if running.contains(&session.id) {
            entry.0 += 1;
        }
        if unread.contains(&session.id) {
            entry.1 += 1;
        }
    }
    counts
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn projects_match_source() {
        let sessions = vec![
            ProjectSession { id: "1".into(), key: "a".into(), root: "/a".into(), modified: "2026-01-01".into() },
            ProjectSession { id: "2".into(), key: "b".into(), root: "/b".into(), modified: "2026-01-02".into() },
        ];
        assert_eq!(get_recent_projects(&sessions)[0].key, "b");
    }
}
