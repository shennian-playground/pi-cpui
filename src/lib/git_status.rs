//! Translated from pi-web lib/git-status.ts.

use crate::lib::git_types::{GitFileStatusKind, GitStatusCode};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GitPorcelainEntry {
    pub path: String,
    pub original_path: Option<String>,
    pub index_status: String,
    pub worktree_status: String,
}

fn uses_rename_path(index_status: &str, worktree_status: &str) -> bool {
    matches!(index_status, "R" | "C") || matches!(worktree_status, "R" | "C")
}

/// `parseGitPorcelainV1`: NUL-separated records; a rename/copy reads the next
/// record as its original path.
pub fn parse_git_porcelain_v1(output: &str) -> Vec<GitPorcelainEntry> {
    let records: Vec<&str> = output.split('\0').collect();
    let mut entries = Vec::new();
    let mut index = 0usize;
    while index < records.len() {
        let record = records[index];
        if record.is_empty() || record.chars().count() < 4 || record.as_bytes().get(2) != Some(&b' ') {
            index += 1;
            continue;
        }
        let index_status = record[..1].to_string();
        let worktree_status = record[1..2].to_string();
        let mut entry = GitPorcelainEntry {
            path: record[3..].to_string(),
            original_path: None,
            index_status: index_status.clone(),
            worktree_status: worktree_status.clone(),
        };
        if uses_rename_path(&index_status, &worktree_status) {
            index += 1;
            entry.original_path = records.get(index).filter(|value| !value.is_empty()).map(|value| (*value).to_string());
        }
        entries.push(entry);
        index += 1;
    }
    entries
}

pub const CONFLICT_STATUSES: [&str; 7] = ["DD", "AU", "UD", "UA", "DU", "AA", "UU"];

/// `classifyGitStatus`: untracked, conflict, deleted, renamed, added, else modified.
pub fn classify_git_status(entry: &GitPorcelainEntry) -> (GitFileStatusKind, GitStatusCode) {
    let pair = format!("{}{}", entry.index_status, entry.worktree_status);
    if pair == "??" {
        return (GitFileStatusKind::Untracked, GitStatusCode::U);
    }
    if CONFLICT_STATUSES.contains(&pair.as_str()) || pair.contains('U') {
        return (GitFileStatusKind::Conflict, GitStatusCode::C);
    }
    if pair.contains('D') {
        return (GitFileStatusKind::Deleted, GitStatusCode::D);
    }
    if pair.contains('R') || pair.contains('C') {
        return (GitFileStatusKind::Renamed, GitStatusCode::R);
    }
    if pair.contains('A') {
        return (GitFileStatusKind::Added, GitStatusCode::A);
    }
    (GitFileStatusKind::Modified, GitStatusCode::M)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(index: &str, worktree: &str) -> GitPorcelainEntry {
        GitPorcelainEntry { path: "p".into(), original_path: None, index_status: index.into(), worktree_status: worktree.into() }
    }

    #[test]
    fn parses_space_separated_records() {
        let entries = parse_git_porcelain_v1(" M src/a.ts\0?? new.ts\0");
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].path, "src/a.ts");
        assert_eq!(entries[0].index_status, " ");
        assert_eq!(entries[0].worktree_status, "M");
        assert_eq!(entries[1].index_status, "?");
        assert_eq!(entries[1].path, "new.ts");
    }

    #[test]
    fn rename_reads_the_original_path_record() {
        let entries = parse_git_porcelain_v1("R  new.ts\0old.ts\0");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].path, "new.ts");
        assert_eq!(entries[0].original_path.as_deref(), Some("old.ts"));
    }

    #[test]
    fn malformed_records_are_skipped() {
        assert!(parse_git_porcelain_v1("").is_empty());
        assert!(parse_git_porcelain_v1("abc\0").is_empty());
        assert!(parse_git_porcelain_v1("ABxpath\0").is_empty());
    }

    #[test]
    fn classification_matches_source() {
        assert_eq!(classify_git_status(&entry("?", "?")), (GitFileStatusKind::Untracked, GitStatusCode::U));
        assert_eq!(classify_git_status(&entry("U", "U")), (GitFileStatusKind::Conflict, GitStatusCode::C));
        assert_eq!(classify_git_status(&entry("A", "U")), (GitFileStatusKind::Conflict, GitStatusCode::C));
        assert_eq!(classify_git_status(&entry(" ", "D")), (GitFileStatusKind::Deleted, GitStatusCode::D));
        assert_eq!(classify_git_status(&entry("R", " ")), (GitFileStatusKind::Renamed, GitStatusCode::R));
        assert_eq!(classify_git_status(&entry("C", " ")), (GitFileStatusKind::Renamed, GitStatusCode::R));
        assert_eq!(classify_git_status(&entry("A", " ")), (GitFileStatusKind::Added, GitStatusCode::A));
        assert_eq!(classify_git_status(&entry("M", " ")), (GitFileStatusKind::Modified, GitStatusCode::M));
        assert_eq!(classify_git_status(&entry(" ", "M")), (GitFileStatusKind::Modified, GitStatusCode::M));
    }
}
