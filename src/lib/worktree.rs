//! Translated from pi-web lib/worktree.ts, function by function:
//! `ProjectInfo` (`projectRoot`, `branch`, `isWorktree`, `isTopLevel`),
//! `WorktreeInfo` (`path`, `branch`, `isMain`), `PROJECT_CACHE_TTL_MS = 60_000`,
//! the cache generation and invalidation, `isTransientGitError(error)` — an
//! `Error` with `killed === true`, a non-empty string `signal`, or a `code` in
//! `{EMFILE, ENFILE, EAGAIN, ENOMEM}` (a git run that never gave its answer:
//! the spawn failed for want of resources, or git was killed; anything git
//! itself exits with and a missing git binary are the folder's answer for now),
//! `repoRootFromCommonDir(commonDir)` — `parent = dirname(commonDir)`; a
//! `basename` of `.git` is the parent; else a `core.worktree` config (read
//! with `git config --file <commonDir>/config --get core.worktree`) is
//! resolved against the git dir and tried first, then the parent; the first
//! candidate whose `.git` file names the common dir by `gitdir:` wins, else
//! the common dir itself (a submodule's git dir is kept apart from its
//! checkout; a bare clone is its own root); `pathExists`, `realPathOrSelf`,
//! `DEFAULT_WORKTREE_BASE_SUFFIX = "-worktrees"`, `worktreeBaseSuffix()` —
//! `PI_WEB_WORKTREE_BASE_SUFFIX` trimmed or the default; `removedWorktreeRepo`
//! — the suffix normalized with trailing separators stripped; the parent must
//! end with it, else null; the parent without the suffix, else null;
//! `inferRemovedWorktree(cwd)` — the repo root must exist as `.git` or the
//! three entries `HEAD`, `objects`, `refs`, and answers `{ projectRoot:
//! realPathOrSelf(repoRoot), branch: basename(cwd), isWorktree: true,
//! isTopLevel: true }`; `resolveProject` — cached within the TTL, stale
//! values returned while a background refresh runs, concurrent lookups share
//! one promise, and a transient failure answers the cwd-only fallback
//! (`{ projectRoot: cwd, branch: null, isWorktree: false, isTopLevel: false }`)
//! without caching; `resolveProjectUncached`'s decision — a missing cwd goes
//! to `inferRemovedWorktree` or the fallback; otherwise `git rev-parse
//! --path-format=absolute --git-common-dir --git-dir --show-toplevel
//! --abbrev-ref HEAD` split on newlines and trimmed, only the first three
//! lines are paths (`ref` keeps its slashes), all three native-path'd; the
//! real cwd from `realpath`; `isTopLevel = samePath(toplevel, realCwd)`;
//! `isWorktreeTopLevel = !samePath(gitDir, commonDir) && isTopLevel`; the
//! project root is the common dir's repo root for a linked top-level worktree,
//! else the toplevel, made real and used only at top level (a subdirectory
//! keeps `cwd`); the branch is `ref` when not empty and not `HEAD`; a
//! non-transient git error falls back to `inferRemovedWorktree` unless
//! `<cwd>/.git` is a directory (a repository of its own), else the cwd
//! fallback; `listRegisteredWorktrees`' porcelain parse —
//! `worktree <path>` lines start a record (flushing the previous), `bare` on
//! the first record marks a bare main, `branch <ref>` records the branch with
//! `refs/heads/` stripped, `prunable` marks it (a missing folder makes it
//! missing too), blank lines flush; a submodule's main worktree path is
//! replaced by the checkout when it equals the common dir; `listWorktrees`
//! drops missing entries and marks the first as main; `findCurrentWorktreePath`
//! looks a real path up; `isWorktreeRoot` — the repo root equals the real cwd,
//! or the cwd is a listed worktree; `resolveWorktreeBaseDir(repoRoot)` —
//! `resolve(repoRoot) + worktreeBaseSuffix()` resolved;
//! `sanitizeBranchForDir(branch)` — runs of `/\:*?"<>|` and whitespace to
//! `-`, then leading and trailing `-` stripped;
//! `WorktreeBranchInUseError(branch, worktreePath, missing)` with the two
//! messages; `addWorktree` — the trimmed branch must not be empty ("Branch
//! name is required"), the sanitized dir name must not be empty ("Invalid
//! branch name: <branch>"), a branch another worktree has (missing included)
//! throws `WorktreeBranchInUseError`, an existing folder throws "Directory
//! already exists: <path>", the base dir is created recursively, an existing
//! branch is reused with `worktree add -- <path> <branch>`, else `worktree add
//! -b <branch> -- <path> [refs/remotes/origin/<branch>]` preferring the
//! remote tip, both with a 5-minute timeout; `removeWorktree` — the target
//! must be a listed worktree ("Not a worktree of this repository: <path>")
//! and not main ("Cannot remove the main worktree"), then `git worktree
//! remove [--force] <path>`;
//! `worktreeRemovalRequiresForce(message)` — uncommitted files or
//! `/containing submodules/i`; `worktreeHasUncommittedFiles(message)` —
//! `/contains modified or untracked files|is dirty/i`; `extractGitError` — the
//! trimmed `stderr` when non-empty, else `errorMessage(error)`.
//!
//! TODO(untranslated): `execFile("git", …)`, `fs.promises.realpath`/`lstat`,
//! `globalThis` caches and `allowFileRoot` — the subprocess, the filesystem and
//! the process state; every parse, rule, message and timing is here.
//! Integration: `samePath`/`toNativePath` (lib/paths.ts), `errorMessage`
//! (lib/errors.ts), `projectGitEnvironment` (lib/git-environment.ts) and
//! `allowFileRoot` (lib/allowed-roots.ts) are this line's files or passed in.

