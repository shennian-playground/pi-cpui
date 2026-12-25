//! Translated from pi-web lib/project-command-env.ts, function by function:
//! the two inline extension identities (`HOST_EXTENSION_NAME =
//! "pi-web-project-command-environment"`, `HOST_EXTENSION_PATH =
//! "<inline:…>"`, and the PowerShell pair `"pi-web-project-command-powershell"`
//! — its own extension "so a user's `powershell` or `bash` replaces only the
//! tool it names"), `ABORT_SETTLE_GRACE_MS = 1000` ("pi's own abort path
//! settles well within this once the process tree is gone") and
//! `MAX_TIMER_DELAY_MS = 2_147_483_647`, `isHostRuntimeVariable` (on win32 the
//! name is upper-cased for the comparison: `PORT`, `NODE_ENV`, anything
//! starting `NEXT_`, and `PI_WEB_PASSWORD` — "the browser login password guards
//! this server; commands run on behalf of a project (and the model reading
//! their output) have no use for it"), `sanitizeProjectCommandEnvironment`
//! (the copy with those names deleted), `withAgentBinDirectory` (the `PATH`
//! key found case-insensitively on win32 with `"PATH"` as the fallback, the
//! delimiter `;` or `:`, existing entries split and empties dropped, the agent
//! bin dir prepended only when it is not already listed, empty pieces dropped
//! from the join), `createProjectCommandBashOperations` (the env built from
//! `executionOptions.env ?? baseEnvironment`, sanitized, then the bin dir
//! added; a `released` flag gating `onData` so "a survivor must not append to
//! it afterwards"; `timeoutMs` only for a finite timeout above zero, times
//! 1000; without a signal or a timeout the execution is returned as it is;
//! otherwise a promise with `release()` clearing the timers and the abort
//! listener, `releaseAfter(delayMs, error)` clamped with `Math.min(delayMs,
//! MAX_TIMER_DELAY_MS)`, `onAbort` rejecting with `Error("aborted")` after
//! `abortSettleGraceMs`, the timeout rejecting with `` `timeout:${timeout}` ``
//! after `timeoutMs + abortSettleGraceMs`, and an already-aborted signal
//! calling `onAbort` at once), `createProjectCommandBashExtension` (the
//! display definition, a shell cache keyed on the path, the tool registered
//! with `defaultActive: false` since it stands in for pi's built-in bash and
//! is active only when named — otherwise pi would turn it on at every start
//! and reload, #1235), `createProjectCommandPowerShellExtension` (the same
//! with the PowerShell definition and local PowerShell operations),
//! `preferUserToolExtension` (drop the host extension when a user extension
//! loaded before it already owns the tool, and drop the matching `Tool "…"
//! conflicts with …` error), `isProjectCommandExtensionPath`,
//! `createProjectCommandShellExtensions` (bash and/or powershell per the
//! `tools` list) and `preferUserBashExtension` /
//! `preferUserPowerShellExtension` / `preferUserProjectCommandExtensions`
//! (the latter applying the PowerShell then the bash preference).
//!
//! TODO(untranslated): `createLocalBashOperations`/`createLocalPowerShellOperations`
//! (spawning the shell, the process tree), `createBashToolDefinition`/
//! `createPowerShellToolDefinition`, `setTimeout` and `AbortSignal` — the pi
//! SDK and the OS; every rule, name, error string and constant is below.
//! Integration: the `@earendil-works/pi-coding-agent` imports
//! (`BashOperations`, `InlineExtension`, `LoadExtensionsResult`,
//! `getAgentDir`) are the pi SDK's own types; the shapes this module touches
//! are restated here.

pub const MODULE: &str = "lib/project-command-env.ts";

