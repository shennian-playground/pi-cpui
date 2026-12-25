//! Translated from pi-web `lib/builtin-extensions.ts`: the operator's MCP switch, the
//! Code mode sandbox self-test and its one-per-process result, the built-in
//! extensions a normal session, a subagent and a side chat load, and whether the
//! `extensions` settings leave each built-in on.
//!
//! TODO(untranslated): `createPiWebBuiltinExtensions`, `createSubagentMcpExtensions`,
//! `createSubagentCodemodeExtension` and `createSideChatBuiltinExtensions` wrap the
//! SDK's `createCodemodeExtension()` / `createMcpExtension()` factories and an
//! `McpHost`; there is no pi extension runtime here, so this file keeps the decisions
//! (which built-ins, in which order, under which switch) and not the factories.
//! TODO(untranslated): `runCodemodeSelfTest`'s `definition.execute()` and the QuickJS
//! worker (no sandbox here); only its verdict and its deadline accounting are kept.
//! TODO(untranslated): `JSON.parse` in `readSettingsExtensions` — the crate has no JSON
//! parser, so `settings_extensions` takes the parsed array.

pub const MODULE: &str = "lib/builtin-extensions.ts";

pub const MCP_DISABLE_VARIABLE: &str = "PI_WEB_DISABLE_MCP";

/// Whether the operator turned MCP off for the whole server. Any value other than
/// empty, `0`, or `false` counts: a switch that guards a server should not be undone
/// by spelling `yes` instead of `1`.
pub fn is_mcp_disabled_by_operator(environment: Option<&str>) -> bool {
    match environment.map(|value| value.trim().to_lowercase()) {
        None => false,
        Some(value) => !value.is_empty() && value != "0" && value != "false",
    }
}

/// `BuiltinFeatureStatus`: available, or the reason it is not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BuiltinFeatureStatus {
    Available,
    Unavailable { reason: String },
}

impl BuiltinFeatureStatus {
    pub fn available(&self) -> bool {
        matches!(self, Self::Available)
    }

    pub fn reason(&self) -> Option<&str> {
        match self {
            Self::Available => None,
            Self::Unavailable { reason } => Some(reason),
        }
    }
}

// ---------------------------------------------------------------------------
// Code mode sandbox self-test
// ---------------------------------------------------------------------------

pub const SELF_TEST_SCRIPT: &str = "return 6 * 7";
pub const SELF_TEST_OUTPUT: &str = "42";
pub const SELF_TEST_TIMEOUT_MS: u64 = 10_000;
/// How often the self-test's deadline counts time.
pub const SELF_TEST_TICK_MS: u64 = 100;
/// A failed self-test is run again by a session starting this long after it failed.
pub const SELF_TEST_RETRY_MS: u64 = 60_000;

/// `Math.min(SELF_TEST_TICK_MS, timeoutMs)`.
pub fn self_test_tick_ms(timeout_ms: u64) -> u64 {
    SELF_TEST_TICK_MS.min(timeout_ms)
}

/// The self-test's deadline, as `runCodemodeSelfTest` counts it.
///
/// The deadline counts only time the event loop was free to deliver the sandbox's
/// answer. A synchronous stall fires a plain timer before the poll phase hands over a
/// reply the worker already sent (#1615), so a late tick counts as at most two ticks,
/// and a loop that keeps stalling still gives up after three times the limit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelfTestDeadline {
    timeout_ms: u64,
    tick_ms: u64,
    started_at: u64,
    last: u64,
    counted: u64,
}

impl SelfTestDeadline {
    pub fn new(timeout_ms: u64, started_at: u64) -> Self {
        Self {
            timeout_ms,
            tick_ms: self_test_tick_ms(timeout_ms),
            started_at,
            last: started_at,
            counted: 0,
        }
    }

    pub fn timeout_ms(&self) -> u64 {
        self.timeout_ms
    }

    pub fn counted(&self) -> u64 {
        self.counted
    }

    /// One `setInterval` tick at `now`: true when the test has given up.
    pub fn tick(&mut self, now: u64) -> bool {
        self.counted += now.saturating_sub(self.last).min(2 * self.tick_ms);
        self.last = now;
        !(self.counted < self.timeout_ms && now.saturating_sub(self.started_at) < 3 * self.timeout_ms)
    }
}