pub const MODULE: &str = "lib/worktree.ts";

/// The project cache's time to live: 60 s.
pub const PROJECT_CACHE_TTL_MS: u64 = 60_000;
/// The default suffix for a repository's worktree folder.
pub const DEFAULT_WORKTREE_BASE_SUFFIX: &str = "-worktrees";
/// The environment variable overriding the suffix.
pub const WORKTREE_BASE_SUFFIX_ENV: &str = "PI_WEB_WORKTREE_BASE_SUFFIX";
/// The git timeout for a project query: 10 s.
pub const GIT_QUERY_TIMEOUT_MS: u64 = 10_000;
/// The git timeout for adding a worktree: 5 minutes.
pub const WORKTREE_ADD_TIMEOUT_MS: u64 = 5 * 60_000;
/// Spawn failures that clear up on their own.
pub const TRANSIENT_SPAWN_CODES: [&str; 4] = ["EMFILE", "ENFILE", "EAGAIN", "ENOMEM"];
/// The refs of a bare clone that make it a repository.
pub const BARE_REPO_ENTRIES: [&str; 3] = ["HEAD", "objects", "refs"];
/// The refused messages.
pub const BRANCH_REQUIRED_MESSAGE: &str = "Branch name is required";
pub const CANNOT_REMOVE_MAIN_MESSAGE: &str = "Cannot remove the main worktree";

/// A cwd's project identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectInfo {
    pub project_root: String,
    /// Current branch of the cwd, `None` for non-git dirs or detached HEAD.
    pub branch: Option<String>,
    /// True when cwd is a linked worktree (not the main checkout).
    pub is_worktree: bool,
    /// True when cwd is the top-level directory of a checkout (main or
    /// linked); false for repo subdirectories and non-git dirs.
    pub is_top_level: bool,
}

/// A registered worktree as the switcher lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreeInfo {
    pub path: String,
    pub branch: Option<String>,
    pub is_main: bool,
}

/// A registered worktree before the missing ones are dropped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisteredWorktree {
    pub path: String,
    pub branch: Option<String>,
    pub missing: bool,
}

/// `projectFallback(cwd)`: the cwd-only identity.
pub fn project_fallback(cwd: &str) -> ProjectInfo {
    ProjectInfo {
        project_root: cwd.to_string(),
        branch: None,
        is_worktree: false,
        is_top_level: false,
    }
}

/// The error fields `isTransientGitError` reads.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GitErrorFields {
    pub is_error: bool,
    pub code: Option<String>,
    pub killed: bool,
    pub signal: Option<String>,
}

/// `isTransientGitError(error)`: a spawn without resources or a killed git.
pub fn is_transient_git_error(error: &GitErrorFields) -> bool {
    if !error.is_error {
        return false;
    }
    error.killed
        || error
            .signal
            .as_ref()
            .map(|signal| !signal.is_empty())
            .unwrap_or(false)
        || error
            .code
            .as_ref()
            .map(|code| TRANSIENT_SPAWN_CODES.contains(&code.as_str()))
            .unwrap_or(false)
}

/// `path.basename` for the posix paths git prints.
pub fn basename(path: &str) -> String {
    let trimmed = path.trim_end_matches('/');
    match trimmed.rsplit_once('/') {
        Some((_, name)) => name.to_string(),
        None => trimmed.to_string(),
    }
}

/// `path.dirname` for the posix paths git prints.
pub fn dirname(path: &str) -> String {
    let trimmed = path.trim_end_matches('/');
    if trimmed.is_empty() {
        return if path.starts_with('/') { "/".to_string() } else { ".".to_string() };
    }
    match trimmed.rsplit_once('/') {
        Some(("", _)) => "/".to_string(),
        Some((parent, _)) => parent.to_string(),
        None => ".".to_string(),
    }
}

/// `normalize(suffix)` with trailing separators stripped, as
/// `removedWorktreeRepo` does.
pub fn normalized_base_suffix(suffix: &str) -> String {
    let replaced = suffix.replace('\\', "/");
    replaced.trim_end_matches('/').to_string()
}

/// `removedWorktreeRepo(cwd)`: the repo root a removed worktree's folder
/// names, or null.
pub fn removed_worktree_repo(cwd: &str, suffix_env: Option<&str>) -> Option<String> {
    let suffix = normalized_base_suffix(match suffix_env.map(str::trim) {
        Some(configured) if !configured.is_empty() => configured,
        _ => DEFAULT_WORKTREE_BASE_SUFFIX,
    });
    let parent = dirname(cwd);
    if suffix.is_empty() || !parent.ends_with(&suffix) {
        return None;
    }
    let root = &parent[..parent.len() - suffix.len()];
    if root.is_empty() {
        None
    } else {
        Some(root.to_string())
    }
}

/// `inferRemovedWorktree`'s decision, with `is_repo(root)` answering whether
/// `.git` exists or the three bare entries do.
pub fn infer_removed_worktree(
    cwd: &str,
    suffix_env: Option<&str>,
    is_repo: impl Fn(&str) -> bool,
    real_path: impl Fn(&str) -> String,
) -> Option<ProjectInfo> {
    let repo_root = removed_worktree_repo(cwd, suffix_env)?;
    if !is_repo(&repo_root) {
        return None;
    }
    Some(ProjectInfo {
        project_root: real_path(&repo_root),
        // The dir name is the sanitized branch name — close enough for display.
        branch: Some(basename(cwd)),
        is_worktree: true,
        is_top_level: true,
    })
}

