//! Translated from pi-web lib/agent-session-wrapper.ts, function by function, as far as it is
//! not the SDK session.
//!
//! The wrapper's rules that stand on their own: the command table `send()` checks, the
//! environment's idle and shutdown deadlines, the active tools of a coding tool selection, and
//! the messages it refuses or reports with. The `AgentSessionWrapper` class itself drives the
//! SDK session, its extensions and its timers, which are the host's.

pub const AWAITING_INPUT_PUSH_DELAY_MS: u64 = 20_000;
pub const REPLACED_SOURCE_POLL_MS: u64 = 50;

/// Startup notices kept for later streams: the loader's (capped), the model, then
/// `session_start` errors.
pub const STARTUP_NOTICE_LIMIT: usize = 20;

/// A running `!` command's output tail sent to the page (UTF-16 units), and how often.
pub const BASH_OUTPUT_TAIL_CHARS: usize = 16 * 1024;
pub const BASH_OUTPUT_INTERVAL_MS: u64 = 150;

/// The events that reset the idle timer.
pub const IDLE_RESET_EVENT_TYPES: [&str; 3] = ["agent_end", "agent_settled", "compaction_end"];

pub const DEFAULT_SESSION_IDLE_TIMEOUT_MS: u64 = 10 * 60 * 1000;
pub const DEFAULT_SESSION_SHUTDOWN_DEADLINE_MS: u64 = 5_000;

/// Bounds `set_model`'s offline provider refresh, as pi's model selector bounds its own.
pub const MODEL_REFRESH_TIMEOUT_MS: u64 = 15_000;

/// Node's timer limit: larger values are clamped by `setTimeout`.
pub const MAX_TIMER_MS: u64 = 2_147_483_647;

/// `MCP_WAIT_STOPPED_MESSAGE`.
pub const MCP_WAIT_STOPPED_MESSAGE: &str =
    "Stopped while MCP servers were connecting; the message was not sent.";

/// pi writes a session file at the first user message, so a session with no conversation on
/// disk has nothing to copy from yet.
pub const UNSAVED_SESSION_FORK_ERROR: &str =
    "This session has not been saved yet. Send a message before forking it.";

/// `CODING_TOOL_NAMES`.
pub const CODING_TOOL_NAMES: [&str; 8] =
    ["read", "bash", "powershell", "edit", "write", "grep", "find", "ls"];

/// The SDK's `DEFAULT_THINKING_LEVEL` (dist/core/defaults.js), which it does not export.
pub const SDK_DEFAULT_THINKING_LEVEL: &str = "medium";

/// `ctx.mode` for extensions. pi's docs tell authors to guard `custom()` with
/// `ctx.mode === "tui"`, and pi's RPC mode answers `custom()` with nothing; this page renders
/// it, so extensions are told they run in the TUI.
pub const EXTENSION_MODE: &str = "tui";

/// Tools that belong to the session, not to a branch of it: the ones that reach other tools,
/// and pi-web's subagent tools, which the built-in subagent setting switches on for the whole
/// session. Navigation keeps them although the target branch was recorded without them.
pub const SESSION_TOOL_NAMES: [&str; 6] = [
    "codemode",
    "tool_search",
    "Agent",
    "get_subagent_result",
    "steer_subagent",
    "stop_subagent",
];

/// What `send()` checks of a command before it runs it. A command not listed has none of these.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CommandRule {
    /// Reads, or answers the page: allowed while a fork or clone copies the session, and not
    /// counted among the session commands that a copy waits out.
    pub read_only: bool,
    /// Waits until the extensions are bound: their commands, completions and input hooks.
    pub waits_for_extensions: bool,
    /// Carries images for the model, checked before anything else.
    pub carries_images: bool,
    /// Copies the session: refused while another session command runs.
    pub copies_session: bool,
}

const fn rule(
    read_only: bool,
    waits_for_extensions: bool,
    carries_images: bool,
    copies_session: bool,
) -> CommandRule {
    CommandRule {
        read_only,
        waits_for_extensions,
        carries_images,
        copies_session,
    }
}

