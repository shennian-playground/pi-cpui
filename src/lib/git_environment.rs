//! Translated from pi-web lib/git-environment.ts.
//!
//! The environment of a git child that runs in the user's project folder.
//!
//! `sanitizeProjectCommandEnvironment` is `project-command-env`'s
//! rule applied here: the copy with `PORT`, `NODE_ENV`, `NEXT_*`
//! and `PI_WEB_PASSWORD` removed (case-folded on win32). The child
//! environment is modelled as a string map and the locale/lock
//! entries are added on top.

use std::collections::HashMap;

pub type GitEnvironment = HashMap<String, String>;

/// `projectGitEnvironment`: the sanitized base with `LC_ALL=C`.
pub fn project_git_environment(base: &GitEnvironment, platform: &str) -> GitEnvironment {
    let mut environment = sanitize_project_command_environment(base, platform);
    environment.insert("LC_ALL".to_string(), "C".to_string());
    environment
}

/// `readOnlyGitEnvironment`: project env plus `GIT_OPTIONAL_LOCKS=0`, keeping
/// read-only children out of `.git/index.lock`.
pub fn read_only_git_environment(base: &GitEnvironment, platform: &str) -> GitEnvironment {
    let mut environment = project_git_environment(base, platform);
    environment.insert("GIT_OPTIONAL_LOCKS".to_string(), "0".to_string());
    environment
}

/// `sanitizeProjectCommandEnvironment(base, platform)`: the copy
/// with every host runtime variable removed, by
/// `project-command-env`'s `isHostRuntimeVariable` rule — `PORT`,
/// `NODE_ENV`, anything starting `NEXT_` and `PI_WEB_PASSWORD`,
/// the names case-folded on win32.
pub fn sanitize_project_command_environment(
    base: &GitEnvironment,
    platform: &str,
) -> GitEnvironment {
    base.iter()
        .filter(|(key, _)| {
            !crate::lib::project_command_env::is_host_runtime_variable(key, platform)
        })
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> GitEnvironment {
        [("PATH", "/bin"), ("PORT", "3000"), ("NODE_ENV", "dev"), ("NEXT_PUBLIC_X", "1"), ("PI_WEB_PASSWORD", "s"), ("HOME", "/h")]
            .into_iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect()
    }

    #[test]
    fn sanitizing_drops_web_only_variables() {
        let sanitized = sanitize_project_command_environment(&base(), "linux");
        assert_eq!(sanitized.get("PATH").map(String::as_str), Some("/bin"));
        assert_eq!(sanitized.get("HOME").map(String::as_str), Some("/h"));
        for key in ["PORT", "NODE_ENV", "NEXT_PUBLIC_X", "PI_WEB_PASSWORD"] {
            assert!(!sanitized.contains_key(key), "{key}");
        }
    }

    #[test]
    fn project_environment_pins_the_locale() {
        let environment = project_git_environment(&base(), "linux");
        assert_eq!(environment.get("LC_ALL").map(String::as_str), Some("C"));
        assert!(!environment.contains_key("PORT"));
    }

    #[test]
    fn read_only_adds_the_lock_opt_out() {
        let environment = read_only_git_environment(&base(), "linux");
        assert_eq!(environment.get("GIT_OPTIONAL_LOCKS").map(String::as_str), Some("0"));
        assert_eq!(environment.get("LC_ALL").map(String::as_str), Some("C"));
        assert!(!environment.contains_key("PI_WEB_PASSWORD"));
    }
}

#[cfg(test)]
mod git_environment_depth_tests {
    use super::*;

    fn base() -> GitEnvironment {
        [("PATH", "/bin"), ("PORT", "3000"), ("NODE_ENV", "dev"), ("NEXT_PUBLIC_X", "1"), ("PI_WEB_PASSWORD", "s"), ("HOME", "/h")]
            .into_iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect()
    }

    #[test]
    fn the_sanitizer_follows_host_runtime_variable_rule() {
        // `isHostRuntimeVariable`: on win32 the names are
        // compared case-folded, so `port` is dropped there too.
        let sanitized = sanitize_project_command_environment(&base(), "win32");
        assert!(!sanitized.contains_key("PATH"));
        assert_eq!(sanitized.get("HOME").map(String::as_str), Some("/h"));
        let lowercased = sanitize_project_command_environment(
            &base()
                .into_iter()
                .map(|(key, value)| (key.to_lowercase(), value))
                .collect(),
            "win32",
        );
        // Only PATH and HOME survive the fold.
        assert_eq!(lowercased.len(), 2);
        assert!(lowercased.contains_key("path"));
        assert!(lowercased.contains_key("home"));
        // Off Windows the comparison is case-sensitive: a
        // lowercased `port` stays.
        let kept = sanitize_project_command_environment(
            &base()
                .into_iter()
                .map(|(key, value)| (key.to_lowercase(), value))
                .collect(),
            "linux",
        );
        assert!(kept.contains_key("port"));
        assert!(kept.contains_key("node_env"));
    }

    #[test]
    fn the_read_only_environment_keeps_the_locale_pin() {
        // `readOnlyGitEnvironment` = project env + the lock opt-out.
        let environment = read_only_git_environment(&base(), "linux");
        assert_eq!(environment.get("GIT_OPTIONAL_LOCKS").map(String::as_str), Some("0"));
        assert_eq!(environment.get("LC_ALL").map(String::as_str), Some("C"));
        assert_eq!(environment.get("PATH").map(String::as_str), Some("/bin"));
        // PATH, HOME, the locale pin and the lock opt-out, and
        // nothing else.
        assert_eq!(environment.len(), 4);
    }

    #[test]
    fn the_project_environment_adds_only_the_locale() {
        let environment = project_git_environment(&base(), "linux");
        assert_eq!(environment.len(), 3);
        assert_eq!(environment.get("LC_ALL").map(String::as_str), Some("C"));
    }
}