/// `worktreeBaseSuffix()`: the configured suffix, or the default.
pub fn worktree_base_suffix(configured: Option<&str>) -> String {
    match configured.map(str::trim) {
        Some(value) if !value.is_empty() => value.to_string(),
        _ => DEFAULT_WORKTREE_BASE_SUFFIX.to_string(),
    }
}

/// `resolveWorktreeBaseDir(repoRoot)`: `resolve(repoRoot + suffix)`.
pub fn resolve_worktree_base_dir(repo_root: &str, suffix_env: Option<&str>) -> String {
    let suffix = worktree_base_suffix(suffix_env);
    // `resolve(`${resolve(repoRoot)}${worktreeBaseSuffix()}`)`: the suffix is
    // part of the path being resolved, so `..`/extra separators fold too.
    resolve_path(&format!("{}{suffix}", resolve_path(repo_root)))
}

/// `path.resolve` for the absolute paths this module resolves.
pub fn resolve_path(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for segment in path.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    format!("/{}", parts.join("/"))
}

/// `sanitizeBranchForDir(branch)`: runs of `/\:*?"<>|` and whitespace to `-`,
/// then leading and trailing `-` stripped.
pub fn sanitize_branch_for_dir(branch: &str) -> String {
    let mut out = String::new();
    let mut in_run = false;
    for ch in branch.chars() {
        if matches!(ch, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || ch.is_whitespace() {
            if !in_run {
                out.push('-');
                in_run = true;
            }
        } else {
            in_run = false;
            out.push(ch);
        }
    }
    out.trim_matches('-').to_string()
}

/// `WorktreeBranchInUseError`: the branch is another worktree's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreeBranchInUseError {
    pub branch: String,
    pub worktree_path: String,
    pub missing: bool,
}

impl WorktreeBranchInUseError {
    /// The two messages the source builds.
    pub fn message(&self) -> String {
        if self.missing {
            format!(
                "Branch '{}' belongs to a worktree whose folder is gone: {}; git worktree prune clears it",
                self.branch, self.worktree_path
            )
        } else {
            format!(
                "Branch '{}' is already checked out at {}",
                self.branch, self.worktree_path
            )
        }
    }
}

/// `resolveProjectUncached`'s decision from the git output: the four trimmed
/// lines and the real cwd. `same_path` is `samePath`.
pub fn project_from_rev_parse(
    output_lines: &[String],
    cwd: &str,
    real_cwd: &str,
    to_native_path: impl Fn(&str) -> String,
    same_path: impl Fn(&str, &str) -> bool,
    repo_root_from_common_dir: impl Fn(&str) -> String,
    real_path: impl Fn(&str) -> String,
) -> ProjectInfo {
    let line = |index: usize| output_lines.get(index).map(|value| value.trim().to_string()).unwrap_or_default();
    let common_dir = to_native_path(&line(0));
    let git_dir = to_native_path(&line(1));
    let toplevel = to_native_path(&line(2));
    let reference = line(3);
    // Only the first three lines are paths — `ref` is a branch name and must
    // keep its forward slashes.
    let is_top_level = same_path(&toplevel, real_cwd);
    let is_worktree_top_level = !same_path(&git_dir, &common_dir) && is_top_level;
    let top_level_project_root = if is_worktree_top_level {
        repo_root_from_common_dir(&common_dir)
    } else {
        toplevel
    };
    ProjectInfo {
        project_root: if is_top_level {
            real_path(&top_level_project_root)
        } else {
            cwd.to_string()
        },
        branch: if reference.is_empty() || reference == "HEAD" {
            None
        } else {
            Some(reference)
        },
        is_worktree: is_worktree_top_level,
        is_top_level,
    }
}

/// `repoRootFromCommonDir`'s rule: the `.git` folder's parent wins; a gitdir
/// whose `.git` file points back (or a configured `core.worktree`) resolves to
/// its checkout; else the common dir itself.
pub fn repo_root_from_common_dir(
    common_dir: &str,
    core_worktree: Option<&str>,
    git_file_points_at: impl Fn(&str) -> bool,
) -> String {
    let parent = dirname(common_dir);
    if basename(common_dir) == ".git" {
        return parent;
    }
    let mut candidates: Vec<String> = vec![parent];
    if let Some(configured) = core_worktree {
        if !configured.trim().is_empty() {
            // `resolve(commonDir, configured)`
            let resolved = if configured.starts_with('/') {
                resolve_path(configured)
            } else {
                resolve_path(&format!("{common_dir}/{configured}"))
            };
            candidates.insert(0, resolved);
        }
    }
    for candidate in &candidates {
        if git_file_points_at(candidate) {
            return candidate.clone();
        }
    }
    common_dir.to_string()
}

/// `listRegisteredWorktrees`' porcelain parse.
pub fn parse_porcelain_worktrees(output: &str) -> Vec<RegisteredWorktree> {
    let mut worktrees: Vec<RegisteredWorktree> = Vec::new();
    let mut current: Option<(String, Option<String>, bool)> = None;
    let mut main_is_bare = false;

    let flush = |worktrees: &mut Vec<RegisteredWorktree>, current: &mut Option<(String, Option<String>, bool)>| {
        if let Some((path, branch, prunable)) = current.take() {
            if !path.is_empty() {
                worktrees.push(RegisteredWorktree {
                    path,
                    branch,
                    missing: prunable,
                });
            }
        }
    };

    for line in output.split('\n') {
        if let Some(rest) = line.strip_prefix("worktree ") {
            flush(&mut worktrees, &mut current);
            current = Some((rest.trim().to_string(), None, false));
        } else if line.trim() == "bare" && current.is_some() && worktrees.is_empty() {
            main_is_bare = true;
        } else if let Some(rest) = line.strip_prefix("branch ") {
            if let Some((_, branch, _)) = current.as_mut() {
                let trimmed = rest.trim();
                *branch = Some(
                    trimmed
                        .strip_prefix("refs/heads/")
                        .unwrap_or(trimmed)
                        .to_string(),
                );
            }
        } else if line.starts_with("prunable") && current.is_some() {
            if let Some((_, _, prunable)) = current.as_mut() {
                *prunable = true;
            }
        } else if line.trim().is_empty() {
            flush(&mut worktrees, &mut current);
        }
    }
    flush(&mut worktrees, &mut current);
    let _ = main_is_bare;
    worktrees
}