pub const HOST_EXTENSION_NAME: &str = "pi-web-project-command-environment";
pub const POWERSHELL_HOST_EXTENSION_NAME: &str = "pi-web-project-command-powershell";
/// The inline extension paths: `<inline:${name}>`.
pub const HOST_EXTENSION_PATH_PREFIX: &str = "<inline:";
pub const HOST_EXTENSION_PATH_SUFFIX: &str = ">";
/// The abort grace and the timer ceiling.
pub const ABORT_SETTLE_GRACE_MS: u64 = 1000;
pub const MAX_TIMER_DELAY_MS: u64 = 2_147_483_647;
/// The environment names the sanitizer always drops (case-folded on win32).
pub const DROPPED_ENV_PORT: &str = "PORT";
pub const DROPPED_ENV_NODE_ENV: &str = "NODE_ENV";
pub const DROPPED_ENV_NEXT_PREFIX: &str = "NEXT_";
pub const DROPPED_ENV_PASSWORD: &str = "PI_WEB_PASSWORD";
/// The two timeout/abort errors pi's bash tool reports as "Command aborted"
/// and "Command timed out".
pub const ABORT_ERROR_MESSAGE: &str = "aborted";
pub const TIMEOUT_ERROR_PREFIX: &str = "timeout:";
/// The conflict error text `preferUserToolExtension` filters out.
pub const CONFLICT_ERROR_PREFIX: &str = "Tool \"";
pub const CONFLICT_ERROR_MIDDLE: &str = "\" conflicts with ";
/// The two tool names.
pub const TOOL_BASH: &str = "bash";
pub const TOOL_POWERSHELL: &str = "powershell";

/// The inline path for an extension name: `<inline:${name}>`.
pub fn host_extension_path(name: &str) -> String {
    format!("{HOST_EXTENSION_PATH_PREFIX}{name}{HOST_EXTENSION_PATH_SUFFIX}")
}

/// The bash host extension's path.
pub fn bash_host_extension_path() -> String {
    host_extension_path(HOST_EXTENSION_NAME)
}

/// The powershell host extension's path.
pub fn powershell_host_extension_path() -> String {
    host_extension_path(POWERSHELL_HOST_EXTENSION_NAME)
}

/// `isProjectCommandExtensionPath(path)`: one of the two host extension paths.
pub fn is_project_command_extension_path(path: &str) -> bool {
    path == bash_host_extension_path() || path == powershell_host_extension_path()
}

/// `isHostRuntimeVariable(name, platform)`: on win32 the comparison is
/// upper-cased; `PORT`, `NODE_ENV`, the `NEXT_` prefix and `PI_WEB_PASSWORD`.
pub fn is_host_runtime_variable(name: &str, platform: &str) -> bool {
    let comparable = if platform == "win32" {
        name.to_uppercase()
    } else {
        name.to_string()
    };
    comparable == DROPPED_ENV_PORT
        || comparable == DROPPED_ENV_NODE_ENV
        || comparable.starts_with(DROPPED_ENV_NEXT_PREFIX)
        || comparable == DROPPED_ENV_PASSWORD
}

/// `sanitizeProjectCommandEnvironment(baseEnvironment, platform)`: the copy
/// with every host runtime variable removed.
pub fn sanitize_project_command_environment(
    base_environment: &[(String, String)],
    platform: &str,
) -> Vec<(String, String)> {
    base_environment
        .iter()
        .filter(|(name, _)| !is_host_runtime_variable(name, platform))
        .cloned()
        .collect()
}

/// `withAgentBinDirectory(environment, agentBinDir, platform)`: prepend the
/// agent bin dir to `PATH` (found case-insensitively on win32) when it is not
/// already an entry; the delimiter is `;` on win32 and `:` elsewhere.
pub fn with_agent_bin_directory(
    environment: &mut Vec<(String, String)>,
    agent_bin_dir: &str,
    platform: &str,
) -> Vec<(String, String)> {
    let path_key: String = if platform == "win32" {
        environment
            .iter()
            .find(|(name, _)| name.to_uppercase() == "PATH")
            .map(|(name, _)| name.clone())
            .unwrap_or_else(|| "PATH".to_string())
    } else {
        "PATH".to_string()
    };
    let delimiter = if platform == "win32" { ';' } else { ':' };
    let current_path = environment
        .iter()
        .find(|(name, _)| *name == path_key)
        .map(|(_, value)| value.clone())
        .unwrap_or_default();
    let path_entries: Vec<&str> = current_path
        .split(delimiter)
        .filter(|entry| !entry.is_empty())
        .collect();
    if !path_entries.contains(&agent_bin_dir) {
        let joined: Vec<&str> = [agent_bin_dir, current_path.as_str()]
            .iter()
            .copied()
            .filter(|piece| !piece.is_empty())
            .collect();
        let new_value = joined.join(&delimiter.to_string());
        match environment.iter_mut().find(|(name, _)| *name == path_key) {
            Some((_, value)) => *value = new_value,
            None => environment.push((path_key, new_value)),
        }
    }
    environment.clone()
}