/// `COMMAND_RULES`.
pub const COMMAND_RULES: [(&str, CommandRule); 17] = [
    ("prompt", rule(false, true, true, false)),
    ("steer", rule(false, true, true, false)),
    ("follow_up", rule(false, true, true, false)),
    ("get_commands", rule(true, true, false, false)),
    ("get_argument_completions", rule(true, true, false, false)),
    ("get_state", rule(true, false, false, false)),
    ("get_session_stats", rule(true, false, false, false)),
    ("get_last_assistant_text", rule(true, false, false, false)),
    ("get_tools", rule(true, false, false, false)),
    ("extension_ui_response", rule(true, false, false, false)),
    ("extension_ui_input", rule(true, false, false, false)),
    ("extension_ui_resize", rule(true, false, false, false)),
    ("extension_footer_resize", rule(true, false, false, false)),
    ("custom_ui_result", rule(true, false, false, false)),
    ("custom_ui_message", rule(true, false, false, false)),
    ("fork", rule(false, false, false, true)),
    ("clone", rule(false, false, false, true)),
];

/// `commandRule()`: a command not listed has no rule.
pub fn command_rule(command_type: &str) -> CommandRule {
    COMMAND_RULES
        .iter()
        .find(|(name, _)| *name == command_type)
        .map(|(_, rule)| *rule)
        .unwrap_or_default()
}

/// `isReadOnlyCommand()`: true for a command that only reads or answers the page — it appends
/// nothing to the session file and branches from nothing, so it cannot leave another process's
/// entries behind.
pub fn is_read_only_command(command_type: &str) -> bool {
    command_rule(command_type).read_only
}

/// `isIdleResetEvent()`.
pub fn is_idle_reset_event_type(event_type: &str) -> bool {
    IDLE_RESET_EVENT_TYPES.contains(&event_type)
}

/// `isSessionTool()`: a tool that belongs to the session rather than to a branch of it.
pub fn is_session_tool(name: &str) -> bool {
    SESSION_TOOL_NAMES.contains(&name)
}

/// `chatOnlyExtensionModelError()`: Chat only loads no extensions, so a provider one registers
/// is missing from its runtime (#804). Said instead of "Model not found", or pi's "No API key
/// found" for a session left without a model.
pub fn chat_only_extension_model_error(provider: &str, model_id: &str) -> (String, u16) {
    (
        format!(
            "{}/{} is provided by an extension, and Chat only loads no extensions. Choose another model or tool preset.",
            provider, model_id
        ),
        409,
    )
}

/// `resolveSessionIdleTimeoutMs()`: an unset/blank value is the 10-minute default, `0` disables
/// idle shutdown, and positive values up to Node's timer limit are used as-is. Invalid or
/// out-of-range values fall back to the default, with the warning returned alongside.
fn parse_js_number(raw: &str) -> Option<f64> {
    let text = raw.trim();
    let literal = |prefix: &str, radix: u32| {
        text.strip_prefix(prefix)
            .or_else(|| text.strip_prefix(&prefix.to_ascii_uppercase()))
            .and_then(|digits| u128::from_str_radix(digits, radix).ok())
            .map(|value| value as f64)
    };
    literal("0x", 16)
        .or_else(|| literal("0o", 8))
        .or_else(|| literal("0b", 2))
        .or_else(|| text.parse::<f64>().ok())
}

pub fn resolve_session_idle_timeout_ms(raw_value: Option<&str>) -> (u64, Option<String>) {
    if let Some(raw_value) = raw_value {
        if !raw_value.trim().is_empty() {
            if let Some(parsed) = parse_js_number(raw_value) {
                if parsed.is_finite() && (0.0..=MAX_TIMER_MS as f64).contains(&parsed) {
                    return (parsed as u64, None);
                }
            }
            return (
                DEFAULT_SESSION_IDLE_TIMEOUT_MS,
                Some(format!(
                    "[pi-web] invalid PI_WEB_IDLE_TIMEOUT_MS \"{}\", falling back to 10 minutes",
                    raw_value
                )),
            );
        }
    }
    (DEFAULT_SESSION_IDLE_TIMEOUT_MS, None)
}

