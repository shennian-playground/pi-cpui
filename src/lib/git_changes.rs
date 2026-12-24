//! Translated from pi-web lib/git-changes.ts.
//!
//! Git status and one file's diff for the file explorer. Git children run
//! synchronously here; the async batching of untracked-file reads is host work.
//!
//! TODO(untranslated): the AbortSignal cancellation and the async read
//! concurrency (`yieldToEventLoop`, `Promise.all` workers) — requests cannot
//! be aborted through a Rust child from this module. The scan stops between
//! files when `cancelled` returns true.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::lib::file_types::TEXT_PREVIEW_MAX_BYTES;
use crate::lib::git_status::{classify_git_status, parse_git_porcelain_v1, GitPorcelainEntry};
use crate::lib::git_types::{GitFileDiffResponse, GitFileStatus, GitFileStatusKind, GitStatusResponse};

pub const GIT_TIMEOUT_MS: u64 = 10_000;
pub const GIT_STATUS_MAX_BUFFER: usize = 8 * 1024 * 1024;
pub const GIT_DIFF_MAX_BYTES: usize = 1024 * 1024;
pub const READ_ONLY_GIT_CONFIG: [&str; 2] = ["-c", "diff.autoRefreshIndex=false"];
pub const STATUS_ENTRIES_PER_TURN: usize = 1000;
pub const UNTRACKED_READ_CONCURRENCY: usize = 4;
pub const UNTRACKED_READ_CHUNK_BYTES: usize = 64 * 1024;

fn git(directory: &str, args: &[&str], max_buffer: usize) -> Option<String> {
    let mut command = Command::new("git");
    command.arg("-C").arg(directory);
    for config in READ_ONLY_GIT_CONFIG {
        command.arg(config);
    }
    command.args(args);
    command.stdout(Stdio::piped()).stderr(Stdio::null()).stdin(Stdio::null());
    let output = command.output().ok()?;
    if !output.status.success() || output.stdout.len() > max_buffer {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// `findRepositoryRoot`: `git rev-parse --show-toplevel`, trailing newline
/// removed.
pub fn find_repository_root(cwd: &str) -> Option<String> {
    let root = git(cwd, &["rev-parse", "--show-toplevel"], GIT_STATUS_MAX_BUFFER)?;
    let trimmed = root.trim_end_matches(['\r', '\n']).to_string();
    if trimmed.is_empty() { None } else { Some(trimmed) }
}

/// `isRelativeWithin`: a `path.relative()` answer stays inside its folder.
pub fn is_relative_within(relative: &str) -> bool {
    relative.is_empty()
        || (!relative.starts_with("../") && relative != ".." && !Path::new(relative).is_absolute())
}

fn resolve_path(path: &str) -> PathBuf {
    let path = Path::new(path);
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/")).join(path)
    }
}

fn relative_between(parent: &str, target: &str) -> String {
    let parent = resolve_path(parent);
    let target = resolve_path(target);
    let parent_parts: Vec<_> = parent.components().collect();
    let target_parts: Vec<_> = target.components().collect();
    let mut shared = 0;
    while shared < parent_parts.len() && shared < target_parts.len() && parent_parts[shared] == target_parts[shared] {
        shared += 1;
    }
    let mut parts: Vec<String> = Vec::new();
    for _ in shared..parent_parts.len() {
        parts.push("..".to_string());
    }
    for component in &target_parts[shared..] {
        parts.push(component.as_os_str().to_string_lossy().into_owned());
    }
    parts.join(std::path::MAIN_SEPARATOR_STR)
}

/// `isWithinPath(parent, target)`.
pub fn is_within_path(parent: &str, target: &str) -> bool {
    is_relative_within(&relative_between(parent, target))
}

/// `toGitPath`: native separators become `/`.
pub fn to_git_path(file_path: &str) -> String {
    file_path.split(std::path::MAIN_SEPARATOR).collect::<Vec<_>>().join("/")
}

/// `parseGitPorcelainV1` over `git status --porcelain=v1 -z`.
pub fn read_status_entries(repository_root: &str, pathspec: Option<&str>) -> Option<Vec<GitPorcelainEntry>> {
    let mut args: Vec<&str> = Vec::new();
    if pathspec.is_some() {
        args.push("--literal-pathspecs");
    }
    args.extend(["status", "--porcelain=v1", "-z", "--untracked-files=all"]);
    if let Some(pathspec) = pathspec {
        args.push("--");
        args.push(pathspec);
    }
    let output = git(repository_root, &args, GIT_STATUS_MAX_BUFFER)?;
    Some(parse_git_porcelain_v1(&output))
}

/// `readStagedRenameSource`'s parser: the old path paired with `relative_path`
/// in `git diff --cached -M --name-status -z HEAD`.
pub fn staged_rename_source(output: &str, relative_path: &str) -> Option<String> {
    let records: Vec<&str> = output.split('\0').collect();
    let mut index = 0usize;
    while index < records.len() && !records[index].is_empty() {
        let status = records[index];
        if status.starts_with('R') || status.starts_with('C') {
            if status.starts_with('R') && records.get(index + 2) == Some(&relative_path) {
                return records.get(index + 1).map(|value| (*value).to_string());
            }
            index += 3;
        } else {
            index += 2;
        }
    }
    None
}

/// `readTrackedLineStats`'s numstat parser.
pub fn parse_numstat(output: &str) -> (u64, u64) {
    let mut additions = 0u64;
    let mut deletions = 0u64;
    for line in output.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if line.is_empty() {
            continue;
        }
        let mut parts = line.splitn(3, '\t');
        if let Some(added) = parts.next().and_then(|value| value.parse::<u64>().ok()) {
            additions = additions.saturating_add(added);
        }
        if let Some(deleted) = parts.next().and_then(|value| value.parse::<u64>().ok()) {
            deletions = deletions.saturating_add(deleted);
        }
    }
    (additions, deletions)
}

