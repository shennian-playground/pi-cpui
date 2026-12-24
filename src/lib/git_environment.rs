//! Translated from pi-web lib/git-environment.ts.
//!
//! The environment of a git child that runs in the user's project folder.
//!
//! TODO(untranslated): sanitizeProjectCommandEnvironment — removing PORT,
//! NODE_ENV, NEXT_* and PI_WEB_PASSWORD is `project-command-env` host code; the
//! child environment is modelled as a string map and the locale/lock entries
//! are added here.

use std::collections::HashMap;

pub type GitEnvironment = HashMap<String, String>;

/// `projectGitEnvironment`: the sanitized base with `LC_ALL=C`.
pub fn project_git_environment(base: &GitEnvironment) -> GitEnvironment {
    let mut environment = sanitize_project_command_environment(base);
    environment.insert("LC_ALL".to_string(), "C".to_string());
    environment
}

/// `readOnlyGitEnvironment`: project env plus `GIT_OPTIONAL_LOCKS=0`, keeping
/// read-only children out of `.git/index.lock`.
pub fn read_only_git_environment(base: &GitEnvironment) -> GitEnvironment {
    let mut environment = project_git_environment(base);
    environment.insert("GIT_OPTIONAL_LOCKS".to_string(), "0".to_string());
    environment
}

/// The variables `sanitizeProjectCommandEnvironment` removes.
pub fn sanitize_project_command_environment(base: &GitEnvironment) -> GitEnvironment {
    base.iter()
        .filter(|(key, _)| {
            key.as_str() != "PORT"
                && key.as_str() != "NODE_ENV"
                && key.as_str() != "PI_WEB_PASSWORD"
                && !key.starts_with("NEXT_")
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
        let sanitized = sanitize_project_command_environment(&base());
        assert_eq!(sanitized.get("PATH").map(String::as_str), Some("/bin"));
        assert_eq!(sanitized.get("HOME").map(String::as_str), Some("/h"));
        for key in ["PORT", "NODE_ENV", "NEXT_PUBLIC_X", "PI_WEB_PASSWORD"] {
            assert!(!sanitized.contains_key(key), "{key}");
        }
    }

    #[test]
    fn project_environment_pins_the_locale() {
        let environment = project_git_environment(&base());
        assert_eq!(environment.get("LC_ALL").map(String::as_str), Some("C"));
        assert!(!environment.contains_key("PORT"));
    }

    #[test]
    fn read_only_adds_the_lock_opt_out() {
        let environment = read_only_git_environment(&base());
        assert_eq!(environment.get("GIT_OPTIONAL_LOCKS").map(String::as_str), Some("0"));
        assert_eq!(environment.get("LC_ALL").map(String::as_str), Some("C"));
        assert!(!environment.contains_key("PI_WEB_PASSWORD"));
    }
}