/// The rejection's message when the sandbox never answered.
pub fn self_test_timeout_message(timeout_ms: u64) -> String {
    format!("the sandbox did not answer within {timeout_ms} ms")
}

/// `resultText()`: the `text` blocks' text, in order.
pub fn result_text(blocks: &[(String, Option<String>)]) -> Vec<String> {
    blocks
        .iter()
        .filter(|(kind, text)| kind == "text" && text.is_some())
        .map(|(_, text)| text.clone().unwrap_or_default())
        .collect()
}

/// `JSON.stringify(text)` for a string: the reason quotes the script's output.
pub fn json_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The verdict `runCodemodeSelfTest` reads out of the tool's result: an error result,
/// a missing `42` line, or a pass.
pub fn self_test_status(is_error: bool, content: &[(String, Option<String>)]) -> BuiltinFeatureStatus {
    let text = result_text(content);
    let joined = text.join(" ").trim().to_string();
    if is_error {
        let detail = if joined.is_empty() { "no output".to_string() } else { joined };
        return BuiltinFeatureStatus::Unavailable {
            reason: format!("the self-test script failed: {detail}"),
        };
    }
    if !text.iter().any(|line| line.trim() == SELF_TEST_OUTPUT) {
        return BuiltinFeatureStatus::Unavailable {
            reason: format!("the self-test script returned {}", json_string(&joined)),
        };
    }
    BuiltinFeatureStatus::Available
}

// Hot reload re-evaluates the module; `globalThis` keeps one self-test per process.
pub const CODEMODE_SANDBOX_KEY: &str = "pi-web.codemodeSandboxCheck";
pub const MCP_WARNED_KEY: &str = "pi-web.mcpOffWarned";

/// One `CodemodeSandboxCheck` in the process-wide store.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodemodeSandboxCheck {
    /// The result promise's settled value; `None` while it runs.
    pub settled: Option<BuiltinFeatureStatus>,
    /// Set once the test failed: a session starting from then on runs it again.
    pub retry_at: Option<u64>,
    /// The failure this run retries, which Settings keeps showing until it settles.
    pub previous: Option<BuiltinFeatureStatus>,
    pub failure: Option<BuiltinFeatureStatus>,
}

impl CodemodeSandboxCheck {
    pub fn started(previous: Option<BuiltinFeatureStatus>) -> Self {
        Self {
            settled: None,
            retry_at: None,
            previous,
            failure: None,
        }
    }

    /// The test settled at `now`: a pass is kept, a failure is retried after
    /// `SELF_TEST_RETRY_MS` and logged, as `checkCodemodeSandbox` does.
    pub fn settle(&mut self, status: BuiltinFeatureStatus, now: u64) -> Option<String> {
        self.settled = Some(status.clone());
        if status.available() {
            return None;
        }
        self.failure = Some(status.clone());
        self.retry_at = Some(now + SELF_TEST_RETRY_MS);
        Some(format!(
            "[pi-web] Code mode is off: {}",
            status.reason().unwrap_or_default()
        ))
    }
}