/// The execution timeout in ms: only `typeof timeout === "number" &&
/// Number.isFinite(timeout) && timeout > 0` gives one, times 1000.
pub fn execution_timeout_ms(timeout_seconds: Option<f64>) -> Option<u64> {
    match timeout_seconds {
        Some(timeout) if timeout.is_finite() && timeout > 0.0 => {
            Some((timeout * 1000.0) as u64)
        }
        _ => None,
    }
}

/// The two rejection paths `createProjectCommandBashOperations` installs:
/// `releaseAfter(delayMs, error)` clamps its delay with `Math.min(delayMs,
/// MAX_TIMER_DELAY_MS)`.
pub fn clamp_timer_delay(delay_ms: u64) -> u64 {
    delay_ms.min(MAX_TIMER_DELAY_MS)
}

/// The timeout rejection: `timeoutMs + abortSettleGraceMs`, else the message
/// `` `timeout:${timeout}` ``.
pub fn timeout_release_plan(timeout_seconds: f64) -> Option<(u64, String)> {
    let timeout_ms = execution_timeout_ms(Some(timeout_seconds))?;
    Some((
        clamp_timer_delay(timeout_ms + ABORT_SETTLE_GRACE_MS),
        format!("{TIMEOUT_ERROR_PREFIX}{timeout_seconds}"),
    ))
}

/// The abort rejection: `abortSettleGraceMs` and `Error("aborted")`.
pub fn abort_release_plan(abort_settle_grace_ms: u64) -> (u64, String) {
    (
        clamp_timer_delay(abort_settle_grace_ms),
        ABORT_ERROR_MESSAGE.to_string(),
    )
}

/// Whether the wrapper promise is installed at all: `if (!signal &&
/// timeoutMs === undefined) return execution;`.
pub fn needs_release_wrapper(has_signal: bool, timeout_ms: Option<u64>) -> bool {
    has_signal || timeout_ms.is_some()
}

/// The `onData` guard: a released command's survivor must not append to the
/// caller's output any more.
pub fn on_data_release_guard(released: bool) -> bool {
    !released
}

/// The shell cache in `createProjectCommandBashExtension`: `!shell ||
/// shell.path !== path` rebuilds the operations.
pub fn shell_cache_matches(
    cached_path: Option<&str>,
    cached_has_shell: bool,
    current_path: Option<&str>,
) -> bool {
    cached_has_shell && cached_path == current_path
}

/// The release wrapper's plan: whether the promise wrapper is installed, the
/// timeout rejection (delay, message), and whether an already-aborted signal
/// fires the abort path immediately after setup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectCommandReleasePlan {
    pub install: bool,
    pub timeout: Option<(u64, String)>,
    pub abort_on_start: bool,
}

pub fn project_command_release_plan(
    has_signal: bool,
    signal_aborted: bool,
    timeout_seconds: Option<f64>,
    abort_settle_grace_ms: u64,
) -> ProjectCommandReleasePlan {
    let timeout_ms = execution_timeout_ms(timeout_seconds);
    let install = needs_release_wrapper(has_signal, timeout_ms);
    if !install {
        return ProjectCommandReleasePlan {
            install: false,
            timeout: None,
            abort_on_start: false,
        };
    }
    let timeout = timeout_seconds.and_then(timeout_release_plan);
    ProjectCommandReleasePlan {
        install: true,
        timeout,
        abort_on_start: has_signal && signal_aborted,
    }
}

/// The extension's registration: always hidden, its tool never
/// `defaultActive` ("active only when named… as pi's own is").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InlineExtensionSpec {
    pub name: String,
    pub hidden: bool,
    pub default_active: bool,
    pub tool_name: String,
}

/// `createProjectCommandBashExtension`'s registration.
pub fn project_command_bash_extension() -> InlineExtensionSpec {
    InlineExtensionSpec {
        name: HOST_EXTENSION_NAME.to_string(),
        hidden: true,
        default_active: false,
        tool_name: TOOL_BASH.to_string(),
    }
}