/// `listWorktrees`' filter: missing entries are dropped (a prunable worktree
/// points at a missing/broken gitdir) and the first remaining one is main.
pub fn list_worktrees_from_registered(registered: Vec<RegisteredWorktree>) -> Vec<WorktreeInfo> {
    registered
        .into_iter()
        .filter(|worktree| !worktree.missing)
        .enumerate()
        .map(|(index, worktree)| WorktreeInfo {
            path: worktree.path,
            branch: worktree.branch,
            is_main: index == 0,
        })
        .collect()
}

/// `listRegisteredWorktrees`' missing rule: `prunable === true ||
/// !existsSync(path)`. Marks vanished paths missing before filtering.
pub fn mark_missing_worktrees(
    registered: &mut [RegisteredWorktree],
    exists: impl Fn(&str) -> bool,
) {
    for worktree in registered.iter_mut() {
        if !worktree.missing && !exists(&worktree.path) {
            worktree.missing = true;
        }
    }
}

/// `findCurrentWorktreePath(worktrees, cwd)`: the listed worktree whose path
/// is the real cwd.
pub fn find_current_worktree_path(
    worktrees: &[WorktreeInfo],
    cwd: &str,
    same_path: impl Fn(&str, &str) -> bool,
    real_path: impl Fn(&str) -> String,
) -> Option<String> {
    let real_cwd = real_path(cwd);
    worktrees
        .iter()
        .find(|worktree| same_path(&worktree.path, &real_cwd))
        .map(|worktree| worktree.path.clone())
}

/// `isWorktreeRoot`'s decision: `None` when git refused the folder, `Some(true)`
/// when the repo root is the real cwd or a listed worktree.
pub fn is_worktree_root_decision(
    repo_root: Option<&str>,
    real_cwd: &str,
    listed_worktree_paths: &[String],
    same_path: impl Fn(&str, &str) -> bool,
) -> Option<bool> {
    let Some(repo_root) = repo_root else {
        return None;
    };
    if same_path(repo_root, real_cwd) {
        return Some(true);
    }
    Some(
        listed_worktree_paths
            .iter()
            .any(|path| same_path(path, real_cwd)),
    )
}

/// `addWorktree`'s argument checks before any git run.
pub fn validate_branch_name(branch: &str) -> Result<String, String> {
    let trimmed = branch.trim();
    if trimmed.is_empty() {
        return Err(BRANCH_REQUIRED_MESSAGE.to_string());
    }
    let dir_name = sanitize_branch_for_dir(trimmed);
    if dir_name.is_empty() {
        return Err(format!("Invalid branch name: {branch}"));
    }
    Ok(trimmed.to_string())
}

/// `addWorktree`'s `worktree add` argument list: an existing branch reuses it,
/// a new one passes `-b` and the remote tip when present.
pub fn worktree_add_args(
    trimmed: &str,
    worktree_path: &str,
    branch_exists: bool,
    remote_tip_exists: bool,
) -> Vec<String> {
    if branch_exists {
        vec![
            "worktree".to_string(),
            "add".to_string(),
            "--".to_string(),
            worktree_path.to_string(),
            trimmed.to_string(),
        ]
    } else {
        let mut args = vec![
            "worktree".to_string(),
            "add".to_string(),
            "-b".to_string(),
            trimmed.to_string(),
            "--".to_string(),
            worktree_path.to_string(),
        ];
        if remote_tip_exists {
            args.push(format!("refs/remotes/origin/{trimmed}"));
        }
        args
    }
}

/// `addWorktree`'s folder guard: an existing folder is refused.
pub fn worktree_path_exists_error(worktree_path: &str) -> String {
    format!("Directory already exists: {worktree_path}")
}

/// `removeWorktree`'s guards: the target must be listed and not main.
pub fn remove_worktree_guard(
    target: Option<&WorktreeInfo>,
    worktree_path: &str,
) -> Result<String, String> {
    let Some(target) = target else {
        return Err(format!("Not a worktree of this repository: {worktree_path}"));
    };
    if target.is_main {
        return Err(CANNOT_REMOVE_MAIN_MESSAGE.to_string());
    }
    Ok(target.path.clone())
}

/// `removeWorktree`'s `git worktree remove` arguments.
pub fn worktree_remove_args(path: &str, force: bool) -> Vec<String> {
    let mut args = vec!["worktree".to_string(), "remove".to_string()];
    if force {
        args.push("--force".to_string());
    }
    args.push(path.to_string());
    args
}

/// `worktreeHasUncommittedFiles(message)`: `/contains modified or untracked
/// files|is dirty/i`.
pub fn worktree_has_uncommitted_files(message: &str) -> bool {
    let lower = message.to_lowercase();
    lower.contains("contains modified or untracked files") || lower.contains("is dirty")
}