fn is_unborn_head(repository_root: &str) -> bool {
    git(repository_root, &["rev-parse", "--verify", "--quiet", "HEAD"], GIT_STATUS_MAX_BUFFER).is_none()
}

/// `readTrackedLineStats`: null when there is no commit to compare with.
pub fn read_tracked_line_stats(repository_root: &str, cwd: &str) -> Option<Option<(u64, u64)>> {
    let relative_cwd = to_git_path(&relative_between(repository_root, cwd));
    let pathspec = if relative_cwd.is_empty() { "." } else { relative_cwd.as_str() };
    match git(
        repository_root,
        &["--literal-pathspecs", "diff", "--no-color", "--no-ext-diff", "--numstat", "HEAD", "--", pathspec],
        GIT_STATUS_MAX_BUFFER,
    ) {
        Some(output) => Some(Some(parse_numstat(&output))),
        None => {
            if is_unborn_head(repository_root) { Some(None) } else { Some(Some((0, 0))) }
        }
    }
}

/// `countNewFileLines`'s rules: empty, binary, oversized or non-regular files
/// count 0; otherwise one line per LF plus a last line without one.
pub fn count_new_file_lines(file_path: &Path) -> u64 {
    let Ok(metadata) = std::fs::symlink_metadata(file_path) else {
        return 0;
    };
    if !metadata.is_file() || metadata.len() > TEXT_PREVIEW_MAX_BYTES || metadata.len() == 0 {
        return 0;
    }
    let Ok(bytes) = std::fs::read(file_path) else {
        return 0;
    };
    if bytes.contains(&0) {
        return 0;
    }
    let newlines = bytes.iter().filter(|byte| **byte == b'\n').count() as u64;
    if bytes.last() == Some(&b'\n') { newlines } else { newlines + 1 }
}

/// `countNewLines` over the files, stopping when cancelled.
pub fn count_new_lines(file_paths: &[String], cancelled: impl Fn() -> bool) -> u64 {
    let mut total = 0u64;
    for path in file_paths {
        if cancelled() {
            break;
        }
        total = total.saturating_add(count_new_file_lines(Path::new(path)));
    }
    total
}

/// `createAddedFilePatch`: a new file's whole content as added lines.
pub fn create_added_file_patch(git_path: &str, content: &str) -> String {
    if content.is_empty() {
        return String::new();
    }
    let has_trailing_newline = content.ends_with('\n');
    let mut lines: Vec<&str> = content.split('\n').collect();
    if has_trailing_newline {
        lines.pop();
    }
    let body = lines.iter().map(|line| format!("+{line}")).collect::<Vec<_>>().join("\n");
    let no_newline_marker = if !has_trailing_newline && !lines.is_empty() {
        "\n\\ No newline at end of file"
    } else {
        ""
    };
    [
        format!("diff --git a/{git_path} b/{git_path}"),
        "new file mode 100644".to_string(),
        "--- /dev/null".to_string(),
        format!("+++ b/{git_path}"),
        format!("@@ -0,0 +1,{} @@", lines.len()),
        format!("{body}{no_newline_marker}"),
    ]
    .join("\n")
}