/// `createProjectCommandPowerShellExtension`'s registration.
pub fn project_command_powershell_extension() -> InlineExtensionSpec {
    InlineExtensionSpec {
        name: POWERSHELL_HOST_EXTENSION_NAME.to_string(),
        hidden: true,
        default_active: false,
        tool_name: TOOL_POWERSHELL.to_string(),
    }
}

/// `createProjectCommandShellExtensions`'s list: bash and/or powershell,
/// whichever the `tools` list names, in that order.
pub fn project_command_shell_extensions(tools: &[String]) -> Vec<InlineExtensionSpec> {
    let mut list: Vec<InlineExtensionSpec> = Vec::new();
    if tools.iter().any(|name| name == TOOL_BASH) {
        list.push(project_command_bash_extension());
    }
    if tools.iter().any(|name| name == TOOL_POWERSHELL) {
        list.push(project_command_powershell_extension());
    }
    list
}

/// A loaded extension as `preferUserToolExtension` reads it: its path and the
/// tools it owns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedExtension {
    pub path: String,
    pub tools: Vec<String>,
}

/// A load error as the filter reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadError {
    pub path: String,
    pub error: String,
}

/// The load result: its extensions and its errors.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LoadExtensionsResult {
    pub extensions: Vec<LoadedExtension>,
    pub errors: Vec<LoadError>,
}

/// The conflict error text the filter matches:
/// `Tool "<toolName>" conflicts with <path>`.
pub fn conflict_error_text(tool_name: &str, owner_path: &str) -> String {
    format!("{CONFLICT_ERROR_PREFIX}{tool_name}{CONFLICT_ERROR_MIDDLE}{owner_path}")
}

/// `preferUserToolExtension(base, hostPath, toolName)`: the host extension is
/// dropped — and its conflict error with it — when a user extension loaded
/// before it already owns the tool. Otherwise the result is returned as it
/// came.
pub fn prefer_user_tool_extension(
    base: &LoadExtensionsResult,
    host_path: &str,
    tool_name: &str,
) -> LoadExtensionsResult {
    let Some(host_index) = base
        .extensions
        .iter()
        .position(|extension| extension.path == host_path)
    else {
        return base.clone();
    };
    let owner = base.extensions[..host_index]
        .iter()
        .find(|extension| extension.tools.iter().any(|name| name == tool_name))
        .cloned();
    let Some(owner) = owner else {
        return base.clone();
    };
    let conflict = conflict_error_text(tool_name, &owner.path);
    LoadExtensionsResult {
        extensions: base
            .extensions
            .iter()
            .enumerate()
            .filter(|(index, _)| *index != host_index)
            .map(|(_, extension)| extension.clone())
            .collect(),
        errors: base
            .errors
            .iter()
            .filter(|error| !(error.path == host_path && error.error == conflict))
            .cloned()
            .collect(),
    }
}

/// `preferUserBashExtension`.
pub fn prefer_user_bash_extension(base: &LoadExtensionsResult) -> LoadExtensionsResult {
    prefer_user_tool_extension(base, &bash_host_extension_path(), TOOL_BASH)
}

/// `preferUserPowerShellExtension`.
pub fn prefer_user_powershell_extension(base: &LoadExtensionsResult) -> LoadExtensionsResult {
    prefer_user_tool_extension(base, &powershell_host_extension_path(), TOOL_POWERSHELL)
}