/// Whether `checkCodemodeSandbox()` runs the test again instead of reusing the stored
/// result: never started, or a failure whose retry time has come.
pub fn sandbox_check_starts(current: Option<&CodemodeSandboxCheck>, now: u64) -> bool {
    match current {
        None => true,
        Some(check) => match check.retry_at {
            None => false,
            Some(retry_at) => now >= retry_at,
        },
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CodemodeSandboxPeek {
    NotChecked,
    Checked(BuiltinFeatureStatus),
}

/// `peekCodemodeSandbox()` once the race against "not settled" is decided: a settled
/// result wins, then the failure being retried, and only then is it unchecked.
pub fn peek_codemode_sandbox(check: Option<&CodemodeSandboxCheck>) -> CodemodeSandboxPeek {
    let Some(check) = check else {
        return CodemodeSandboxPeek::NotChecked;
    };
    if let Some(status) = &check.settled {
        return CodemodeSandboxPeek::Checked(status.clone());
    }
    match &check.previous {
        Some(status) => CodemodeSandboxPeek::Checked(status.clone()),
        None => CodemodeSandboxPeek::NotChecked,
    }
}

// ---------------------------------------------------------------------------
// MCP
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum McpRuntimeResult {
    Available,
    Unavailable { reason: String },
}

/// `mcpRuntimeFromInternals()`: the operator's switch first, then the SDK internals.
pub fn mcp_runtime_from_internals(
    internals_ok: bool,
    internals_reason: &str,
    environment: Option<&str>,
) -> McpRuntimeResult {
    if is_mcp_disabled_by_operator(environment) {
        return McpRuntimeResult::Unavailable {
            reason: format!("{MCP_DISABLE_VARIABLE} is set"),
        };
    }
    if !internals_ok {
        return McpRuntimeResult::Unavailable {
            reason: internals_reason.to_string(),
        };
    }
    McpRuntimeResult::Available
}

/// The warning `loadMcpRuntime()` logs: the operator's switch is deliberate and needs
/// none, a failed adapter does, and one reason is logged once per process.
/// Returns the value to store under `MCP_WARNED_KEY` and the line to log.
pub fn mcp_off_warning(
    runtime: &McpRuntimeResult,
    warned: Option<&str>,
    environment: Option<&str>,
) -> Option<(String, String)> {
    let reason = match runtime {
        McpRuntimeResult::Available => return None,
        McpRuntimeResult::Unavailable { reason } => reason,
    };
    if is_mcp_disabled_by_operator(environment) {
        return None;
    }
    if warned == Some(reason.as_str()) {
        return None;
    }
    Some((reason.clone(), format!("[pi-web] MCP is off: {reason}")))
}

/// `LoadedMcpConfig` as the SDK's MCP extension receives it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LoadedMcpConfig {
    pub servers: Vec<String>,
    pub errors: Vec<String>,
    /// `mcp.json`'s file-level `autoEnableCodemode`, when the file has one.
    pub auto_enable_codemode: Option<bool>,
}

/// The body of `loadConfig`: pi-web decides which servers a session connects, so the
/// extension connects none, and only the file-level `autoEnableCodemode` survives.
pub fn load_mcp_extension_config(auto_enable_codemode: Option<bool>) -> LoadedMcpConfig {
    LoadedMcpConfig {
        servers: Vec::new(),
        errors: Vec::new(),
        auto_enable_codemode,
    }
}

/// `createMcpExtensionConfigLoader`'s callback, with the throwing read: `load` gets the
/// `cwd` and the freshly read project-trust decision; `None` means it threw, and an
/// unreadable file is reported where servers are managed, not on every session start.
pub fn load_mcp_extension_config_guarded(
    cwd: &str,
    may_read_project_config: impl Fn(&str) -> bool,
    load: impl FnOnce(&str, bool) -> Option<bool>,
) -> LoadedMcpConfig {
    match load(cwd, may_read_project_config(cwd)) {
        Some(auto_enable_codemode) => load_mcp_extension_config(Some(auto_enable_codemode)),
        None => load_mcp_extension_config(None),
    }
}

// ---------------------------------------------------------------------------
// Whether the settings switch a built-in off
// ---------------------------------------------------------------------------

pub const BUILTIN_EXTENSION_NAMES: [&str; 3] = ["codemode", "tool-search", "mcp"];

/// `CONFIG_DIR_NAME` from the SDK: a project's settings live in `.pi/settings.json`.
pub const CONFIG_DIR_NAME: &str = ".pi";

/// The extension's own startup wait is disabled: the MCP host already waited, and Stop
/// ends its wait, while the extension's wait ignores Stop.
pub const MCP_STARTUP_WAIT_MS: u64 = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsScope {
    Global,
    Project,
}

impl SettingsScope {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Global => "global",
            Self::Project => "project",
        }
    }
}

/// `BuiltinExtensionSwitch`: whether a settings file's `extensions` entry leaves the
/// built-in on, and which file that was.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuiltinExtensionSwitch {
    pub enabled: bool,
    /// The settings file whose `extensions` entry turns it off.
    pub settings_path: Option<String>,
    /// What the global settings alone make of it, when a trusted project's list was read.
    pub global: Option<Box<BuiltinExtensionSwitch>>,
}

/// The resource the SDK's package manager resolves for a built-in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedBuiltinResource {
    /// `builtin:<name>`.
    pub path: String,
    pub enabled: bool,
    pub scope: SettingsScope,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettingsPaths {
    pub global: String,
    pub project: String,
}

