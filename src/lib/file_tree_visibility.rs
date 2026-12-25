//! Translated from pi-web lib/file-tree-visibility.ts.
//!
//! Which directory entries the file tree lists. Inside a Git work tree the
//! repository decides: an entry is hidden only when Git ignores it, so a
//! tracked `build/` stays browsable. Where Git has no view, a fixed name list
//! stands in for a .gitignore. `.git` and `.DS_Store` are always hidden.
//!
//! The git children run with `readOnlyGitEnvironment(process.env)`
//! (`read_only_git_child_environment` below): the host environment
//! without this server's own variables, `LC_ALL=C` and
//! `GIT_OPTIONAL_LOCKS=0`.

use std::collections::HashSet;
use std::io::Write;
use std::process::{Command, Stdio};

use crate::lib::git_environment::{GitEnvironment, read_only_git_environment};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileTreeHiddenReason {
    /// The Git work tree ignores it.
    Ignored,
    /// The name list, where Git has no view of the directory.
    Excluded,
    /// `.git` and `.DS_Store`, never listed.
    Always,
}

impl FileTreeHiddenReason {
    pub fn id(self) -> &'static str {
        match self {
            Self::Ignored => "ignored",
            Self::Excluded => "excluded",
            Self::Always => "always",
        }
    }
}

const HIDDEN_NAMES: [&str; 14] = [
    "node_modules", ".git", ".next", "dist", "build", "__pycache__",
    ".turbo", ".cache", "coverage", ".pytest_cache", ".mypy_cache",
    "target", "vendor", ".DS_Store",
];
const HIDDEN_SUFFIXES: [&str; 1] = [".pyc"];
const ALWAYS_HIDDEN_NAMES: [&str; 2] = [".git", ".DS_Store"];

pub const GIT_TIMEOUT_MS: u64 = 5_000;
pub const GIT_MAX_BUFFER: usize = 16 * 1024 * 1024;
pub const MAX_PATHSPEC_CHARS: usize = 16_000;
const GIT_SAFE_CONFIG: [&str; 2] = ["-c", "core.fsmonitor=false"];

/// `readOnlyGitEnvironment(process.env)`: the host environment
/// without this server's own variables, with the message locale
/// pinned to `C` and the read lock opt-out set.
pub fn read_only_git_child_environment(platform: &str) -> GitEnvironment {
    read_only_git_environment(
        &std::env::vars().collect(),
        platform,
    )
}

/// The platform name the source's `process.platform` gives.
pub fn host_platform() -> &'static str {
    if cfg!(windows) {
        "win32"
    } else if cfg!(target_os = "macos") {
        "darwin"
    } else {
        "linux"
    }
}

pub fn is_always_hidden_entry(name: &str) -> bool {
    ALWAYS_HIDDEN_NAMES.contains(&name)
}

/// `isHiddenOutsideGit`: the conventional generated-name list.
pub fn is_hidden_outside_git(name: &str) -> bool {
    HIDDEN_NAMES.contains(&name) || HIDDEN_SUFFIXES.iter().any(|suffix| name.ends_with(suffix))
}