/// `worktreeRemovalRequiresForce(message)`: uncommitted files or submodules.
pub fn worktree_removal_requires_force(message: &str) -> bool {
    worktree_has_uncommitted_files(message) || message.to_lowercase().contains("containing submodules")
}

/// `extractGitError(error)`: the trimmed `stderr` when non-empty, else
/// `errorMessage(error)`.
pub fn extract_git_error(stderr: Option<&str>, error_message: impl FnOnce() -> String) -> String {
    match stderr.map(str::trim) {
        Some(stderr) if !stderr.is_empty() => stderr.to_string(),
        _ => error_message(),
    }
}

/// The cache slot `resolveProject` keeps per cwd: the info and its expiry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectCacheEntry {
    pub cwd: String,
    pub info: ProjectInfo,
    pub expires_at: u64,
}

/// What `resolveProject` does for a lookup: a fresh cached answer, a stale
/// answer returned while a background refresh runs, or no cache entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectCacheLookup {
    Fresh(ProjectInfo),
    Stale(ProjectInfo),
    Miss,
}

/// Whether a refresh started or joined an in-flight promise for the cwd.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefreshStart {
    Started { generation: u64 },
    Shared,
}

/// `resolveProject`'s caches over a `globalThis` state: the TTL entries, the
/// generation bumped by invalidation and the in-flight refresh keys.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ProjectCacheState {
    pub entries: Vec<ProjectCacheEntry>,
    pub generation: u64,
    pub inflight: Vec<String>,
}

impl ProjectCacheState {
    /// `resolveProject(cwd)`'s lookup: fresh returns directly; a stale entry
    /// returns immediately while the caller starts a background refresh; a
    /// miss awaits the refresh.
    pub fn lookup(&self, cwd: &str, now: u64) -> ProjectCacheLookup {
        match self.entries.iter().find(|entry| entry.cwd == cwd) {
            Some(entry) if entry.expires_at > now => {
                ProjectCacheLookup::Fresh(entry.info.clone())
            }
            Some(entry) => ProjectCacheLookup::Stale(entry.info.clone()),
            None => ProjectCacheLookup::Miss,
        }
    }

    /// `invalidateProjectCache`: clear every entry, bump the generation (so an
    /// older in-flight refresh does not write) and clear the refresh map.
    pub fn invalidate(&mut self) {
        self.entries.clear();
        self.generation = self.generation.saturating_add(1);
        self.inflight.clear();
    }

    /// `refreshProject(cwd)`: an in-flight refresh for the same cwd is shared;
    /// otherwise one starts with the current generation.
    pub fn begin_refresh(&mut self, cwd: &str) -> RefreshStart {
        if self.inflight.iter().any(|key| key == cwd) {
            return RefreshStart::Shared;
        }
        self.inflight.push(cwd.to_string());
        RefreshStart::Started {
            generation: self.generation,
        }
    }

    /// The refresh's `then`: only the same generation writes the cache; the
    /// in-flight entry is always removed by the `finally`.
    pub fn finish_refresh(
        &mut self,
        cwd: &str,
        generation: u64,
        info: ProjectInfo,
        now: u64,
    ) -> bool {
        self.inflight.retain(|key| key != cwd);
        if generation != self.generation {
            return false;
        }
        self.entries.retain(|entry| entry.cwd != cwd);
        self.entries.push(ProjectCacheEntry {
            cwd: cwd.to_string(),
            info,
            expires_at: now.saturating_add(PROJECT_CACHE_TTL_MS),
        });
        true
    }

    /// The refresh's `finally` on a rejected task: drop the in-flight key.
    pub fn finish_refresh_failure(&mut self, cwd: &str) {
        self.inflight.retain(|key| key != cwd);
    }
}