/// One built-in's switch, from the resource the package manager resolved for it.
pub fn builtin_switch(
    resource: Option<&ResolvedBuiltinResource>,
    paths: &SettingsPaths,
) -> BuiltinExtensionSwitch {
    let enabled = resource.map(|resource| resource.enabled).unwrap_or(true);
    if enabled {
        return BuiltinExtensionSwitch {
            enabled,
            settings_path: None,
            global: None,
        };
    }
    let scope = resource.map(|resource| resource.scope).unwrap_or(SettingsScope::Global);
    BuiltinExtensionSwitch {
        enabled,
        settings_path: Some(match scope {
            SettingsScope::Project => paths.project.clone(),
            SettingsScope::Global => paths.global.clone(),
        }),
        global: None,
    }
}

/// `resolveBuiltinSwitches()`'s tail: the switches of the three built-ins, keyed by name.
pub fn switches_from_resources(
    resources: &[ResolvedBuiltinResource],
    paths: &SettingsPaths,
) -> Vec<(&'static str, BuiltinExtensionSwitch)> {
    BUILTIN_EXTENSION_NAMES
        .iter()
        .map(|name| {
            let path = format!("builtin:{name}");
            let resource = resources.iter().find(|resource| resource.path == path);
            (*name, builtin_switch(resource, paths))
        })
        .collect()
}

/// The SDK's package manager, which is what decides which patterns switch a built-in
/// off: `-builtin:mcp`, a `!` pattern matching it, or a trusted project's own entry.
pub trait BuiltinSwitchResolver {
    /// `packageManager.resolve(...)`: one resource per built-in, `builtin:<name>` paths.
    fn resolve(&self, lists: &[(SettingsScope, Option<Vec<String>>)]) -> Vec<ResolvedBuiltinResource>;
}

/// `readBuiltinExtensionSwitches()`: the effective switch of each built-in, plus the
/// global answer when a trusted project has an `extensions` list of its own.
pub fn read_builtin_extension_switches(
    resolver: &dyn BuiltinSwitchResolver,
    agent_dir: &str,
    cwd: Option<&str>,
    project_trusted: bool,
    global_extensions: Option<Vec<String>>,
    project_extensions: Option<Vec<String>>,
) -> Vec<(&'static str, BuiltinExtensionSwitch)> {
    let project_trusted = cwd.is_some() && project_trusted;
    let cwd = cwd.unwrap_or(agent_dir);
    let paths = SettingsPaths {
        global: format!("{}/settings.json", agent_dir.trim_end_matches('/')),
        project: format!(
            "{}/{}/settings.json",
            cwd.trim_end_matches('/'),
            CONFIG_DIR_NAME
        ),
    };
    let project = if project_trusted { project_extensions } else { None };
    let resources = resolver.resolve(&[
        (SettingsScope::Global, global_extensions.clone()),
        (SettingsScope::Project, project.clone()),
    ]);
    let mut switches = switches_from_resources(&resources, &paths);
    if project.is_none() {
        return switches;
    }
    let global_only = resolver.resolve(&[(SettingsScope::Global, global_extensions)]);
    let global_switches = switches_from_resources(&global_only, &paths);
    for (name, switch) in switches.iter_mut() {
        if let Some((_, global)) = global_switches.iter().find(|(other, _)| other == name) {
            switch.global = Some(Box::new(global.clone()));
        }
    }
    switches
}

/// A byte-order mark is allowed at the head of a settings file.
pub fn strip_bom(text: &str) -> &str {
    text.strip_prefix('\u{feff}').unwrap_or(text)
}

/// A settings file's `extensions` list, filtered to its string entries; `None` when the
/// file has no array there, which counts as no list at all.
pub fn settings_extensions(parsed: Option<Vec<Option<String>>>) -> Option<Vec<String>> {
    parsed.map(|entries| entries.into_iter().flatten().collect())
}

// ---------------------------------------------------------------------------
// The list
// ---------------------------------------------------------------------------

/// A normal session's built-ins, in the CLI's order, then the MCP host.
pub fn normal_session_builtin_order() -> Vec<&'static str> {
    BUILTIN_EXTENSION_NAMES.to_vec()
}