/// `preferUserProjectCommandExtensions`: the PowerShell preference applied to
/// the bash preference's result.
pub fn prefer_user_project_command_extensions(base: &LoadExtensionsResult) -> LoadExtensionsResult {
    let after_bash = prefer_user_bash_extension(base);
    prefer_user_powershell_extension(&after_bash)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_names_and_paths_match_source() {
        assert_eq!(
            HOST_EXTENSION_NAME,
            "pi-web-project-command-environment"
        );
        assert_eq!(
            POWERSHELL_HOST_EXTENSION_NAME,
            "pi-web-project-command-powershell"
        );
        assert_eq!(
            host_extension_path(HOST_EXTENSION_NAME),
            "<inline:pi-web-project-command-environment>"
        );
        assert_eq!(
            host_extension_path(POWERSHELL_HOST_EXTENSION_NAME),
            "<inline:pi-web-project-command-powershell>"
        );
        assert!(is_project_command_extension_path(
            "<inline:pi-web-project-command-environment>"
        ));
        assert!(is_project_command_extension_path(
            "<inline:pi-web-project-command-powershell>"
        ));
        assert!(!is_project_command_extension_path("<inline:other>"));
        assert_eq!(ABORT_SETTLE_GRACE_MS, 1000);
        assert_eq!(MAX_TIMER_DELAY_MS, 2_147_483_647);
        assert_eq!(ABORT_ERROR_MESSAGE, "aborted");
        assert_eq!(TIMEOUT_ERROR_PREFIX, "timeout:");
    }

    #[test]
    fn the_host_runtime_variables_match_source() {
        assert!(is_host_runtime_variable("PORT", "linux"));
        assert!(is_host_runtime_variable("NODE_ENV", "linux"));
        assert!(is_host_runtime_variable("NEXT_PUBLIC_X", "linux"));
        assert!(is_host_runtime_variable("PI_WEB_PASSWORD", "win32"));
        // Case matters off Windows…
        assert!(!is_host_runtime_variable("port", "linux"));
        // …and not on win32.
        assert!(is_host_runtime_variable("port", "win32"));
        assert!(is_host_runtime_variable("node_env", "win32"));
        assert!(is_host_runtime_variable("next_public", "win32"));
        assert!(is_host_runtime_variable("pi_web_password", "win32"));
        assert!(!is_host_runtime_variable("PATH", "linux"));
        assert!(!is_host_runtime_variable("HOME", "linux"));
    }

    #[test]
    fn the_sanitizer_drops_only_host_variables() {
        let env = vec![
            ("PORT".to_string(), "3000".to_string()),
            ("NODE_ENV".to_string(), "production".to_string()),
            ("NEXT_TELEMETRY".to_string(), "1".to_string()),
            ("PI_WEB_PASSWORD".to_string(), "secret".to_string()),
            ("HOME".to_string(), "/home/me".to_string()),
            ("PATH".to_string(), "/usr/bin".to_string()),
        ];
        let cleaned = sanitize_project_command_environment(&env, "linux");
        assert_eq!(
            cleaned,
            vec![
                ("HOME".to_string(), "/home/me".to_string()),
                ("PATH".to_string(), "/usr/bin".to_string())
            ]
        );
    }

    #[test]
    fn the_agent_bin_dir_is_prepended_once() {
        let mut env = vec![("PATH".to_string(), "/usr/bin:/bin".to_string())];
        let after = with_agent_bin_directory(&mut env, "/agent/bin", "linux");
        assert_eq!(
            after,
            vec![(
                "PATH".to_string(),
                "/agent/bin:/usr/bin:/bin".to_string()
            )]
        );
        // Already listed: nothing changes.
        let after = with_agent_bin_directory(&mut env, "/agent/bin", "linux");
        assert_eq!(after, env);

        // An empty current path still works (the empty piece is dropped).
        let mut empty = vec![("PATH".to_string(), String::new())];
        let after = with_agent_bin_directory(&mut empty, "/agent/bin", "linux");
        assert_eq!(
            after,
            vec![("PATH".to_string(), "/agent/bin".to_string())]
        );

        // win32: the PATH key is found case-insensitively and `;` joins.
        let mut win = vec![("Path".to_string(), "C:\\bin".to_string())];
        let after = with_agent_bin_directory(&mut win, "C:\\agent\\bin", "win32");
        assert_eq!(
            after,
            vec![(
                "Path".to_string(),
                "C:\\agent\\bin;C:\\bin".to_string()
            )]
        );

        // A missing PATH key is created.
        let mut none: Vec<(String, String)> = Vec::new();
        let after = with_agent_bin_directory(&mut none, "/agent/bin", "linux");
        assert_eq!(
            after,
            vec![("PATH".to_string(), "/agent/bin".to_string())]
        );
    }

    #[test]
    fn the_release_plans_match_source() {
        assert_eq!(execution_timeout_ms(None), None);
        assert_eq!(execution_timeout_ms(Some(0.0)), None);
        assert_eq!(execution_timeout_ms(Some(-1.0)), None);
        assert_eq!(execution_timeout_ms(Some(f64::NAN)), None);
        assert_eq!(execution_timeout_ms(Some(1.5)), Some(1500));

        // A timeout rejection waits the timeout plus the grace.
        assert_eq!(
            timeout_release_plan(2.0),
            Some((3000, "timeout:2".to_string()))
        );
        assert_eq!(timeout_release_plan(0.0), None);
        // The abort rejection waits the grace with `Error("aborted")`.
        assert_eq!(abort_release_plan(1000), (1000, "aborted".to_string()));
        // Both are clamped to the timer ceiling.
        assert_eq!(clamp_timer_delay(MAX_TIMER_DELAY_MS + 10), MAX_TIMER_DELAY_MS);
        assert_eq!(
            abort_release_plan(MAX_TIMER_DELAY_MS + 10),
            (MAX_TIMER_DELAY_MS, "aborted".to_string())
        );
    }

    #[test]
    fn the_wrapper_is_installed_only_when_needed() {
        assert!(!needs_release_wrapper(false, None));
        assert!(needs_release_wrapper(true, None));
        assert!(needs_release_wrapper(false, Some(1500)));
        assert!(needs_release_wrapper(true, Some(1500)));
        // `onData` is gated on the release flag.
        assert!(on_data_release_guard(false));
        assert!(!on_data_release_guard(true));
    }

    #[test]
    fn the_extensions_registered_match_source() {
        let bash = project_command_bash_extension();
        assert_eq!(bash.name, HOST_EXTENSION_NAME);
        assert!(bash.hidden);
        assert!(!bash.default_active);
        assert_eq!(bash.tool_name, "bash");

        let powershell = project_command_powershell_extension();
        assert_eq!(powershell.name, POWERSHELL_HOST_EXTENSION_NAME);
        assert!(powershell.hidden);
        assert!(!powershell.default_active);
        assert_eq!(powershell.tool_name, "powershell");

        // Only the listed tools get an extension, bash first.
        let both = project_command_shell_extensions(&[
            "powershell".to_string(),
            "bash".to_string(),
        ]);
        assert_eq!(both.len(), 2);
        assert_eq!(both[0].tool_name, "bash");
        assert_eq!(both[1].tool_name, "powershell");
        assert_eq!(
            project_command_shell_extensions(&["read".to_string()]).len(),
            0
        );
        assert_eq!(
            project_command_shell_extensions(&["powershell".to_string()]).len(),
            1
        );
    }

    #[test]
    fn a_user_extension_owning_the_tool_wins() {
        let host_path = bash_host_extension_path();
        // The user's bash loads before the host extension and owns the tool.
        let base = LoadExtensionsResult {
            extensions: vec![
                LoadedExtension {
                    path: "/user/bash-ext".into(),
                    tools: vec!["bash".into()],
                },
                LoadedExtension {
                    path: host_path.clone(),
                    tools: vec!["bash".into()],
                },
            ],
            errors: vec![LoadError {
                path: host_path.clone(),
                error: conflict_error_text("bash", "/user/bash-ext"),
            }],
        };
        let preferred = prefer_user_bash_extension(&base);
        assert_eq!(preferred.extensions.len(), 1);
        assert_eq!(preferred.extensions[0].path, "/user/bash-ext");
        assert!(preferred.errors.is_empty());

        // Without a user owner the host extension stays, error and all.
        let base = LoadExtensionsResult {
            extensions: vec![LoadedExtension {
                path: host_path.clone(),
                tools: vec!["bash".into()],
            }],
            errors: vec![],
        };
        let preferred = prefer_user_bash_extension(&base);
        assert_eq!(preferred.extensions.len(), 1);
        assert_eq!(preferred.extensions[0].path, host_path);

        // A host extension that is not there at all.
        let empty = LoadExtensionsResult::default();
        assert_eq!(prefer_user_bash_extension(&empty), empty);

        // The user's extension loading *after* the host one does not win.
        let base = LoadExtensionsResult {
            extensions: vec![
                LoadedExtension {
                    path: host_path.clone(),
                    tools: vec!["bash".into()],
                },
                LoadedExtension {
                    path: "/user/bash-ext".into(),
                    tools: vec!["bash".into()],
                },
            ],
            errors: vec![],
        };
        assert_eq!(prefer_user_bash_extension(&base).extensions.len(), 2);
    }

    #[test]
    fn both_preferences_apply_in_order() {
        let base = LoadExtensionsResult {
            extensions: vec![
                LoadedExtension {
                    path: "/user/bash-ext".into(),
                    tools: vec!["bash".into()],
                },
                LoadedExtension {
                    path: "/user/powershell-ext".into(),
                    tools: vec!["powershell".into()],
                },
                LoadedExtension {
                    path: bash_host_extension_path(),
                    tools: vec!["bash".into()],
                },
                LoadedExtension {
                    path: powershell_host_extension_path(),
                    tools: vec!["powershell".into()],
                },
            ],
            errors: vec![],
        };
        let preferred = prefer_user_project_command_extensions(&base);
        assert_eq!(preferred.extensions.len(), 2);
        assert!(preferred
            .extensions
            .iter()
            .all(|extension| extension.path.starts_with("/user/")));
    }
}