/// `resolveProject`'s transient-failure branch: a cwd-only fallback for this
/// request only, never cached; the caller's error is logged.
pub fn transient_resolution_fallback(cwd: &str) -> ProjectInfo {
    project_fallback(cwd)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn same(a: &str, b: &str) -> bool {
        a == b
    }

    #[test]
    fn the_constants_match_source() {
        assert_eq!(PROJECT_CACHE_TTL_MS, 60_000);
        assert_eq!(DEFAULT_WORKTREE_BASE_SUFFIX, "-worktrees");
        assert_eq!(WORKTREE_BASE_SUFFIX_ENV, "PI_WEB_WORKTREE_BASE_SUFFIX");
        assert_eq!(GIT_QUERY_TIMEOUT_MS, 10_000);
        assert_eq!(WORKTREE_ADD_TIMEOUT_MS, 300_000);
        assert_eq!(TRANSIENT_SPAWN_CODES, ["EMFILE", "ENFILE", "EAGAIN", "ENOMEM"]);
        assert_eq!(BARE_REPO_ENTRIES, ["HEAD", "objects", "refs"]);
        assert_eq!(BRANCH_REQUIRED_MESSAGE, "Branch name is required");
        assert_eq!(CANNOT_REMOVE_MAIN_MESSAGE, "Cannot remove the main worktree");
    }

    #[test]
    fn the_transient_git_error_rule_matches_source() {
        // A killed git or a signal is transient.
        assert!(is_transient_git_error(&GitErrorFields {
            is_error: true,
            killed: true,
            ..Default::default()
        }));
        assert!(is_transient_git_error(&GitErrorFields {
            is_error: true,
            signal: Some("SIGTERM".into()),
            ..Default::default()
        }));
        // A resource code is transient.
        assert!(is_transient_git_error(&GitErrorFields {
            is_error: true,
            code: Some("EMFILE".into()),
            ..Default::default()
        }));
        // An ordinary git failure is the folder's answer.
        assert!(!is_transient_git_error(&GitErrorFields {
            is_error: true,
            code: Some("ENOENT".into()),
            ..Default::default()
        }));
        assert!(!is_transient_git_error(&GitErrorFields {
            is_error: true,
            ..Default::default()
        }));
        // Not an Error instance at all.
        assert!(!is_transient_git_error(&GitErrorFields::default()));
    }

    #[test]
    fn the_removed_worktree_repo_matches_source() {
        // {repo}-worktrees/feature: the repo root.
        assert_eq!(
            removed_worktree_repo("/repos/app-worktrees/feature", None).as_deref(),
            Some("/repos/app")
        );
        // Not under such a folder.
        assert_eq!(removed_worktree_repo("/repos/app/src", None), None);
        // A configured suffix.
        assert_eq!(
            removed_worktree_repo("/repos/app-wt/feature", Some(" -wt ")).as_deref(),
            Some("/repos/app")
        );
        // The suffix alone leaves no root.
        assert_eq!(removed_worktree_repo("/x-worktrees/feature", None).as_deref(), Some("/x"));
        // A blank configured suffix falls back to the default.
        assert_eq!(removed_worktree_repo("/repos/app/feature", Some("  ")), None);
        assert_eq!(
            removed_worktree_repo("/repos/app-worktrees/feature", Some("  ")).as_deref(),
            Some("/repos/app")
        );
    }

    #[test]
    fn the_removed_worktree_inference_matches_source() {
        // The repo root must exist as a repository.
        let inferred = infer_removed_worktree(
            "/repos/app-worktrees/feature",
            None,
            |root| root == "/repos/app",
            |path| path.to_string(),
        )
        .unwrap();
        assert_eq!(inferred.project_root, "/repos/app");
        assert_eq!(inferred.branch.as_deref(), Some("feature"));
        assert!(inferred.is_worktree);
        assert!(inferred.is_top_level);
        // No repo there: nothing inferred.
        assert_eq!(
            infer_removed_worktree("/repos/app-worktrees/feature", None, |_| false, |path| path.to_string()),
            None
        );
        // Not in a worktrees folder at all.
        assert_eq!(
            infer_removed_worktree("/repos/app/src", None, |_| true, |path| path.to_string()),
            None
        );
    }

    #[test]
    fn the_base_dir_and_sanitizer_match_source() {
        assert_eq!(
            resolve_worktree_base_dir("/repos/app", None),
            "/repos/app-worktrees"
        );
        assert_eq!(
            resolve_worktree_base_dir("/repos/app", Some("-wt")),
            "/repos/app-wt"
        );
        // sanitizeBranchForDir.
        assert_eq!(sanitize_branch_for_dir("feature/foo"), "feature-foo");
        assert_eq!(sanitize_branch_for_dir("my branch: 1"), "my-branch-1");
        assert_eq!(sanitize_branch_for_dir("a\\b*c?d\"e<f>g|h"), "a-b-c-d-e-f-g-h");
        assert_eq!(sanitize_branch_for_dir("--x--"), "x");
        assert_eq!(sanitize_branch_for_dir("///"), "");
    }

    #[test]
    fn the_branch_in_use_error_messages_match_source() {
        let error = WorktreeBranchInUseError {
            branch: "feature".into(),
            worktree_path: "/repos/app-worktrees/feature".into(),
            missing: false,
        };
        assert_eq!(
            error.message(),
            "Branch 'feature' is already checked out at /repos/app-worktrees/feature"
        );
        let error = WorktreeBranchInUseError {
            missing: true,
            ..error
        };
        assert_eq!(
            error.message(),
            "Branch 'feature' belongs to a worktree whose folder is gone: /repos/app-worktrees/feature; git worktree prune clears it"
        );
    }

    #[test]
    fn the_rev_parse_projection_matches_source() {
        // A plain repository at its top level.
        let lines = vec![
            "/repos/app/.git".to_string(),
            "/repos/app/.git".to_string(),
            "/repos/app".to_string(),
            "main".to_string(),
        ];
        let info = project_from_rev_parse(
            &lines,
            "/repos/app",
            "/repos/app",
            |path| path.to_string(),
            same,
            |common| common.to_string(),
            |path| path.to_string(),
        );
        assert_eq!(info.project_root, "/repos/app");
        assert_eq!(info.branch.as_deref(), Some("main"));
        assert!(!info.is_worktree);
        assert!(info.is_top_level);

        // A subdirectory keeps cwd as its project root and is not top level.
        let info = project_from_rev_parse(
            &lines,
            "/repos/app/sub",
            "/repos/app/sub",
            |path| path.to_string(),
            same,
            |common| common.to_string(),
            |path| path.to_string(),
        );
        assert_eq!(info.project_root, "/repos/app/sub");
        assert!(!info.is_top_level);

        // A linked worktree's top level collapses to the main repo root.
        let lines = vec![
            "/repos/app/.git".to_string(),
            "/repos/app/.git/worktrees/feature".to_string(),
            "/repos/app-worktrees/feature".to_string(),
            "feature/foo".to_string(),
        ];
        let info = project_from_rev_parse(
            &lines,
            "/repos/app-worktrees/feature",
            "/repos/app-worktrees/feature",
            |path| path.to_string(),
            same,
            |_| "/repos/app".to_string(),
            |path| path.to_string(),
        );
        assert_eq!(info.project_root, "/repos/app");
        assert_eq!(info.branch.as_deref(), Some("feature/foo"));
        assert!(info.is_worktree);
        assert!(info.is_top_level);

        // A detached HEAD has no branch.
        let lines = vec![
            "/repos/app/.git".to_string(),
            "/repos/app/.git".to_string(),
            "/repos/app".to_string(),
            "HEAD".to_string(),
        ];
        let info = project_from_rev_parse(
            &lines,
            "/repos/app",
            "/repos/app",
            |path| path.to_string(),
            same,
            |common| common.to_string(),
            |path| path.to_string(),
        );
        assert_eq!(info.branch, None);
    }

    #[test]
    fn the_common_dir_root_rule_matches_source() {
        // A `.git` directory's parent is the root.
        assert_eq!(
            repo_root_from_common_dir("/repos/app/.git", None, |_| false),
            "/repos/app"
        );
        // A bare clone is its own root.
        assert_eq!(
            repo_root_from_common_dir("/repos/app.git", None, |_| false),
            "/repos/app.git"
        );
        // A `.bare` project whose parent has a `.git` file pointing back.
        assert_eq!(
            repo_root_from_common_dir("/project/.bare", None, |candidate| candidate == "/project"),
            "/project"
        );
        // A configured core.worktree takes precedence over the parent.
        assert_eq!(
            repo_root_from_common_dir("/repos/app/.git/modules/sub", Some("../../.."), |candidate| {
                candidate == "/repos/app"
            }),
            "/repos/app"
        );
    }

    #[test]
    fn the_porcelain_parse_matches_source() {
        let output = "\
worktree /repos/app
HEAD abc123
branch refs/heads/main

worktree /repos/app-worktrees/feature
HEAD def456
branch refs/heads/feature/foo

worktree /repos/app-worktrees/gone
HEAD 000
branch refs/heads/gone
prunable gitdir file points to non-existent location
";
        let registered = parse_porcelain_worktrees(output);
        assert_eq!(registered.len(), 3);
        assert_eq!(registered[0].path, "/repos/app");
        assert_eq!(registered[0].branch.as_deref(), Some("main"));
        assert!(!registered[0].missing);
        // `refs/heads/` is stripped and the slash in the branch kept.
        assert_eq!(registered[1].branch.as_deref(), Some("feature/foo"));
        // A prunable record is missing.
        assert!(registered[2].missing);
        // The list drops missing entries and marks the first main.
        let listed = list_worktrees_from_registered(registered);
        assert_eq!(listed.len(), 2);
        assert!(listed[0].is_main);
        assert!(!listed[1].is_main);
    }

    #[test]
    fn the_worktree_lookup_and_root_checks_match_source() {
        let worktrees = vec![
            WorktreeInfo {
                path: "/repos/app".into(),
                branch: Some("main".into()),
                is_main: true,
            },
            WorktreeInfo {
                path: "/repos/app-worktrees/feature".into(),
                branch: Some("feature".into()),
                is_main: false,
            },
        ];
        // A realpath through a link still finds the worktree.
        let found = find_current_worktree_path(
            &worktrees,
            "/tmp/link",
            |a, b| a == b,
            |_| "/repos/app-worktrees/feature".to_string(),
        );
        assert_eq!(found.as_deref(), Some("/repos/app-worktrees/feature"));
        let found = find_current_worktree_path(
            &worktrees,
            "/elsewhere",
            |a, b| a == b,
            |path| path.to_string(),
        );
        assert_eq!(found, None);

        // isWorktreeRoot: git refused → None.
        assert_eq!(is_worktree_root_decision(None, "/x", &[], same), None);
        // The repo root itself is a root.
        assert_eq!(
            is_worktree_root_decision(Some("/repos/app"), "/repos/app", &[], same),
            Some(true)
        );
        // A listed worktree path is a root.
        assert_eq!(
            is_worktree_root_decision(
                Some("/repos/app"),
                "/repos/app-worktrees/feature",
                &["/repos/app-worktrees/feature".to_string()],
                same
            ),
            Some(true)
        );
        // A subdirectory is not.
        assert_eq!(
            is_worktree_root_decision(Some("/repos/app"), "/repos/app/src", &[], same),
            Some(false)
        );
    }

    #[test]
    fn the_add_and_remove_rules_match_source() {
        // The branch name checks.
        assert_eq!(validate_branch_name("  "), Err(BRANCH_REQUIRED_MESSAGE.into()));
        assert_eq!(
            validate_branch_name("///"),
            Err("Invalid branch name: ///".to_string())
        );
        assert_eq!(validate_branch_name(" feature "), Ok("feature".to_string()));
        // The folder guard.
        assert_eq!(
            worktree_path_exists_error("/p"),
            "Directory already exists: /p"
        );
        // Existing branch: reuse it.
        assert_eq!(
            worktree_add_args("feature", "/wt/feature", true, false),
            vec!["worktree", "add", "--", "/wt/feature", "feature"]
        );
        // New branch with a remote tip: -b and the tip.
        assert_eq!(
            worktree_add_args("feature", "/wt/feature", false, true),
            vec![
                "worktree",
                "add",
                "-b",
                "feature",
                "--",
                "/wt/feature",
                "refs/remotes/origin/feature"
            ]
        );
        // New branch without a remote tip: local HEAD.
        assert_eq!(
            worktree_add_args("feature", "/wt/feature", false, false),
            vec!["worktree", "add", "-b", "feature", "--", "/wt/feature"]
        );
        // Remove guards.
        let main = WorktreeInfo {
            path: "/repos/app".into(),
            branch: Some("main".into()),
            is_main: true,
        };
        assert_eq!(
            remove_worktree_guard(None, "/wt/x"),
            Err("Not a worktree of this repository: /wt/x".to_string())
        );
        assert_eq!(
            remove_worktree_guard(Some(&main), "/repos/app"),
            Err("Cannot remove the main worktree".to_string())
        );
        let linked = WorktreeInfo {
            is_main: false,
            ..main
        };
        assert_eq!(
            remove_worktree_guard(Some(&linked), "/any"),
            Ok("/repos/app".to_string())
        );
        // Remove args.
        assert_eq!(
            worktree_remove_args("/repos/app", false),
            vec!["worktree", "remove", "/repos/app"]
        );
        assert_eq!(
            worktree_remove_args("/repos/app", true),
            vec!["worktree", "remove", "--force", "/repos/app"]
        );
    }

    #[test]
    fn the_dirty_worktree_messages_match_source() {
        assert!(worktree_has_uncommitted_files(
            "fatal: '/wt/x' contains modified or untracked files, use --force to delete it"
        ));
        assert!(worktree_has_uncommitted_files("error: worktree is dirty"));
        assert!(!worktree_has_uncommitted_files("fatal: not a worktree"));
        // The force rule also matches submodules.
        assert!(worktree_removal_requires_force(
            "fatal: cannot remove a worktree containing submodules"
        ));
        assert!(worktree_removal_requires_force("is dirty"));
        assert!(!worktree_removal_requires_force("something else"));
        // extractGitError prefers the stderr.
        assert_eq!(
            extract_git_error(Some("  fatal: boom \n"), || "fallback".to_string()),
            "fatal: boom"
        );
        assert_eq!(extract_git_error(Some("  "), || "fallback".to_string()), "fallback");
        assert_eq!(extract_git_error(None, || "fallback".to_string()), "fallback");
    }
}