/// `runGit(directory, args, input, okExitCodes)`: None when git is missing,
/// fails or returns an unexpected exit code. The child runs with the
/// read-only git environment, never the server's own.
pub fn run_git(
    directory: &str,
    args: &[&str],
    input: Option<&str>,
    ok_exit_codes: &[i32],
) -> Option<String> {
    let mut command = Command::new("git");
    command.arg("-C").arg(directory);
    for config in GIT_SAFE_CONFIG {
        command.arg(config);
    }
    command.args(args);
    command.env_clear();
    for (key, value) in read_only_git_child_environment(host_platform()) {
        command.env(key, value);
    }
    command.stdout(Stdio::piped()).stderr(Stdio::null()).stdin(Stdio::piped());
    let mut child = command.spawn().ok()?;
    if let Some(stdin) = child.stdin.as_mut() {
        // Outside a repository git exits without reading its input; ignore EPIPE.
        let _ = stdin.write_all(input.unwrap_or("").as_bytes());
    }
    let output = child.wait_with_output().ok()?;
    let code = output.status.code()?;
    if ok_exit_codes.contains(&code) {
        Some(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        None
    }
}

/// `pathspecBatches`: argument lists under the size limit.
pub fn pathspec_batches(names: &[String]) -> Vec<Vec<String>> {
    let mut batches = Vec::new();
    let mut batch: Vec<String> = Vec::new();
    let mut size = 0usize;
    for name in names {
        if !batch.is_empty() && size + name.chars().count() + 1 > MAX_PATHSPEC_CHARS {
            batches.push(std::mem::take(&mut batch));
            size = 0;
        }
        batch.push(name.clone());
        size += name.chars().count() + 1;
    }
    if !batch.is_empty() {
        batches.push(batch);
    }
    batches
}

/// `readTrackedNames`: which names hold something Git tracks.
pub fn read_tracked_names(directory: &str, names: &[String]) -> Option<HashSet<String>> {
    let mut tracked = HashSet::new();
    for batch in pathspec_batches(names) {
        let mut args: Vec<&str> = vec!["--literal-pathspecs", "ls-files", "-z", "--cached", "--"];
        args.extend(batch.iter().map(String::as_str));
        let stdout = run_git(directory, &args, None, &[0])?;
        for record in stdout.split('\0') {
            if !record.is_empty() {
                let first = record.split('/').next().unwrap_or("").to_string();
                tracked.insert(first);
            }
        }
    }
    Some(tracked)
}

/// `readGitIgnoredNames`: ask Git which entries it ignores. None when Git has
/// no view of the directory.
pub fn read_git_ignored_names(directory: &str, names: &[String]) -> Option<HashSet<String>> {
    let mut input = String::from(".\0");
    for name in names {
        input.push_str(&format!("./{name}\0"));
    }
    // Exit status 1 means nothing is ignored: an answer, not a failure.
    let stdout = run_git(
        directory,
        &["check-ignore", "--no-index", "-z", "--stdin"],
        Some(&input),
        &[0, 1],
    )?;
    let mut directory_ignored = false;
    let mut matched: Vec<String> = Vec::new();
    for record in stdout.split('\0') {
        if record == "." {
            directory_ignored = true;
        } else if let Some(name) = record.strip_prefix("./") {
            if !name.is_empty() {
                matched.push(name.to_string());
            }
        }
    }
    if matched.is_empty() {
        return if directory_ignored { None } else { Some(HashSet::new()) };
    }
    let tracked = read_tracked_names(directory, &matched)?;
    if directory_ignored && tracked.is_empty() {
        return None;
    }
    Some(matched.into_iter().filter(|name| !tracked.contains(name)).collect())
}

/// `getFileTreeHiddenReasons`: the hidden reason for each name, null when shown.
pub fn get_file_tree_hidden_reasons(
    directory: &str,
    names: &[String],
) -> Box<dyn Fn(&str) -> Option<FileTreeHiddenReason>> {
    let candidates: Vec<String> = names
        .iter()
        .filter(|name| !is_always_hidden_entry(name))
        .cloned()
        .collect();
    let ignored = if candidates.is_empty() {
        None
    } else {
        read_git_ignored_names(directory, &candidates)
    };
    Box::new(move |name: &str| {
        if is_always_hidden_entry(name) {
            return Some(FileTreeHiddenReason::Always);
        }
        match &ignored {
            None => is_hidden_outside_git(name).then_some(FileTreeHiddenReason::Excluded),
            Some(ignored) => ignored.contains(name).then_some(FileTreeHiddenReason::Ignored),
        }
    })
}

/// `getFileTreeVisibility`: whether each name is listed.
pub fn get_file_tree_visibility(directory: &str, names: &[String]) -> Box<dyn Fn(&str) -> bool> {
    let hidden_reason = get_file_tree_hidden_reasons(directory, names);
    Box::new(move |name: &str| hidden_reason(name).is_none())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    pub(super) fn temp_dir(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("pi-cpui-treevis-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    pub(super) fn git_available() -> bool {
        Command::new("git").arg("--version").output().map(|output| output.status.success()).unwrap_or(false)
    }

    #[test]
    fn git_and_ds_store_are_always_hidden() {
        assert!(is_always_hidden_entry(".git"));
        assert!(is_always_hidden_entry(".DS_Store"));
        assert!(!is_always_hidden_entry("build"));
        assert_eq!(FileTreeHiddenReason::Always.id(), "always");
    }

    #[test]
    fn name_list_hides_conventional_generated_entries() {
        for name in ["node_modules", "dist", "build", "target", "vendor", ".cache", "coverage"] {
            assert!(is_hidden_outside_git(name), "{name}");
        }
        assert!(is_hidden_outside_git("x.pyc"));
        assert!(!is_hidden_outside_git("src"));
        assert!(!is_hidden_outside_git("builder"));
        assert!(!is_hidden_outside_git("x.PYC"));
    }

    #[test]
    fn pathspec_batches_split_only_when_over_the_limit() {
        assert!(pathspec_batches(&[]).is_empty());
        let short = names(&["a", "b"]);
        assert_eq!(pathspec_batches(&short), vec![short.clone()]);
        let long = names(&["x".repeat(MAX_PATHSPEC_CHARS).as_str(), "y".into()]);
        assert_eq!(pathspec_batches(&long).len(), 2);
    }

    #[test]
    fn no_git_falls_back_to_the_name_list() {
        let dir = temp_dir("nogit");
        let hidden = get_file_tree_hidden_reasons(dir.to_str().unwrap(), &names(&["build", "src", ".git"]));
        assert_eq!(hidden("build"), Some(FileTreeHiddenReason::Excluded));
        assert_eq!(hidden("src"), None);
        assert_eq!(hidden(".git"), Some(FileTreeHiddenReason::Always));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn git_ignored_entries_are_hidden_and_tracked_ones_shown() {
        if !git_available() {
            return;
        }
        let dir = temp_dir("git");
        let status = Command::new("git").arg("-C").arg(&dir).arg("init").arg("-q").status().unwrap();
        assert!(status.success());
        std::fs::write(dir.join(".gitignore"), "build/\n*.log\n").unwrap();
        std::fs::create_dir(dir.join("build")).unwrap();
        std::fs::write(dir.join("tracked.log"), "x").unwrap();
        std::fs::write(dir.join("other.txt"), "x").unwrap();
        // Force-add an ignored file: ignored never applies to what Git tracks.
        let _ = Command::new("git").arg("-C").arg(&dir).args(["add", "-f", "tracked.log"]).status();
        let hidden = get_file_tree_hidden_reasons(
            dir.to_str().unwrap(),
            &names(&["build", "tracked.log", "other.txt", ".gitignore"]),
        );
        assert_eq!(hidden("build"), Some(FileTreeHiddenReason::Ignored), "build should be ignored");
        assert_eq!(hidden("tracked.log"), None, "tracked ignored file is shown");
        assert_eq!(hidden("other.txt"), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn visibility_is_the_negation_of_hidden() {
        let dir = temp_dir("visible");
        let visible = get_file_tree_visibility(dir.to_str().unwrap(), &names(&["build", "src", ".DS_Store"]));
        assert!(!visible("build"));
        assert!(visible("src"));
        assert!(!visible(".DS_Store"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod file_tree_visibility_depth_tests {
    use super::*;
    use super::tests::*;

    #[test]
    fn the_read_only_environment_drops_the_server_variables() {
        // `readOnlyGitEnvironment`: sanitized + LC_ALL=C +
        // GIT_OPTIONAL_LOCKS=0.
        let environment = read_only_git_child_environment("linux");
        assert_eq!(environment.get("LC_ALL").map(String::as_str), Some("C"));
        assert_eq!(environment.get("GIT_OPTIONAL_LOCKS").map(String::as_str), Some("0"));
        assert!(!environment.contains_key("PORT"));
        assert!(!environment.contains_key("NODE_ENV"));
        assert!(!environment.contains_key("PI_WEB_PASSWORD"));
        // The lookup path stays available to the child.
        assert!(environment.contains_key("PATH"));
    }

    #[test]
    fn the_host_platform_names_the_os() {
        assert!(matches!(host_platform(), "win32" | "darwin" | "linux"));
    }

    #[test]
    fn git_runs_with_the_read_only_environment() {
        // A real git child: the sanitized environment reaches
        // it, and the safe config keeps the fsmonitor hook off.
        if !git_available() {
            return;
        }
        let dir = temp_dir("env");
        let status = Command::new("git").arg("-C").arg(&dir).arg("init").arg("-q").status().unwrap();
        assert!(status.success());
        let output = run_git(
            dir.to_str().unwrap(),
            &["rev-parse", "--show-toplevel"],
            None,
            &[0],
        );
        assert_eq!(
            output.map(|text| text.trim().to_string()),
            Some(dir.to_string_lossy().into_owned())
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