#[cfg(test)]
mod project_command_env_depth_tests {
    use super::*;

    #[test]
    fn release_plan_matches_signal_and_timeout_guards() {
        let plan = project_command_release_plan(false, false, None, 1000);
        assert!(!plan.install);
        assert_eq!(plan.timeout, None);
        assert!(!plan.abort_on_start);

        let plan = project_command_release_plan(false, true, Some(2.0), 1000);
        assert!(plan.install);
        assert_eq!(plan.timeout, Some((3000, "timeout:2".to_string())));
        // No signal means no abort path even if aborted flag is set.
        assert!(!plan.abort_on_start);

        let plan = project_command_release_plan(true, true, None, 750);
        assert!(plan.install);
        assert_eq!(plan.timeout, None);
        assert!(plan.abort_on_start);
        // A zero/NaN timeout yields no timeout timer.
        assert_eq!(
            project_command_release_plan(true, false, Some(0.0), 1000).timeout,
            None
        );
        assert_eq!(
            project_command_release_plan(true, false, Some(f64::NAN), 1000).timeout,
            None
        );
    }

    #[test]
    fn shell_cache_rebuilds_when_path_changes_or_absent() {
        assert!(!shell_cache_matches(None, false, None));
        assert!(!shell_cache_matches(Some("/bin/bash"), false, Some("/bin/bash")));
        assert!(shell_cache_matches(Some("/bin/bash"), true, Some("/bin/bash")));
        assert!(shell_cache_matches(None, true, None));
        assert!(!shell_cache_matches(Some("/bin/bash"), true, Some("/bin/sh")));
        assert!(!shell_cache_matches(Some("/bin/bash"), true, None));
    }