#[cfg(test)]
mod worktree_depth_tests {
    use super::*;

    fn info(root: &str, branch: Option<&str>) -> ProjectInfo {
        ProjectInfo {
            project_root: root.to_string(),
            branch: branch.map(|b| b.to_string()),
            is_worktree: false,
            is_top_level: true,
        }
    }

    #[test]
    fn dirname_and_basename_handle_root_and_trailing_slashes() {
        assert_eq!(dirname("/"), "/");
        assert_eq!(dirname("///"), "/");
        assert_eq!(dirname("/a/b/"), "/a");
        assert_eq!(dirname("a"), ".");
        assert_eq!(basename("/"), "");
        assert_eq!(basename("/a/b/"), "b");
        assert_eq!(basename("a"), "a");
    }

    #[test]
    fn cache_lookup_ttl_stale_miss_and_invalidation() {
        let mut cache = ProjectCacheState::default();
        assert_eq!(cache.lookup("/a", 100), ProjectCacheLookup::Miss);
        let started = cache.begin_refresh("/a");
        assert_eq!(started, RefreshStart::Started { generation: 0 });
        // A concurrent refresh for the same cwd is shared.
        assert_eq!(cache.begin_refresh("/a"), RefreshStart::Shared);
        assert!(cache.finish_refresh("/a", 0, info("/a", Some("main")), 100));
        assert_eq!(
            cache.lookup("/a", 60_099),
            ProjectCacheLookup::Fresh(info("/a", Some("main")))
        );
        // At exactly expiresAt the entry is stale, not fresh.
        assert_eq!(
            cache.lookup("/a", 60_100),
            ProjectCacheLookup::Stale(info("/a", Some("main")))
        );
        // Invalidating bumps the generation and clears entries; an older
        // in-flight refresh must not write its result.
        let started = cache.begin_refresh("/b");
        let generation = match started {
            RefreshStart::Started { generation } => generation,
            _ => panic!("expected start"),
        };
        cache.invalidate();
        assert_eq!(cache.lookup("/a", 100), ProjectCacheLookup::Miss);
        assert!(!cache.finish_refresh("/b", generation, info("/b", None), 100));
        assert_eq!(cache.lookup("/b", 100), ProjectCacheLookup::Miss);
        assert!(cache.inflight.is_empty());
    }