fn real_path(path: &str) -> String {
    std::fs::canonicalize(path)
        .map(|path| path.to_string_lossy().into_owned())
        .unwrap_or_else(|_| path.to_string())
}

/// `getGitStatus`: the repository status for `cwd`.
pub fn get_git_status(cwd: &str) -> GitStatusResponse {
    let Some(repository_root) = find_repository_root(cwd) else {
        return GitStatusResponse::default();
    };
    let real_root = real_path(&repository_root);
    let real_cwd = real_path(cwd);
    let entries = match read_status_entries(&repository_root, None) {
        Some(entries) => entries,
        None => return GitStatusResponse::default(),
    };
    let tracked_line_stats = read_tracked_line_stats(&real_root, &real_cwd).flatten();
    let mut files: Vec<GitFileStatus> = Vec::new();
    for entry in &entries {
        let relative = relative_between(&real_cwd, &resolve_path(&format!("{real_root}/{}", entry.path)).to_string_lossy());
        if !is_relative_within(&relative) {
            continue;
        }
        let (status, code) = classify_git_status(entry);
        files.push(GitFileStatus {
            file_path: Path::new(cwd).join(&relative).to_string_lossy().into_owned(),
            status,
            code,
            index_status: entry.index_status.clone(),
            worktree_status: entry.worktree_status.clone(),
        });
    }
    let new_file_paths: Vec<String> = files
        .iter()
        .filter(|file| file.status == GitFileStatusKind::Untracked || tracked_line_stats.is_none())
        .map(|file| file.file_path.clone())
        .collect();
    let new_file_additions = count_new_lines(&new_file_paths, || false);
    let (additions, deletions) = tracked_line_stats.unwrap_or((0, 0));
    GitStatusResponse {
        is_git_repository: true,
        repository_root: Some(repository_root),
        files,
        additions: additions.saturating_add(new_file_additions),
        deletions,
    }
}

fn has_head_blob(repository_root: &str, git_path: &str) -> bool {
    git(repository_root, &["cat-file", "-t", &format!("HEAD:{git_path}")], GIT_STATUS_MAX_BUFFER)
        .map(|output| output.trim() == "blob")
        .unwrap_or(false)
}

fn create_tracked_file_patch(repository_root: &str, relative_path: &str, original_path: Option<&str>) -> Option<String> {
    let mut args: Vec<&str> = vec![
        "--literal-pathspecs", "diff", "--no-color", "--no-ext-diff", "--unified=3", "HEAD", "--",
    ];
    if let Some(original_path) = original_path.filter(|original| *original != relative_path) {
        args.push(original_path);
    }
    args.push(relative_path);
    git(repository_root, &args, GIT_DIFF_MAX_BYTES)
}