/// `createMcpBuiltins()`: `tool-search`, `mcp`, and the host that decides which servers
/// `mcp` connects.
pub fn subagent_builtin_order() -> Vec<&'static str> {
    vec!["tool-search", "mcp"]
}

/// A side chat loads `codemode` alone, and connects no MCP server (ADR 0007).
pub fn side_chat_builtin_order() -> Vec<&'static str> {
    vec!["codemode"]
}

/// A built-in that cannot run keeps its `builtin:<name>` entry, so a setting that names
/// it neither errors nor changes meaning.
pub fn builtin_available(sandbox: &BuiltinFeatureStatus) -> bool {
    sandbox.available()
}

/// The error `createSubagentCodemodeExtension` throws when the sandbox cannot run.
pub fn codemode_unavailable_message(sandbox: &BuiltinFeatureStatus) -> String {
    format!("Code mode is unavailable: {}", sandbox.reason().unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_operator_switch_reads_any_value_but_empty_zero_and_false() {
        assert!(!is_mcp_disabled_by_operator(None));
        assert!(!is_mcp_disabled_by_operator(Some("")));
        assert!(!is_mcp_disabled_by_operator(Some("  ")));
        assert!(!is_mcp_disabled_by_operator(Some("0")));
        assert!(!is_mcp_disabled_by_operator(Some("FALSE")));
        assert!(is_mcp_disabled_by_operator(Some("1")));
        assert!(is_mcp_disabled_by_operator(Some(" yes ")));
        assert_eq!(MCP_DISABLE_VARIABLE, "PI_WEB_DISABLE_MCP");
    }

    #[test]
    fn self_test_numbers_match_the_source() {
        assert_eq!(SELF_TEST_SCRIPT, "return 6 * 7");
        assert_eq!(SELF_TEST_OUTPUT, "42");
        assert_eq!(SELF_TEST_TIMEOUT_MS, 10_000);
        assert_eq!(SELF_TEST_TICK_MS, 100);
        assert_eq!(SELF_TEST_RETRY_MS, 60_000);
        assert_eq!(self_test_tick_ms(10_000), 100);
        assert_eq!(self_test_tick_ms(50), 50);
    }

    #[test]
    fn a_stall_counts_as_two_ticks_at_most() {
        let mut deadline = SelfTestDeadline::new(10_000, 0);
        assert!(!deadline.tick(1_000)); // one stall of 1000ms counts as 200
        assert_eq!(deadline.counted(), 200);
        assert!(!deadline.tick(10_200));
        assert_eq!(deadline.counted(), 400);
    }

    #[test]
    fn the_deadline_gives_up_at_the_limit_or_three_times_it() {
        let mut deadline = SelfTestDeadline::new(100, 0);
        // Ticks every 60ms count 60 each: 120 after two ticks.
        assert!(!deadline.tick(60));
        assert!(deadline.tick(120));

        let mut stalled = SelfTestDeadline::new(10_000, 0);
        // Each stall counts 200: the counted total lags far behind the clock.
        // A stall counts at most two ticks, so the counted total reaches 10_000 ms first.
        let mut gave_up_at = None;
        for now in (500..30_000).step_by(500) {
            if stalled.tick(now) {
                gave_up_at = Some(now);
                break;
            }
        }
        assert_eq!(gave_up_at, Some(25_000), "the counted total reached the limit");
    }

    #[test]
    fn the_verdict_reads_the_tool_result() {
        assert_eq!(
            self_test_status(false, &[("text".to_string(), Some("42".to_string()))]),
            BuiltinFeatureStatus::Available
        );
        assert_eq!(
            self_test_status(false, &[("text".to_string(), Some("  42 \n".to_string()))]),
            BuiltinFeatureStatus::Available
        );
        assert_eq!(
            self_test_status(true, &[]),
            BuiltinFeatureStatus::Unavailable {
                reason: "the self-test script failed: no output".to_string()
            }
        );
        assert_eq!(
            self_test_status(false, &[("text".to_string(), Some("41".to_string()))]),
            BuiltinFeatureStatus::Unavailable {
                reason: "the self-test script returned \"41\"".to_string()
            }
        );
        assert_eq!(
            self_test_status(false, &[("image".to_string(), Some("42".to_string()))]),
            BuiltinFeatureStatus::Unavailable {
                reason: "the self-test script returned \"\"".to_string()
            }
        );
        assert_eq!(self_test_timeout_message(10_000), "the sandbox did not answer within 10000 ms");
    }

    #[test]
    fn json_string_escapes_like_json_stringify() {
        assert_eq!(json_string("41"), "\"41\"");
        assert_eq!(json_string("a\"b\\c\nd"), "\"a\\\"b\\\\c\\nd\"");
        assert_eq!(json_string("\u{1}"), "\"\\u0001\"");
    }

    #[test]
    fn a_pass_is_kept_and_a_failure_retried_a_minute_later() {
        let mut check = CodemodeSandboxCheck::started(None);
        assert_eq!(check.settle(BuiltinFeatureStatus::Available, 1_000), None);
        assert_eq!(check.settled, Some(BuiltinFeatureStatus::Available));
        assert_eq!(check.retry_at, None);
        assert_eq!(
            peek_codemode_sandbox(Some(&check)),
            CodemodeSandboxPeek::Checked(BuiltinFeatureStatus::Available)
        );

        let failure = BuiltinFeatureStatus::Unavailable {
            reason: "the self-test script failed: no output".to_string(),
        };
        let mut failing = CodemodeSandboxCheck::started(None);
        assert_eq!(
            failing.settle(failure.clone(), 1_000),
            Some("[pi-web] Code mode is off: the self-test script failed: no output".to_string())
        );
        assert_eq!(failing.retry_at, Some(61_000));
        assert_eq!(failing.failure, Some(failure.clone()));
        assert!(!sandbox_check_starts(Some(&failing), 60_999));
        assert!(sandbox_check_starts(Some(&failing), 61_000));

        let retrying = CodemodeSandboxCheck::started(Some(failure.clone()));
        // The failure being retried stays reported until the new run settles.
        assert_eq!(
            peek_codemode_sandbox(Some(&retrying)),
            CodemodeSandboxPeek::Checked(failure)
        );
        assert_eq!(peek_codemode_sandbox(None), CodemodeSandboxPeek::NotChecked);
    }

    #[test]
    fn mcp_is_off_only_for_a_deliberate_switch_or_a_failed_adapter() {
        assert_eq!(
            mcp_runtime_from_internals(true, "", Some("1")),
            McpRuntimeResult::Unavailable {
                reason: "PI_WEB_DISABLE_MCP is set".to_string()
            }
        );
        assert_eq!(
            mcp_runtime_from_internals(false, "no sdk", None),
            McpRuntimeResult::Unavailable {
                reason: "no sdk".to_string()
            }
        );
        assert_eq!(mcp_runtime_from_internals(true, "", None), McpRuntimeResult::Available);

        let failed = McpRuntimeResult::Unavailable {
            reason: "no sdk".to_string(),
        };
        assert_eq!(
            mcp_off_warning(&failed, None, None),
            Some(("no sdk".to_string(), "[pi-web] MCP is off: no sdk".to_string()))
        );
        assert_eq!(mcp_off_warning(&failed, Some("no sdk"), None), None);
        assert_eq!(mcp_off_warning(&failed, None, Some("yes")), None);
        assert_eq!(mcp_off_warning(&McpRuntimeResult::Available, None, None), None);
    }

    #[test]
    fn the_config_loader_keeps_only_the_file_level_flag() {
        assert_eq!(
            load_mcp_extension_config_guarded("/repo", |_| true, |cwd, trusted| {
                assert_eq!(cwd, "/repo");
                assert!(trusted);
                Some(true)
            }),
            LoadedMcpConfig {
                servers: vec![],
                errors: vec![],
                auto_enable_codemode: Some(true),
            }
        );
        assert_eq!(
            load_mcp_extension_config_guarded("/repo", |_| true, |_, _| None),
            LoadedMcpConfig::default()
        );
        assert_eq!(load_mcp_extension_config(Some(false)).servers.len(), 0);
        assert_eq!(MCP_STARTUP_WAIT_MS, 0);
    }

    #[test]
    fn a_builtin_stays_on_unless_a_settings_file_turns_it_off() {
        let paths = SettingsPaths {
            global: "/home/u/.pi/agent/settings.json".to_string(),
            project: "/repo/.pi/settings.json".to_string(),
        };
        assert_eq!(
            builtin_switch(None, &paths),
            BuiltinExtensionSwitch {
                enabled: true,
                settings_path: None,
                global: None
            }
        );
        let off_in_project = ResolvedBuiltinResource {
            path: "builtin:mcp".to_string(),
            enabled: false,
            scope: SettingsScope::Project,
        };
        assert_eq!(
            builtin_switch(Some(&off_in_project), &paths),
            BuiltinExtensionSwitch {
                enabled: false,
                settings_path: Some("/repo/.pi/settings.json".to_string()),
                global: None
            }
        );
        let off_in_global = ResolvedBuiltinResource {
            path: "builtin:codemode".to_string(),
            enabled: false,
            scope: SettingsScope::Global,
        };
        assert_eq!(
            builtin_switch(Some(&off_in_global), &paths).settings_path,
            Some("/home/u/.pi/agent/settings.json".to_string())
        );
        assert_eq!(
            switches_from_resources(&[off_in_project], &paths)
                .iter()
                .map(|(name, switch)| (*name, switch.enabled))
                .collect::<Vec<_>>(),
            vec![("codemode", true), ("tool-search", true), ("mcp", false)]
        );
    }

    #[test]
    fn a_project_list_adds_the_global_answer() {
        struct Fixed;
        impl BuiltinSwitchResolver for Fixed {
            fn resolve(
                &self,
                lists: &[(SettingsScope, Option<Vec<String>>)],
            ) -> Vec<ResolvedBuiltinResource> {
                let mut out = Vec::new();
                let project_off = lists
                    .iter()
                    .any(|(scope, list)| *scope == SettingsScope::Project && list.as_ref().is_some_and(|list| !list.is_empty()));
                for name in BUILTIN_EXTENSION_NAMES {
                    let project_says_off = project_off && name == "mcp";
                    out.push(ResolvedBuiltinResource {
                        path: format!("builtin:{name}"),
                        enabled: !project_says_off,
                        scope: if project_says_off {
                            SettingsScope::Project
                        } else {
                            SettingsScope::Global
                        },
                    });
                }
                out
            }
        }

        let switches = read_builtin_extension_switches(
            &Fixed,
            "/home/u/.pi/agent",
            Some("/repo"),
            true,
            None,
            Some(vec!["-builtin:mcp".to_string()]),
        );
        let mcp = switches.iter().find(|(name, _)| *name == "mcp").unwrap().1.clone();
        assert!(!mcp.enabled);
        assert_eq!(mcp.settings_path, Some("/repo/.pi/settings.json".to_string()));
        assert_eq!(
            mcp.global,
            Some(Box::new(BuiltinExtensionSwitch {
                enabled: true,
                settings_path: None,
                global: None
            }))
        );

        // Without a `cwd`, only the global settings count, whatever the trust flag says.
        let global_only = read_builtin_extension_switches(&Fixed, "/agent", None, true, None, Some(vec!["-builtin:mcp".to_string()]));
        let mcp = global_only.iter().find(|(name, _)| *name == "mcp").unwrap().1.clone();
        assert!(mcp.enabled);
        assert_eq!(mcp.global, None);
        assert_eq!(global_only[0].0, "codemode");
    }

    #[test]
    fn the_settings_lists_are_read_as_the_manager_reads_them() {
        assert_eq!(strip_bom("\u{feff}{}"), "{}");
        assert_eq!(strip_bom("{}"), "{}");
        assert_eq!(
            settings_extensions(Some(vec![Some("a".to_string()), None, Some("b".to_string())])),
            Some(vec!["a".to_string(), "b".to_string()])
        );
        assert_eq!(settings_extensions(None), None);
        assert_eq!(normal_session_builtin_order(), vec!["codemode", "tool-search", "mcp"]);
        assert_eq!(subagent_builtin_order(), vec!["tool-search", "mcp"]);
        assert_eq!(side_chat_builtin_order(), vec!["codemode"]);
        assert_eq!(CONFIG_DIR_NAME, ".pi");
        assert_eq!(
            codemode_unavailable_message(&BuiltinFeatureStatus::Unavailable {
                reason: "no worker".to_string()
            }),
            "Code mode is unavailable: no worker"
        );
    }
}


#[cfg(test)]
mod builtin_extensions_depth_tests {
    use super::*;

    struct GlobalOnly;

    impl BuiltinSwitchResolver for GlobalOnly {
        fn resolve(
            &self,
            lists: &[(SettingsScope, Option<Vec<String>>)],
        ) -> Vec<ResolvedBuiltinResource> {
            BUILTIN_EXTENSION_NAMES
                .iter()
                .map(|name| {
                    let off_in = |scope: SettingsScope| {
                        lists.iter().any(|(candidate, list)| {
                            *candidate == scope
                                && list.as_ref().is_some_and(|entries| {
                                    entries.iter().any(|entry| entry == &format!("-builtin:{name}"))
                                })
                        })
                    };
                    let project_off = off_in(SettingsScope::Project);
                    let global_off = off_in(SettingsScope::Global);
                    ResolvedBuiltinResource {
                        path: format!("builtin:{name}"),
                        enabled: !(project_off || global_off),
                        scope: if project_off {
                            SettingsScope::Project
                        } else {
                            SettingsScope::Global
                        },
                    }
                })
                .collect()
        }
    }

    #[test]
    fn a_throwing_config_read_omits_the_codemode_flag() {
        let config = load_mcp_extension_config_guarded(
            "/repo/project",
            |cwd| cwd == "/repo/project",
            |cwd, trusted| {
                assert_eq!(cwd, "/repo/project");
                assert!(trusted);
                None
            },
        );
        assert_eq!(config, LoadedMcpConfig::default());
    }

    #[test]
    fn the_guarded_loader_passes_the_fresh_trust_decision() {
        let config = load_mcp_extension_config_guarded(
            "/untrusted",
            |_| false,
            |_cwd, trusted| Some(trusted),
        );
        assert_eq!(config.auto_enable_codemode, Some(false));
        assert!(config.servers.is_empty());
        assert!(config.errors.is_empty());
    }

    #[test]
    fn a_global_switch_is_reported_separately_from_a_project_override() {
        let switches = read_builtin_extension_switches(
            &GlobalOnly,
            "/agent",
            Some("/repo"),
            true,
            Some(vec!["-builtin:codemode".to_string()]),
            Some(vec!["-builtin:mcp".to_string()]),
        );
        let mcp = &switches.iter().find(|(name, _)| *name == "mcp").unwrap().1;
        assert!(!mcp.enabled);
        assert_eq!(mcp.settings_path.as_deref(), Some("/repo/.pi/settings.json"));
        assert_eq!(mcp.global.as_ref().map(|global| global.enabled), Some(true));

        let codemode = &switches.iter().find(|(name, _)| *name == "codemode").unwrap().1;
        assert!(!codemode.enabled);
        assert_eq!(codemode.global.as_ref().map(|global| global.enabled), Some(false));
    }

    #[test]
    fn an_untrusted_project_does_not_contribute_its_extension_list() {
        let switches = read_builtin_extension_switches(
            &GlobalOnly,
            "/agent",
            Some("/repo"),
            false,
            Some(vec!["-builtin:codemode".to_string()]),
            Some(vec!["-builtin:mcp".to_string()]),
        );
        let mcp = &switches.iter().find(|(name, _)| *name == "mcp").unwrap().1;
        assert!(mcp.enabled);
        assert_eq!(mcp.global, None);
        let codemode = &switches.iter().find(|(name, _)| *name == "codemode").unwrap().1;
        assert!(!codemode.enabled);
        assert_eq!(codemode.settings_path.as_deref(), Some("/agent/settings.json"));
    }

    #[test]
    fn the_self_test_verdict_joins_multiple_text_blocks() {
        let status = self_test_status(
            false,
            &[
                ("text".to_string(), Some("41".to_string())),
                ("image".to_string(), Some("42".to_string())),
            ],
        );
        assert_eq!(
            status,
            BuiltinFeatureStatus::Unavailable {
                reason: "the self-test script returned \"41\"".to_string()
            }
        );
        assert_eq!(
            self_test_status(
                true,
                &[("text".to_string(), Some("boom".to_string()))]
            ),
            BuiltinFeatureStatus::Unavailable {
                reason: "the self-test script failed: boom".to_string()
            }
        );
    }
}