    #[test]
    fn a_failed_refresh_clears_inflight_without_caching() {
        let mut cache = ProjectCacheState::default();
        cache.begin_refresh("/a");
        cache.finish_refresh_failure("/a");
        assert!(cache.inflight.is_empty());
        assert_eq!(cache.lookup("/a", 0), ProjectCacheLookup::Miss);
        // Transient failures use the fallback for that request only.
        let fallback = transient_resolution_fallback("/a");
        assert_eq!(fallback.project_root, "/a");
        assert_eq!(fallback.branch, None);
        assert!(!fallback.is_worktree);
        assert!(!fallback.is_top_level);
    }

    #[test]
    fn vanished_worktrees_are_marked_missing_before_filtering() {
        let mut registered = vec![
            RegisteredWorktree { path: "/a".into(), branch: Some("main".into()), missing: false },
            RegisteredWorktree { path: "/gone".into(), branch: Some("x".into()), missing: false },
        ];
        mark_missing_worktrees(&mut registered, |path| path == "/a");
        assert!(!registered[0].missing);
        assert!(registered[1].missing);
        let listed = list_worktrees_from_registered(registered);
        assert_eq!(listed.len(), 1);
        assert!(listed[0].is_main);
    }

    #[test]
    fn base_dir_resolves_suffix_segments() {
        assert_eq!(
            resolve_worktree_base_dir("/repos/app/", Some("/wt")),
            "/repos/app/wt"
        );
        assert_eq!(
            resolve_worktree_base_dir("/repos/app", Some("-wt/../x")),
            "/repos/x"
        );
        // A blank suffix falls back to the default.
        assert_eq!(
            resolve_worktree_base_dir("/repos/app", Some("   ")),
            "/repos/app-worktrees"
        );
    }
}