    #[test]
    fn sanitizer_and_bin_dir_edge_cases() {
        // win32 folds NEXT_ prefix and password too.
        let env = vec![
            ("port".to_string(), "3000".to_string()),
            ("next_private".to_string(), "x".to_string()),
            ("pi_web_password".to_string(), "y".to_string()),
            ("Path".to_string(), "C:/a;;C:/b;".to_string()),
        ];
        let cleaned = sanitize_project_command_environment(&env, "win32");
        assert_eq!(cleaned.len(), 1);
        let mut cleaned = cleaned;
        let after = with_agent_bin_directory(&mut cleaned, "C:/agent", "win32");
        // Empty pieces are dropped; the existing Path spelling is preserved.
        assert_eq!(
            after,
            vec![("Path".to_string(), "C:/agent;C:/a;;C:/b;".to_string())]
        );
        // Already present later in the list keeps the value untouched.
        let mut present = vec![("PATH".to_string(), "/usr/bin::/agent/bin".to_string())];
        let before = present.clone();
        assert_eq!(with_agent_bin_directory(&mut present, "/agent/bin", "linux"), before);
    }

    #[test]
    fn conflict_text_and_powershell_preference_only_drops_matching_error() {
        let host = powershell_host_extension_path();
        assert_eq!(
            conflict_error_text("powershell", "/user/ps"),
            "Tool \"powershell\" conflicts with /user/ps"
        );
        let base = LoadExtensionsResult {
            extensions: vec![
                LoadedExtension { path: "/user/ps".into(), tools: vec!["powershell".into()] },
                LoadedExtension { path: host.clone(), tools: vec!["powershell".into()] },
            ],
            errors: vec![
                LoadError { path: host.clone(), error: conflict_error_text("powershell", "/user/ps") },
                LoadError { path: host.clone(), error: "other error".into() },
            ],
        };
        let preferred = prefer_user_powershell_extension(&base);
        assert_eq!(preferred.extensions.len(), 1);
        assert_eq!(preferred.errors.len(), 1);
        assert_eq!(preferred.errors[0].error, "other error");
    }
}