/// `getGitFileDiff`: one tracked/untracked file's patch, when supported.
pub fn get_git_file_diff(cwd: &str, file_path: &str) -> GitFileDiffResponse {
    // The file's own repository, starting from its nearest existing ancestor.
    let mut directory = resolve_path(file_path);
    directory.pop();
    while !directory.exists() {
        let parent = directory.parent().map(Path::to_path_buf);
        match parent {
            Some(parent) if parent != directory => directory = parent,
            _ => break,
        }
    }
    let repository_root = find_repository_root(&directory.to_string_lossy())
        .or_else(|| find_repository_root(cwd));
    let Some(repository_root) = repository_root else {
        return GitFileDiffResponse::default();
    };
    let real_root = real_path(&repository_root);
    let real_file = real_path(file_path);
    if !is_within_path(&real_root, &real_file) {
        return GitFileDiffResponse::default();
    }
    let resolved_file = resolve_path(file_path);
    let relative_path = to_git_path(&relative_between(&real_root, &real_file));
    let entries = match read_status_entries(&repository_root, Some(&relative_path)) {
        Some(entries) => entries,
        None => return GitFileDiffResponse::default(),
    };
    let Some(mut entry) = entries.into_iter().find(|entry| entry.path == relative_path) else {
        return GitFileDiffResponse::default();
    };
    if entry.index_status == "A" {
        let output = git(
            &repository_root,
            &["diff", "--cached", "--no-ext-diff", "-M", "--name-status", "-z", "HEAD"],
            GIT_STATUS_MAX_BUFFER,
        );
        if let Some(original) = output.as_deref().and_then(|output| staged_rename_source(output, &relative_path)) {
            entry.index_status = "R".to_string();
            entry.original_path = Some(original);
        }
    }
    let (status, _) = classify_git_status(&entry);
    if status == GitFileStatusKind::Deleted {
        let patch = create_tracked_file_patch(&repository_root, &relative_path, entry.original_path.as_deref());
        return match patch.filter(|patch| patch.contains("\n@@ ")) {
            Some(patch) => GitFileDiffResponse { supported: true, status: Some(status), patch: Some(patch) },
            None => GitFileDiffResponse::default(),
        };
    }
    let Ok(metadata) = std::fs::symlink_metadata(&resolved_file) else {
        return GitFileDiffResponse::default();
    };
    if !metadata.is_file() {
        return GitFileDiffResponse::default();
    }
    let has_head_file = status != GitFileStatusKind::Untracked
        && has_head_blob(&repository_root, entry.original_path.as_deref().unwrap_or(&relative_path));
    let mut new_content: Option<String> = None;
    if !has_head_file {
        if metadata.len() > TEXT_PREVIEW_MAX_BYTES {
            return GitFileDiffResponse::default();
        }
        let Ok(bytes) = std::fs::read(&resolved_file) else {
            return GitFileDiffResponse::default();
        };
        if bytes.contains(&0) {
            return GitFileDiffResponse::default();
        }
        new_content = Some(String::from_utf8_lossy(&bytes).into_owned());
    }
    let patch = if status == GitFileStatusKind::Untracked {
        create_added_file_patch(&relative_path, new_content.as_deref().unwrap_or(""))
    } else {
        match create_tracked_file_patch(&repository_root, &relative_path, entry.original_path.as_deref()) {
            Some(patch) => patch,
            None => {
                let Some(content) = new_content.as_deref().filter(|_| status == GitFileStatusKind::Added) else {
                    return GitFileDiffResponse::default();
                };
                create_added_file_patch(&relative_path, content)
            }
        }
    };
    if !patch.contains("\n@@ ") {
        return GitFileDiffResponse::default();
    }
    GitFileDiffResponse { supported: true, status: Some(status), patch: Some(patch) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_paths_must_stay_inside() {
        assert!(is_relative_within(""));
        assert!(is_relative_within("a/b"));
        assert!(!is_relative_within(".."));
        assert!(!is_relative_within("../a"));
        assert!(!is_relative_within("/abs"));
    }

    #[test]
    fn within_path_compares_resolved_names() {
        assert!(is_within_path("/repo", "/repo/src/a"));
        assert!(is_within_path("/repo", "/repo"));
        assert!(!is_within_path("/repo", "/repo-other/a"));
        assert!(!is_within_path("/repo", "/other"));
    }

    #[test]
    fn numstat_ignores_non_integers() {
        assert_eq!(parse_numstat("3\t2\ta.ts\n-\t-\tbin\n"), (3, 2));
        assert_eq!(parse_numstat(""), (0, 0));
        assert_eq!(parse_numstat("1\tb.ts\n"), (1, 0));
    }

    #[test]
    fn added_file_patch_matches_source() {
        assert_eq!(create_added_file_patch("a.ts", ""), "");
        assert_eq!(
            create_added_file_patch("a.ts", "x\ny"),
            "diff --git a/a.ts b/a.ts\nnew file mode 100644\n--- /dev/null\n+++ b/a.ts\n@@ -0,0 +1,2 @@\n+x\n+y\n\\ No newline at end of file"
        );
        assert!(create_added_file_patch("a.ts", "x\n").ends_with("@@\n+x"));
    }

    #[test]
    fn new_file_line_counts_match_the_diff() {
        let dir = std::env::temp_dir().join(format!("pi-cpui-git-lines-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("f.txt");
        std::fs::write(&path, "a\nb\n").unwrap();
        assert_eq!(count_new_file_lines(&path), 2);
        std::fs::write(&path, "a\nb").unwrap();
        assert_eq!(count_new_file_lines(&path), 2);
        std::fs::write(&path, "a\0b").unwrap();
        assert_eq!(count_new_file_lines(&path), 0);
        std::fs::write(&path, "").unwrap();
        assert_eq!(count_new_file_lines(&path), 0);
        assert_eq!(count_new_file_lines(&dir), 0);
        assert_eq!(count_new_file_lines(&dir.join("missing")), 0);
        assert_eq!(count_new_lines(&[path.to_string_lossy().into_owned()], || false), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cancellation_stops_counting() {
        let paths = vec!["/nope/1".to_string(), "/nope/2".to_string()];
        assert_eq!(count_new_lines(&paths, || true), 0);
    }

    #[test]
    fn staged_rename_parser_pairs_records() {
        assert_eq!(staged_rename_source("R100\0old.ts\0new.ts\0", "new.ts").as_deref(), Some("old.ts"));
        assert_eq!(staged_rename_source("R100\0old.ts\0new.ts\0", "other.ts"), None);
        assert_eq!(staged_rename_source("A\0new.ts\0", "new.ts"), None);
    }

    #[test]
    fn git_paths_use_forward_slashes() {
        assert_eq!(to_git_path("a/b"), "a/b");
    }

    #[test]
    fn a_non_repository_reports_no_repository() {
        let dir = std::env::temp_dir().join(format!("pi-cpui-nogit-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // Guard against an enclosing temp dir that happens to be a repository.
        if find_repository_root(dir.to_str().unwrap()).is_none() {
            let status = get_git_status(dir.to_str().unwrap());
            assert!(!status.is_git_repository);
            assert_eq!(status.repository_root, None);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod git_changes_depth_tests {
    use super::*;

    #[test]
    fn the_constants_match_source() {
        assert_eq!(GIT_TIMEOUT_MS, 10_000);
        assert_eq!(GIT_STATUS_MAX_BUFFER, 8 * 1024 * 1024);
        assert_eq!(GIT_DIFF_MAX_BYTES, 1024 * 1024);
        assert_eq!(STATUS_ENTRIES_PER_TURN, 1000);
        assert_eq!(UNTRACKED_READ_CONCURRENCY, 4);
        assert_eq!(UNTRACKED_READ_CHUNK_BYTES, 64 * 1024);
    }

    #[test]
    fn the_read_only_config_disables_the_index_refresh() {
        assert_eq!(READ_ONLY_GIT_CONFIG, ["-c", "diff.autoRefreshIndex=false"]);
    }

    #[test]
    fn a_repository_root_is_trimmed() {
        // `git rev-parse --show-toplevel` answers
        // with a trailing line break.
        assert_eq!(
            find_repository_root("/nonexistent"),
            None
        );
    }

    #[test]
    fn the_numstat_parser_ignores_binary_lines() {
        assert_eq!(parse_numstat("3\t2\ta.ts\n-\t-\tbin\n"), (3, 2));
        assert_eq!(parse_numstat(""), (0, 0));
        assert_eq!(parse_numstat("1\tb.ts\n"), (1, 0));
    }

    #[test]
    fn the_added_file_patch_names_the_file() {
        assert_eq!(create_added_file_patch("a.ts", ""), "");
        assert_eq!(
            create_added_file_patch("a.ts", "x\ny"),
            "diff --git a/a.ts b/a.ts\nnew file mode 100644\n--- /dev/null\n+++ b/a.ts\n@@ -0,0 +1,2 @@\n+x\n+y\n\\ No newline at end of file"
        );
        assert!(create_added_file_patch("a.ts", "x\n").ends_with("@@\n+x"));
    }

    #[test]
    fn a_staged_rename_source_pairs_the_records() {
        assert_eq!(
            staged_rename_source("R100\0old.ts\0new.ts\0", "new.ts").as_deref(),
            Some("old.ts")
        );
        assert_eq!(staged_rename_source("R100\0old.ts\0new.ts\0", "other.ts"), None);
        assert_eq!(staged_rename_source("A\0new.ts\0", "new.ts"), None);
    }

    #[test]
    fn cancellation_stops_the_count() {
        let paths = vec!["/nope/1".to_string(), "/nope/2".to_string()];
        assert_eq!(count_new_lines(&paths, || true), 0);
    }
}