/// `resolveSessionShutdownDeadlineMs()`: an unset/blank value is the 5-second default, and
/// positive values up to Node's timer limit are used as-is. `0`, invalid and out-of-range
/// values fall back to the default: shutdown always has a deadline.
pub fn resolve_session_shutdown_deadline_ms(raw_value: Option<&str>) -> (u64, Option<String>) {
    if let Some(raw_value) = raw_value {
        if !raw_value.trim().is_empty() {
            if let Some(parsed) = parse_js_number(raw_value) {
                if parsed.is_finite() && parsed > 0.0 && parsed <= MAX_TIMER_MS as f64 {
                    return (parsed as u64, None);
                }
            }
            return (
                DEFAULT_SESSION_SHUTDOWN_DEADLINE_MS,
                Some(format!(
                    "[pi-web] invalid PI_WEB_SHUTDOWN_DEADLINE_MS \"{}\", falling back to 5 seconds",
                    raw_value
                )),
            );
        }
    }
    (DEFAULT_SESSION_SHUTDOWN_DEADLINE_MS, None)
}

/// `isCompactionInProgressError()`: pi's "Cannot submit a prompt while compaction is in
/// progress" rejection.
pub fn is_compaction_in_progress_error(message: &str) -> bool {
    message.to_lowercase().contains("compaction is in progress")
}

/// `createBashOutputSnapshots()`'s tail: the newest `BASH_OUTPUT_TAIL_CHARS` code units of the
/// output. A cut that would split a surrogate pair drops the half, which a JS string keeps.
pub fn bash_output_tail(tail: &str, chunk: &str) -> String {
    let joined = format!("{}{}", tail, chunk);
    let units: Vec<(char, usize)> = joined.chars().map(|ch| (ch, ch.len_utf16())).collect();
    let total: usize = units.iter().map(|(_, width)| *width).sum();
    if total <= BASH_OUTPUT_TAIL_CHARS {
        return joined;
    }
    let mut skip = total - BASH_OUTPUT_TAIL_CHARS;
    let mut kept = String::new();
    for (index, (ch, width)) in units.iter().enumerate() {
        if skip >= *width {
            skip -= *width;
            continue;
        }
        if skip > 0 {
            // The cut fell inside this character: a JS string keeps half a surrogate pair,
            // which Rust cannot hold, so the character is dropped whole.
            skip = 0;
            let _ = index;
            continue;
        }
        kept.push(*ch);
    }
    kept
}

/// A registered tool as `resolveActiveToolNames()` reads it: its name and `exposure`.
pub type RegisteredTool = (String, Option<String>);

/// `resolveActiveToolNames()`: the active tools for a coding tool selection.
///
/// The selection replaces only the coding tools: every other tool named in `carry` that is
/// still registered and not withdrawn stays active, so a tool an extension, `tool_search`, or
/// `defaultTools` activated survives, and a tool one switched off stays off. Nothing else is
/// added: pi itself activates the extension tools it registers, so `carry` already holds them.
/// An empty selection is Chat only.
///
/// Order follows `carry`, the order the `pi` CLI declares for the same set: regrouping the
/// coding tools ahead rewrites the prompt's `<tools>` section and drops the provider's prompt
/// cache on every harness switch (#1405). Newly selected coding tools go at the end.
///
/// `resolve_shell` is `resolveShellTools(requested, settingsManager.getDefaultTools())`.
pub fn resolve_active_tool_names(
    requested: &[String],
    carry: &[String],
    registered: &[RegisteredTool],
    resolve_shell: &dyn Fn(&[String]) -> Vec<String>,
) -> Vec<String> {
    if requested.is_empty() {
        return Vec::new();
    }
    let coding: Vec<String> = requested
        .iter()
        .filter(|name| CODING_TOOL_NAMES.contains(&name.as_str()))
        .cloned()
        .collect();
    let selected = resolve_shell(&coding);
    let mut names: Vec<String> = Vec::new();
    for name in carry {
        if CODING_TOOL_NAMES.contains(&name.as_str()) {
            if selected.iter().any(|selected| selected == name) && !names.contains(name) {
                names.push(name.clone());
            }
            continue;
        }
        let registered_tool = registered.iter().find(|(tool, _)| tool == name);
        let active = matches!(registered_tool, Some((_, exposure)) if exposure.as_deref() != Some("hidden"));
        if active && !names.contains(name) {
            names.push(name.clone());
        }
    }
    for name in selected {
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

// TODO(untranslated): the wrapper itself — `AgentSessionWrapper`'s SDK session, its
// extensions (`session_start`/`session_shutdown`, the footer and header components), the
// `onEvent()` stream and its listeners, the idle and shutdown timers, the MCP wait, the bash
// output snapshots' interval, `startupNotices` and the model runtime registry. The rules each
// of them applies are above.

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn the_command_table_says_what_each_command_does() {
        // The three prompts wait for the extensions and carry images.
        for command_type in ["prompt", "steer", "follow_up"] {
            let rule = command_rule(command_type);
            assert!(rule.waits_for_extensions);
            assert!(rule.carries_images);
            assert!(!rule.read_only);
            assert!(!is_read_only_command(command_type));
        }
        // Reads answer the page without waiting.
        assert!(is_read_only_command("get_state"));
        assert!(is_read_only_command("extension_ui_input"));
        assert!(is_read_only_command("custom_ui_message"));
        assert!(command_rule("get_commands").waits_for_extensions);
        assert!(!command_rule("get_state").waits_for_extensions);
        // Fork and clone copy the session.
        assert!(command_rule("fork").copies_session);
        assert!(command_rule("clone").copies_session);
        assert!(!command_rule("fork").read_only);
        // A command not listed has no rule at all.
        assert_eq!(command_rule("nope"), CommandRule::default());
        assert!(!is_read_only_command("nope"));
        assert_eq!(COMMAND_RULES.len(), 17);
    }

    #[test]
    fn the_idle_timeout_comes_from_the_environment() {
        assert_eq!(
            resolve_session_idle_timeout_ms(None),
            (DEFAULT_SESSION_IDLE_TIMEOUT_MS, None)
        );
        assert_eq!(
            resolve_session_idle_timeout_ms(Some("   ")),
            (DEFAULT_SESSION_IDLE_TIMEOUT_MS, None)
        );
        // `0` disables idle shutdown.
        assert_eq!(resolve_session_idle_timeout_ms(Some("0")), (0, None));
        assert_eq!(resolve_session_idle_timeout_ms(Some("1500")), (1_500, None));
        assert_eq!(
            resolve_session_idle_timeout_ms(Some("2147483647")),
            (MAX_TIMER_MS, None)
        );
        // Invalid or out of range: the default, with the warning.
        for raw in ["-1", "2147483648", "abc", "1.5.2"] {
            let (value, warning) = resolve_session_idle_timeout_ms(Some(raw));
            assert_eq!(value, DEFAULT_SESSION_IDLE_TIMEOUT_MS);
            assert_eq!(
                warning,
                Some(format!(
                    "[pi-web] invalid PI_WEB_IDLE_TIMEOUT_MS \"{}\", falling back to 10 minutes",
                    raw
                ))
            );
        }
        assert_eq!(DEFAULT_SESSION_IDLE_TIMEOUT_MS, 600_000);
    }

    #[test]
    fn the_shutdown_deadline_is_always_positive() {
        assert_eq!(
            resolve_session_shutdown_deadline_ms(None),
            (DEFAULT_SESSION_SHUTDOWN_DEADLINE_MS, None)
        );
        assert_eq!(resolve_session_shutdown_deadline_ms(Some("2500")), (2_500, None));
        // `0` is no deadline: the default stands, with the warning.
        let (value, warning) = resolve_session_shutdown_deadline_ms(Some("0"));
        assert_eq!(value, DEFAULT_SESSION_SHUTDOWN_DEADLINE_MS);
        assert_eq!(
            warning,
            Some(
                "[pi-web] invalid PI_WEB_SHUTDOWN_DEADLINE_MS \"0\", falling back to 5 seconds"
                    .to_string()
            )
        );
        assert_eq!(
            resolve_session_shutdown_deadline_ms(Some("-5")).0,
            DEFAULT_SESSION_SHUTDOWN_DEADLINE_MS
        );
        assert_eq!(DEFAULT_SESSION_SHUTDOWN_DEADLINE_MS, 5_000);
    }

    #[test]
    fn a_chat_only_session_names_the_extension_model() {
        let (message, status) = chat_only_extension_model_error("acme", "fast");
        assert_eq!(
            message,
            "acme/fast is provided by an extension, and Chat only loads no extensions. Choose another model or tool preset."
        );
        assert_eq!(status, 409);
        assert_eq!(
            MCP_WAIT_STOPPED_MESSAGE,
            "Stopped while MCP servers were connecting; the message was not sent."
        );
        assert_eq!(
            UNSAVED_SESSION_FORK_ERROR,
            "This session has not been saved yet. Send a message before forking it."
        );
        assert!(is_compaction_in_progress_error(
            "Cannot submit a prompt while compaction is in progress"
        ));
        assert!(!is_compaction_in_progress_error("boom"));
        for event_type in IDLE_RESET_EVENT_TYPES {
            assert!(is_idle_reset_event_type(event_type));
        }
        assert!(!is_idle_reset_event_type("message_end"));
        assert_eq!(MODEL_REFRESH_TIMEOUT_MS, 15_000);
        assert_eq!(STARTUP_NOTICE_LIMIT, 20);
        assert_eq!(AWAITING_INPUT_PUSH_DELAY_MS, 20_000);
        assert_eq!(REPLACED_SOURCE_POLL_MS, 50);
        assert_eq!(EXTENSION_MODE, "tui");
        assert_eq!(SDK_DEFAULT_THINKING_LEVEL, "medium");
        assert_eq!(BASH_OUTPUT_INTERVAL_MS, 150);
        assert_eq!(BASH_OUTPUT_TAIL_CHARS, 16 * 1024);
    }

    #[test]
    fn a_bash_tail_keeps_the_newest_output() {
        assert_eq!(bash_output_tail("", "out"), "out");
        assert_eq!(bash_output_tail("a", "b"), "ab");
        let long = "x".repeat(BASH_OUTPUT_TAIL_CHARS + 10);
        assert_eq!(bash_output_tail("", &long).len(), BASH_OUTPUT_TAIL_CHARS);
        // The newest end is what stays.
        assert_eq!(
            bash_output_tail(&"a".repeat(BASH_OUTPUT_TAIL_CHARS), "b"),
            format!("{}{}", "a".repeat(BASH_OUTPUT_TAIL_CHARS - 1), "b")
        );
    }

    #[test]
    fn the_session_tools_belong_to_the_session() {
        for name in ["codemode", "tool_search", "Agent", "stop_subagent"] {
            assert!(is_session_tool(name));
        }
        assert!(!is_session_tool("read"));
        assert_eq!(SESSION_TOOL_NAMES.len(), 6);
        assert_eq!(CODING_TOOL_NAMES.len(), 8);
        assert!(CODING_TOOL_NAMES.contains(&"powershell"));
    }

    #[test]
    fn a_selection_replaces_only_the_coding_tools() {
        let registered: Vec<RegisteredTool> = vec![
            ("read".to_string(), None),
            ("bash".to_string(), None),
            ("ext:codegraph".to_string(), None),
            ("ext:hidden".to_string(), Some("hidden".to_string())),
            ("web_search".to_string(), None),
        ];
        // No shell swap: the selection's coding tools keep their names.
        let identity = |names: &[String]| names.to_vec();
        let active = resolve_active_tool_names(
            &strings(&["read", "bash"]),
            &strings(&["read", "bash", "ext:codegraph", "ext:hidden", "web_search", "gone"]),
            &registered,
            &identity,
        );
        // Order follows `carry`; a tool that is gone or withdrawn drops out.
        assert_eq!(
            active,
            strings(&["read", "bash", "ext:codegraph", "web_search"])
        );
        // A coding tool the selection left out goes too.
        let active = resolve_active_tool_names(
            &strings(&["read"]),
            &strings(&["read", "bash", "ext:codegraph"]),
            &registered,
            &identity,
        );
        assert_eq!(active, strings(&["read", "ext:codegraph"]));
        // The shell swap renames the selected tools, and the new name is appended.
        let power_shell = |names: &[String]| {
            names
                .iter()
                .map(|name| {
                    if name == "bash" {
                        "powershell".to_string()
                    } else {
                        name.clone()
                    }
                })
                .collect::<Vec<String>>()
        };
        let active = resolve_active_tool_names(
            &strings(&["read", "bash"]),
            &strings(&["read", "bash"]),
            &registered,
            &power_shell,
        );
        assert_eq!(active, strings(&["read", "powershell"]));
        // Chat only.
        assert!(resolve_active_tool_names(&[], &strings(&["read"]), &registered, &identity).is_empty());
    }
}

#[cfg(test)]
mod agent_session_wrapper_depth_tests {
    use super::*;

    fn strings(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn the_timeout_variables_parse_like_number() {
        // `Number("0x7530") === 30000`.
        assert_eq!(resolve_session_idle_timeout_ms(Some("0x7530")), (30_000, None));
        assert_eq!(
            resolve_session_shutdown_deadline_ms(Some("0x9c4")),
            (2_500, None)
        );
        assert_eq!(
            resolve_session_idle_timeout_ms(Some("1e3")),
            (1_000, None)
        );
        // The boundaries are inclusive and exactly at Node's timer limit.
        assert_eq!(
            resolve_session_idle_timeout_ms(Some("2147483647")),
            (MAX_TIMER_MS, None)
        );
        assert_eq!(
            resolve_session_idle_timeout_ms(Some("-0.5")).0,
            DEFAULT_SESSION_IDLE_TIMEOUT_MS
        );
        assert_eq!(
            resolve_session_shutdown_deadline_ms(Some("2147483647")),
            (MAX_TIMER_MS, None)
        );
        assert_eq!(
            resolve_session_shutdown_deadline_ms(Some("2147483648")).0,
            DEFAULT_SESSION_SHUTDOWN_DEADLINE_MS
        );
    }

    #[test]
    fn every_listed_command_maps_to_its_rule() {
        assert_eq!(COMMAND_RULES.len(), 17);
        let mut seen: Vec<&str> = Vec::new();
        for (name, rule) in COMMAND_RULES {
            assert!(!seen.contains(&name), "duplicate {name}");
            seen.push(name);
            assert_eq!(command_rule(name), rule);
            assert!(rule.read_only || rule.waits_for_extensions || rule.carries_images || rule.copies_session);
        }
        // Only the two session copies are neither reads nor extension waits.
        for name in ["fork", "clone"] {
            assert!(command_rule(name).copies_session);
            assert!(!command_rule(name).read_only);
            assert!(!command_rule(name).waits_for_extensions);
        }
    }

    #[test]
    fn the_selection_dedupes_while_keeping_carry_order() {
        let registered: Vec<RegisteredTool> = vec![
            ("read".into(), None),
            ("bash".into(), None),
            ("ext:t".into(), None),
        ];
        let identity = |names: &[String]| names.to_vec();
        let active = resolve_active_tool_names(
            &strings(&["read", "read", "bash"]),
            &strings(&["bash", "ext:t", "read", "bash", "ext:t"]),
            &registered,
            &identity,
        );
        assert_eq!(active, strings(&["bash", "ext:t", "read"]));
    }

    #[test]
    fn a_hidden_tool_is_not_carried_and_a_gone_tool_is_not_added() {
        let registered: Vec<RegisteredTool> = vec![
            ("read".into(), None),
            ("hidden".into(), Some("hidden".into())),
            ("visible".into(), Some("always".into())),
        ];
        let identity = |names: &[String]| names.to_vec();
        let active = resolve_active_tool_names(
            &strings(&["read"]),
            &strings(&["hidden", "visible", "missing"]),
            &registered,
            &identity,
        );
        assert_eq!(active, strings(&["visible", "read"]));
        // A newly selected coding tool that carry did not mention goes last.
        let active = resolve_active_tool_names(
            &strings(&["read", "edit"]),
            &strings(&["visible"]),
            &registered,
            &identity,
        );
        assert_eq!(active, strings(&["visible", "read", "edit"]));
    }

    #[test]
    fn a_bash_tail_cut_through_a_surrogate_pair_keeps_whole_characters() {
        // 16 KiB of "a", then an astral character at the boundary: the byte cut
        // would need half a surrogate pair, which the source drops.
        let limit = BASH_OUTPUT_TAIL_CHARS;
        let tail = format!("😀{}", "a".repeat(limit - 1));
        let result = bash_output_tail("", &tail);
        // The cut lands between the surrogate halves; the source's
        // `slice(-N)` then `slice(1)` drops the low half and keeps N-1 units.
        assert_eq!(result, "a".repeat(limit - 1));
        assert!(!result.contains('😀'));
        // A cut that lands exactly on a character boundary keeps it whole.
        let tail = format!("😀{}", "a".repeat(limit - 2));
        assert_eq!(bash_output_tail("", &tail), tail);
    }
}

/// The wrapper's lifecycle state, apart from the SDK session it drives:
/// alive until destroyed, running while a turn runs, awaiting input when
/// an extension UI request waits, chat-only when no tools are selected.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AgentSessionWrapperState {
    pub started: bool,
    pub destroyed: bool,
    pub running: bool,
    pub awaiting_input: bool,
    pub chat_only: bool,
    pub extension_shutdown_requested: bool,
    pub startup_issues: Vec<String>,
}

impl AgentSessionWrapperState {
    pub fn start(&mut self) {
        self.started = true;
    }

    /// `isAlive`: started and not destroyed.
    pub fn is_alive(&self) -> bool {
        self.started && !self.destroyed
    }

    pub fn is_running(&self) -> bool {
        self.is_alive() && self.running
    }

    pub fn is_awaiting_input(&self) -> bool {
        self.is_alive() && self.awaiting_input
    }

    pub fn is_chat_only(&self) -> bool {
        self.chat_only
    }

    pub fn is_extension_shutdown_requested(&self) -> bool {
        self.extension_shutdown_requested
    }

    /// `addStartupIssue`: kept for later streams, capped.
    pub fn add_startup_issue(&mut self, issue: &str) {
        if self.startup_issues.len() < STARTUP_NOTICE_LIMIT {
            self.startup_issues.push(issue.to_string());
        }
    }

    /// `destroy`: idempotent; a destroyed wrapper is not alive or running.
    pub fn destroy(&mut self) {
        self.destroyed = true;
        self.running = false;
        self.awaiting_input = false;
    }
}

#[cfg(test)]
mod agent_session_wrapper_depth2_tests {
    use super::*;

    #[test]
    fn lifecycle_flags() {
        let mut state = AgentSessionWrapperState::default();
        assert!(!state.is_alive());
        state.start();
        state.running = true;
        assert!(state.is_running());
        for _ in 0..30 {
            state.add_startup_issue("x");
        }
        assert_eq!(state.startup_issues.len(), STARTUP_NOTICE_LIMIT);
        state.destroy();
        state.destroy();
        assert!(!state.is_alive());
        assert!(!state.is_running());
    }
}

