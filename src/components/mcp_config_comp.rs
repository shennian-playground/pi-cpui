//! Translated from pi-web components/McpConfig.tsx.
//!
//! Settings › MCP: the servers of the global `mcp.json` and, with a project,
//! its `.pi/mcp.json`, from `GET /api/mcp`, which reads the files and nothing
//! else: no server is started or contacted to show this. A server can be
//! switched on or off, a whole group at once, and removed with 60 seconds to
//! undo; Test connects one server once, and its result becomes the row's state.
//! An OAuth server signs in through `/api/mcp/sign-in`, polled here. The Code
//! mode choice, mode and budget are written through `PUT /api/tools/settings`.
//!
//! TODO(untranslated): McpConfig/McpConfigView and the row components
//! (McpServerGroupList, McpServerDetail, McpTestButton, McpStatusRow,
//! McpCodemodeRow/Detail/ModeRow/InlineBudgetRow) as React elements, their
//! `useState`/`useEffect` plumbing (the load, the poll, the focus-back effect,
//! the dialog stack) and every fetch. What is translated: the load states and
//! their text, a notice's and a refusal's text, the Code mode save state, a
//! group switch's report, the Add and removal notices, where focus goes back
//! to, the status lines' words and thresholds, one server's detail (its flags,
//! the note under its controls, its three buttons and its Status row), the Code
//! mode pane's choice, mode and budget rows, a scope group's list and switch,
//! and the sign-in poll's key.

use crate::lib::display_path::display_path_within;
use crate::lib::lib_i18n_format::interpolate_message;
use crate::lib::lib_i18n_messages_en::message;
use crate::lib::mcp_server_display::reveal_hidden_characters;

use super::mcp_config_helpers::{
    mcp_codemode_state_key, mcp_codemode_tone, mcp_group_counts, mcp_row_state_label_key, mcp_row_state_tone,
    mcp_seconds, mcp_server_groups, mcp_server_key, mcp_session_state_view, mcp_session_summary_key,
    mcp_test_refusal_key, mcp_test_state_view, mcp_test_summary_key,
    mcp_write_block, mcp_writes_off, pick_mcp_selection, CodemodeMode, McpActionFailure, McpAvailability, McpCodemodeInfo,
    McpLoadFailure, McpNoticeText, McpProjectInfo, McpScope, McpServerInfo, McpServerRowState, McpSessionState,
    McpStateTone, McpTestBlock, McpTestState, McpWriteBlock,
};
use super::settings_ui_helpers::scope_label_key;

/// Kept from the earlier stub.
pub const MCP_CONFIG_MAX_VISIBLE: usize = 6;

pub fn mcp_config_uses_settings_navigation() -> bool {
    true
}

/// `McpServerStatus`, the fields the status lines read: a test's answer or a
/// session's report.
#[derive(Debug, Clone, PartialEq)]
pub struct McpServerStatusView {
    /// `test` or `session`.
    pub origin: &'static str,
    pub state: McpTestState,
    pub timed_out: bool,
    pub after_sign_in: bool,
    pub tool_count: usize,
    pub duration_ms: f64,
    /// How long it waited for another test of a shell-command server.
    pub queued_ms: Option<f64>,
    pub error: Option<String>,
    pub stderr: Option<String>,
    pub server_info: Option<McpServerInfoText>,
    pub resources: bool,
    /// The folder a stdio server ran in.
    pub cwd: Option<String>,
}

impl McpServerStatusView {
    /// `status.origin === "test"`.
    pub fn from_test(&self) -> bool {
        self.origin == "test"
    }

    /// A test's answer.
    pub fn test(state: McpTestState) -> Self {
        McpServerStatusView {
            origin: "test",
            state,
            timed_out: false,
            after_sign_in: false,
            tool_count: 0,
            duration_ms: 0.0,
            queued_ms: None,
            error: None,
            stderr: None,
            server_info: None,
            resources: false,
            cwd: None,
        }
    }
}

/// `status.serverInfo`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpServerInfoText {
    pub name: String,
    pub title: Option<String>,
    pub version: String,
}

/// The pane's messages.
pub const LOAD_TIMED_OUT_KEY: &str = "mcp.loadTimedOut";
pub const ACTION_TIMED_OUT_KEY: &str = "mcp.actionTimedOut";
pub const ACTION_FAILED_KEY: &str = "mcp.actionFailed";
pub const GROUP_KEPT_OFF_KEY: &str = "mcp.groupKeptOff";
pub const BULK_FAILED_KEY: &str = "mcp.bulkFailed";
pub const TEST_REQUEST_TIMED_OUT_KEY: &str = "mcp.test.requestTimedOut";
pub const TEST_ERROR_KEY: &str = "mcp.test.error";
pub const TEST_STDERR_KEY: &str = "mcp.test.stderr";
pub const TEST_SERVER_INFO_KEY: &str = "mcp.test.serverInfo";
pub const TEST_RESOURCES_KEY: &str = "mcp.test.resources";
pub const TEST_RAN_IN_KEY: &str = "mcp.test.ranIn";
pub const TEST_QUEUED_KEY: &str = "mcp.test.queued";
pub const ADDED_KEY: &str = "mcp.add.added";
pub const ADDED_TRUSTED_KEY: &str = "mcp.add.addedTrusted";
pub const ADDED_TRUSTED_HERE_KEY: &str = "mcp.add.addedTrustedHere";
pub const ADD_TESTING_KEY: &str = "mcp.add.testing";
pub const ADD_NEEDS_SIGN_IN_KEY: &str = "mcp.add.needsSignIn";
pub const CODEMODE_TITLE_KEY: &str = "mcp.codemode.title";
pub const CODEMODE_ROW_LABEL_KEY: &str = "mcp.codemode.rowLabel";
pub const SIGN_IN_BUTTON_KEY: &str = "mcp.signIn.button";
/// A test that waited on another shell-command test is only worth saying past
/// this.
pub const QUEUED_NOTICE_MIN_MS: f64 = 500.0;
/// The classes.
pub const LINE_CLASS: &str = "mcp-config-line";
pub const DIM_LINE_CLASS: &str = "mcp-config-line is-dim";
pub const ERROR_LINE_CLASS: &str = "mcp-config-line is-error";
pub const STATE_CLASS_PREFIX: &str = "mcp-config-state is-";
pub const BADGE_CLASS_PREFIX: &str = "mcp-sidebar-badge is-";
pub const CHIP_CLASS: &str = "mcp-config-chip";
pub const TEST_OUTPUT_CLASS: &str = "mcp-test-output";
/// The Code mode selection's key.
pub const CODEMODE_SELECTION: &str = "codemode";

/// `McpConfigLoad`: what the panel has loaded; a project the route refused
/// leaves the global listing and `projectError`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpConfigLoad {
    Loading,
    Failed { error: McpLoadFailure },
    Loaded { project_error: Option<McpLoadFailure> },
}

impl McpConfigLoad {
    pub fn is_loading(&self) -> bool {
        matches!(self, McpConfigLoad::Loading)
    }

    /// The listing, when it loaded; a refused project leaves it in place.
    pub fn is_loaded(&self) -> bool {
        matches!(self, McpConfigLoad::Loaded { .. })
    }
}

/// What the pane draws: a spinner, the failure with its Refresh, or the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpPane {
    Loading,
    Failed { text: String },
    Loaded { project_error: Option<String> },
}

pub fn mcp_pane(load: &McpConfigLoad) -> McpPane {
    match load {
        McpConfigLoad::Loading => McpPane::Loading,
        McpConfigLoad::Failed { error } => McpPane::Failed { text: failure_text(error) },
        McpConfigLoad::Loaded { project_error } => McpPane::Loaded { project_error: project_error.as_ref().map(failure_text) },
    }
}

/// `noticeText`: a notice's text, with any `path` parameter shown as
/// `displayMcpPath()` shows it.
pub fn notice_text(notice: &McpNoticeText) -> String {
    let template = message(notice.key).unwrap_or(notice.key);
    if notice.params.is_empty() {
        return template.to_string();
    }
    let params: Vec<(String, String)> = notice
        .params
        .iter()
        .map(|(name, value)| {
            let value = if *name == "path" { display_mcp_path(value) } else { value.clone() };
            (name.to_string(), value)
        })
        .collect();
    let pairs: Vec<(&str, &str)> = params.iter().map(|(name, value)| (name.as_str(), value.as_str())).collect();
    interpolate_message(template, &pairs)
}

/// `displayMcpPath`: the home folder as `~`, hidden characters escaped.
pub fn display_mcp_path(path: &str) -> String {
    reveal_hidden_characters(&crate::lib::display_path::shorten_path(path))
}

/// `failureText`: a refusal's translated reason, or for an internal or network
/// failure its diagnostic.
pub fn failure_text(failure: &McpLoadFailure) -> String {
    if failure.timed_out {
        return message(LOAD_TIMED_OUT_KEY).unwrap_or(LOAD_TIMED_OUT_KEY).to_string();
    }
    match &failure.reason {
        Some(reason) if reason != "internal" => {
            let key = format!("mcp.reason.{}", reason);
            message(&key).map(str::to_string).unwrap_or_else(|| failure.error.clone())
        }
        _ => failure.error.clone(),
    }
}

/// `actionFailureText`: the same for a change, whose timeout means it may have
/// landed.
pub fn action_failure_text(failure: &McpActionFailure) -> String {
    if failure.timed_out {
        return message(ACTION_TIMED_OUT_KEY).unwrap_or(ACTION_TIMED_OUT_KEY).to_string();
    }
    let load = McpLoadFailure { error: failure.error.clone(), reason: failure.reason.clone(), timed_out: false };
    failure_text(&load)
}

/// What saving the Code mode choice, mode or budget is doing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct McpCodemodeSaveState {
    pub saving: bool,
    pub error: Option<McpLoadFailure>,
    /// What the save is about, so its state shows in that row; the choice when
    /// absent.
    pub target: Option<McpCodemodeSaveTarget>,
}

/// Which row a Code mode save reports in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpCodemodeSaveTarget {
    Preference,
    Mode,
    InlineBudget,
}

impl McpCodemodeSaveState {
    /// Whether this row shows the save's state: `target` matches it, or the
    /// save named no target and this is the choice's row.
    pub fn shows_in(&self, row: McpCodemodeSaveTarget) -> bool {
        self.target.unwrap_or(McpCodemodeSaveTarget::Preference) == row
    }

    /// Whether the row's controls wait.
    pub fn busy_for(&self, row: McpCodemodeSaveTarget) -> bool {
        self.saving && self.shows_in(row)
    }

    /// The failure's line for that row.
    pub fn error_for(&self, row: McpCodemodeSaveTarget) -> Option<String> {
        if !self.shows_in(row) {
            return None;
        }
        self.error.as_ref().map(failure_text)
    }
}

/// What the last group switch left undone, under that group's heading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpGroupStatus {
    pub scope: McpScope,
    /// Servers that reference `PI_WEB_PASSWORD`, which the switch left off.
    pub kept_off: usize,
    /// The servers the route refused, of `total` asked for.
    pub failures: Vec<(String, McpActionFailure)>,
    pub total: usize,
    /// The request as a whole failed.
    pub error: Option<McpActionFailure>,
}

/// `groupStatusText`: the lines under a group's heading.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct McpGroupStatusText {
    pub note: Option<String>,
    pub error: Option<String>,
}

pub fn group_status_text(status: &McpGroupStatus) -> McpGroupStatusText {
    let note = if status.kept_off > 0 {
        Some(interpolate_message(
            message(GROUP_KEPT_OFF_KEY).unwrap_or(GROUP_KEPT_OFF_KEY),
            &[("count", &status.kept_off.to_string())],
        ))
    } else {
        None
    };
    let error = match &status.error {
        Some(error) => Some(format!(
            "{} {}",
            message(ACTION_FAILED_KEY).unwrap_or(ACTION_FAILED_KEY),
            action_failure_text(error)
        )),
        None if !status.failures.is_empty() => {
            let mut lines = vec![interpolate_message(
                message(BULK_FAILED_KEY).unwrap_or(BULK_FAILED_KEY),
                &[("count", &status.failures.len().to_string()), ("total", &status.total.to_string())],
            )];
            lines.extend(status.failures.iter().map(|(name, failure)| {
                format!("{}: {}", reveal_hidden_characters(name), action_failure_text(failure))
            }));
            Some(lines.join("\n"))
        }
        None => None,
    };
    McpGroupStatusText { note, error }
}

/// A removal that can still be undone, while its notice shows: the token the
/// route answered with, never the entry, which stays on the server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpUndoNotice {
    pub token: String,
    pub scope: McpScope,
    pub name: String,
    pub path: String,
    /// How long the route holds it, from when the notice appeared.
    pub expires_in_ms: u64,
    pub undoing: bool,
    pub error: Option<McpActionFailure>,
}

impl McpUndoNotice {
    /// Whether Undo can be pressed: not already undoing.
    pub fn can_undo(&self) -> bool {
        !self.undoing
    }

    /// The undo's own failure line.
    pub fn error_text(&self) -> Option<String> {
        self.error.as_ref().map(action_failure_text)
    }
}

/// What the last Add wrote, while its notice shows: the server, its file, and
/// the folder it trusted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpAddedNotice {
    pub scope: McpScope,
    pub name: String,
    pub path: String,
    pub key: String,
    /// The project folder the Add trusted in the same step.
    pub trusted_folder: Option<String>,
}

/// Where focus goes once a change is answered and nothing waits any more.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct McpFocusBack {
    /// The control's tag: "button", "select", or nothing.
    pub control: Option<&'static str>,
    /// The change took its control away with the pane it sat in: focus goes to
    /// the selected row once it fell to the page.
    pub to_selected_row: bool,
}

/// `pressedButton`: the button or select a change is started from, when it has
/// focus.
pub fn pressed_button(active_tag: Option<&str>) -> Option<&'static str> {
    match active_tag {
        Some("BUTTON") => Some("button"),
        Some("SELECT") => Some("select"),
        _ => None,
    }
}

/// The Add notice's body and its Sign in button.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpAddedNoticeView {
    pub text: String,
    pub testing: bool,
    pub needs_sign_in: bool,
    /// "Sign in", when it asks for one and nothing is in the way.
    pub sign_in: Option<String>,
}

/// `McpAddedNoticeView`.
#[allow(clippy::too_many_arguments)]
pub fn mcp_added_notice_view(
    added: &McpAddedNotice,
    cwd: Option<&str>,
    status: Option<&McpServerStatusView>,
    uses_oauth: bool,
    testing: bool,
    sign_in_starting: bool,
    sign_in_active: bool,
    signing_out: bool,
    sign_in_block: Option<McpTestBlock>,
) -> McpAddedNoticeView {
    let name = reveal_hidden_characters(&added.name);
    let path = match (added.scope, cwd) {
        (McpScope::Project, Some(cwd)) => reveal_hidden_characters(&display_path_within(&added.path, cwd)),
        _ => display_mcp_path(&added.path),
    };
    let asks_sign_in = !testing
        && status.map(|status| status.state == McpTestState::NeedsAuth && status.from_test()).unwrap_or(false)
        && uses_oauth;
    let signing_in = sign_in_starting || sign_in_active;
    let mut text = match &added.trusted_folder {
        None => interpolate_message(
            message(ADDED_KEY).unwrap_or(ADDED_KEY),
            &[("name", &name), ("path", &path)],
        ),
        Some(folder) if Some(folder.as_str()) == cwd => interpolate_message(
            message(ADDED_TRUSTED_HERE_KEY).unwrap_or(ADDED_TRUSTED_HERE_KEY),
            &[("name", &name), ("path", &path)],
        ),
        Some(folder) => interpolate_message(
            message(ADDED_TRUSTED_KEY).unwrap_or(ADDED_TRUSTED_KEY),
            &[("name", &name), ("path", &path), ("folder", &display_mcp_path(folder))],
        ),
    };
    if testing {
        text.push(' ');
        text.push_str(message(ADD_TESTING_KEY).unwrap_or(ADD_TESTING_KEY));
    }
    if asks_sign_in {
        text.push(' ');
        text.push_str(message(ADD_NEEDS_SIGN_IN_KEY).unwrap_or(ADD_NEEDS_SIGN_IN_KEY));
    }
    let sign_in = (asks_sign_in && !signing_in && !signing_out && sign_in_block.is_none())
        .then(|| message(SIGN_IN_BUTTON_KEY).unwrap_or(SIGN_IN_BUTTON_KEY).to_string());
    McpAddedNoticeView { text, testing, needs_sign_in: asks_sign_in, sign_in }
}

/// `revealLines`: each line of a server's stderr with its hidden characters
/// escaped.
pub fn reveal_lines(text: &str) -> String {
    text.replace("\r\n", "\n").split('\n').map(reveal_hidden_characters).collect::<Vec<_>>().join("\n")
}

/// `testFailureText`: why a test request did not answer with a result, in a
/// test's words where the reason has them.
pub fn test_failure_text(failure: &McpActionFailure) -> String {
    if failure.timed_out {
        return message(TEST_REQUEST_TIMED_OUT_KEY).unwrap_or(TEST_REQUEST_TIMED_OUT_KEY).to_string();
    }
    match failure.reason.as_deref().and_then(mcp_test_refusal_key) {
        Some(key) => message(key).unwrap_or(key).to_string(),
        None => action_failure_text(failure),
    }
}

/// One line of a status.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpStatusLine {
    pub class: &'static str,
    /// A chip's text, drawn in `<code>`.
    pub chip: Option<String>,
    /// A block of text, drawn in `<pre>`.
    pub block: Option<String>,
    pub text: String,
}

/// The state word before a summary: `<span class="mcp-config-state is-…">`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpStateWord {
    pub class: String,
    pub text: String,
}

pub fn mcp_state_word(key: &str, tone: McpStateTone) -> McpStateWord {
    McpStateWord {
        class: format!("{}{}", STATE_CLASS_PREFIX, tone.as_str()),
        text: message(key).unwrap_or(key).to_string(),
    }
}

/// The status's error and the stderr tail it kept.
pub fn mcp_status_output(error: Option<&str>, stderr: Option<&str>) -> Vec<McpStatusLine> {
    let mut lines = Vec::new();
    if let Some(error) = error {
        lines.push(McpStatusLine {
            class: ERROR_LINE_CLASS,
            chip: Some(reveal_hidden_characters(error)),
            block: None,
            text: message(TEST_ERROR_KEY).unwrap_or(TEST_ERROR_KEY).to_string(),
        });
    }
    if let Some(stderr) = stderr {
        lines.push(McpStatusLine {
            class: DIM_LINE_CLASS,
            chip: None,
            block: None,
            text: message(TEST_STDERR_KEY).unwrap_or(TEST_STDERR_KEY).to_string(),
        });
        lines.push(McpStatusLine { class: TEST_OUTPUT_CLASS, chip: None, block: Some(reveal_lines(stderr)), text: String::new() });
    }
    lines
}

/// What a test found, as the status lines under the row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpTestStatusView {
    pub lines: Vec<McpStatusLine>,
}

/// `McpTestStatusLines`: when and how long, the error and stderr, and what the
/// server said about itself; that it offers resources when it does, and the
/// folder a stdio server ran in unless the Working directory row names it.
pub fn mcp_test_status_lines(status: &McpServerStatusView, show_state: bool, entry_cwd: Option<&str>, time: &str) -> McpTestStatusView {
    let summary_key = mcp_test_summary_key(status.state, status.timed_out, status.after_sign_in);
    let mut summary = String::new();
    if show_state {
        let view = mcp_test_state_view(status.state, status.timed_out);
        summary.push_str(&mcp_state_word(view.key, view.tone).text);
        summary.push(' ');
    }
    summary.push_str(&interpolate_message(
        message(summary_key).unwrap_or(summary_key),
        &[
            ("count", &status.tool_count.to_string()),
            ("seconds", &mcp_seconds(status.duration_ms)),
            ("time", time),
        ],
    ));
    let mut lines = vec![McpStatusLine { class: LINE_CLASS, chip: None, block: None, text: summary }];
    lines.extend(mcp_status_output(status.error.as_deref(), status.stderr.as_deref()));
    if let Some(info) = &status.server_info {
        lines.push(McpStatusLine {
            class: DIM_LINE_CLASS,
            chip: None,
            block: None,
            text: interpolate_message(
                message(TEST_SERVER_INFO_KEY).unwrap_or(TEST_SERVER_INFO_KEY),
                &[
                    ("name", &reveal_hidden_characters(&info.title.clone().unwrap_or_else(|| info.name.clone()))),
                    ("version", &reveal_hidden_characters(&info.version)),
                ],
            ),
        });
    }
    if status.resources {
        lines.push(McpStatusLine {
            class: DIM_LINE_CLASS,
            chip: None,
            block: None,
            text: message(TEST_RESOURCES_KEY).unwrap_or(TEST_RESOURCES_KEY).to_string(),
        });
    }
    // The folder is worth saying only when it is not the one the entry names.
    if let Some(cwd) = &status.cwd {
        if Some(cwd.as_str()) != entry_cwd {
            lines.push(McpStatusLine {
                class: DIM_LINE_CLASS,
                chip: None,
                block: None,
                text: interpolate_message(
                    message(TEST_RAN_IN_KEY).unwrap_or(TEST_RAN_IN_KEY),
                    &[("path", &display_mcp_path(cwd))],
                ),
            });
        }
    }
    if let Some(queued) = status.queued_ms {
        if queued >= QUEUED_NOTICE_MIN_MS {
            lines.push(McpStatusLine {
                class: DIM_LINE_CLASS,
                chip: None,
                block: None,
                text: interpolate_message(
                    message(TEST_QUEUED_KEY).unwrap_or(TEST_QUEUED_KEY),
                    &[("seconds", &mcp_seconds(queued))],
                ),
            });
        }
    }
    McpTestStatusView { lines }
}

/// A Code mode row: its state's word, its tone's dot and badge, its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpCodemodeRowView {
    pub title: String,
    /// `mcp.codemode.rowLabel` with the state's word.
    pub aria_label: String,
    pub state: String,
    pub tone: McpStateTone,
    pub badge_class: String,
    pub selection: &'static str,
}

pub fn mcp_codemode_row_view(codemode: &McpCodemodeInfo) -> McpCodemodeRowView {
    let state = super::mcp_config_helpers::mcp_codemode_row_state(codemode);
    let tone = mcp_codemode_tone(state);
    let state_key = mcp_codemode_state_key(state);
    let state_text = message(state_key).unwrap_or(state_key).to_string();
    McpCodemodeRowView {
        title: message(CODEMODE_TITLE_KEY).unwrap_or(CODEMODE_TITLE_KEY).to_string(),
        aria_label: interpolate_message(
            message(CODEMODE_ROW_LABEL_KEY).unwrap_or(CODEMODE_ROW_LABEL_KEY),
            &[("state", &state_text)],
        ),
        state: state_text,
        tone,
        badge_class: format!("{}{}", BADGE_CLASS_PREFIX, tone.as_str()),
        selection: CODEMODE_SELECTION,
    }
}

/// The panel's own view of a server's row: what the sidebar lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpRowView {
    pub key: String,
    pub name: String,
    pub scope: String,
    pub tone: McpStateTone,
    pub state_label: String,
}

pub fn mcp_row_view(scope: McpScope, name: &str, state: McpServerRowState) -> McpRowView {
    let key = mcp_row_state_label_key(state, None);
    McpRowView {
        key: mcp_server_key(scope, name),
        name: reveal_hidden_characters(name),
        scope: message(scope_label_key(scope.as_str())).unwrap_or("").to_string(),
        tone: mcp_row_state_tone(state),
        state_label: message(key).unwrap_or(key).to_string(),
    }
}

/// The panel's selection after a change: the current one while it is still
/// listed, else the first server, else the Code mode row.
pub fn selection_after_change(servers: &[McpServerInfo], current: Option<&str>, codemode_selected: bool) -> Option<String> {
    let groups = mcp_server_groups(servers);
    if let Some(picked) = pick_mcp_selection(&groups, current) {
        return Some(picked);
    }
    if codemode_selected {
        Some(CODEMODE_SELECTION.to_string())
    } else {
        None
    }
}

/// Whether the pane shows the paste box instead of the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpPaneKind {
    List,
    Add,
}

pub fn mcp_pane_kind(add_open: bool) -> McpPaneKind {
    if add_open {
        McpPaneKind::Add
    } else {
        McpPaneKind::List
    }
}

/// Why a row cannot be changed, when it cannot.
pub fn row_write_block(mcp: &McpAvailability, scope: McpScope, project: Option<&McpProjectInfo>) -> Option<McpWriteBlock> {
    if mcp_writes_off(mcp) {
        return Some(McpWriteBlock::McpOff);
    }
    mcp_write_block(scope, mcp, project)
}

/// Whether a Code mode mode can be chosen at all: the row is unavailable when
/// the sandbox is, whatever the mode.
pub fn codemode_mode_available(codemode: &McpCodemodeInfo, _mode: CodemodeMode) -> bool {
    !matches!(
        mcp_codemode_tone(super::mcp_config_helpers::mcp_codemode_row_state(codemode)),
        McpStateTone::Error
    )
}

/// A group's heading: its scope's name, and its counts.
pub fn group_heading(scope: McpScope, servers: &[McpServerInfo]) -> (String, usize, usize) {
    let (enabled, total) = mcp_group_counts(servers);
    (message(scope_label_key(scope.as_str())).unwrap_or("").to_string(), enabled, total)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lib::lib_i18n_messages_en::message;

    fn status(state: McpTestState) -> McpServerStatusView {
        McpServerStatusView { tool_count: 7, duration_ms: 1_234.0, ..McpServerStatusView::test(state) }
    }

    #[test]
    fn mcp_config_matches_source() {
        assert_eq!(MCP_CONFIG_MAX_VISIBLE, 6);
        assert_eq!(QUEUED_NOTICE_MIN_MS, 500.0);
        assert_eq!(message(LOAD_TIMED_OUT_KEY), Some("Pi Web did not answer in time. Press Refresh to try again."));
        assert_eq!(message(ACTION_TIMED_OUT_KEY), Some("Pi Web did not answer in time, so the change may not have been made."));
        assert_eq!(message(ACTION_FAILED_KEY), Some("Could not change the server:"));
        assert_eq!(message(GROUP_KEPT_OFF_KEY), Some("{count} server(s) that reference PI_WEB_PASSWORD stayed off."));
        assert_eq!(message(BULK_FAILED_KEY), Some("Could not change {count} of {total} servers:"));
        assert_eq!(message(ADD_TESTING_KEY), Some("Testing its connection…"));
        assert_eq!(message(ADD_NEEDS_SIGN_IN_KEY), Some("It asks for a sign-in."));
        assert_eq!(message(CODEMODE_ROW_LABEL_KEY), Some("Code mode: {state}"));
        assert_eq!(CODEMODE_SELECTION, "codemode");
    }

    #[test]
    fn the_pane_follows_the_load() {
        assert_eq!(mcp_pane(&McpConfigLoad::Loading), McpPane::Loading);
        let failed = McpConfigLoad::Failed {
            error: McpLoadFailure { error: "boom".into(), reason: Some("internal".into()), timed_out: false },
        };
        assert_eq!(mcp_pane(&failed), McpPane::Failed { text: "boom".into() });
        let timed_out = McpConfigLoad::Failed {
            error: McpLoadFailure { error: "timeout".into(), reason: None, timed_out: true },
        };
        assert_eq!(
            mcp_pane(&timed_out),
            McpPane::Failed { text: "Pi Web did not answer in time. Press Refresh to try again.".into() }
        );
        // A refused project leaves the listing, with its own line.
        let loaded = McpConfigLoad::Loaded {
            project_error: Some(McpLoadFailure { error: "denied".into(), reason: Some("mcp-off".into()), timed_out: false }),
        };
        assert!(loaded.is_loaded());
        assert_eq!(
            mcp_pane(&loaded),
            McpPane::Loaded { project_error: Some(message("mcp.reason.mcp-off").unwrap().to_string()) }
        );
        assert!(McpConfigLoad::Loading.is_loading());
    }

    #[test]
    fn notices_and_refusals() {
        let notice = McpNoticeText::new("mcp.trust.untrusted");
        assert_eq!(
            notice_text(&notice),
            "This project is not trusted, so the servers in its .pi/mcp.json do not connect."
        );
        let notice = McpNoticeText::with("mcp.add.added", vec![("name", "github".into()), ("path", "/home/ada/.pi/mcp.json".into())]);
        assert!(notice_text(&notice).starts_with("Added github to "));
        assert!(notice_text(&notice).ends_with(".pi/mcp.json."));

        // A refusal's reason is translated; an internal one keeps its words.
        let failure = McpLoadFailure { error: "raw".into(), reason: Some("mcp-off".into()), timed_out: false };
        assert_eq!(failure_text(&failure), "MCP is off on this Pi Web server, so it changes no server.");
        let failure = McpLoadFailure { error: "raw".into(), reason: Some("internal".into()), timed_out: false };
        assert_eq!(failure_text(&failure), "raw");
        let failure = McpLoadFailure { error: "raw".into(), reason: None, timed_out: false };
        assert_eq!(failure_text(&failure), "raw");
        // A change that timed out may have landed.
        let failure = McpActionFailure { timed_out: true, ..McpActionFailure::default() };
        assert_eq!(action_failure_text(&failure), "Pi Web did not answer in time, so the change may not have been made.");
        // A test request has its own timeout words.
        assert_eq!(test_failure_text(&failure), message(TEST_REQUEST_TIMED_OUT_KEY).unwrap());
        let failure = McpActionFailure { reason: Some("too-large".into()), ..McpActionFailure::default() };
        assert_eq!(test_failure_text(&failure), message("mcp.test.refused.too-large").unwrap());
    }

    #[test]
    fn a_codemode_save_shows_in_its_row() {
        let save = McpCodemodeSaveState { saving: true, error: None, target: None };
        assert!(save.shows_in(McpCodemodeSaveTarget::Preference));
        assert!(!save.shows_in(McpCodemodeSaveTarget::Mode));
        assert!(save.busy_for(McpCodemodeSaveTarget::Preference));
        let save = McpCodemodeSaveState {
            saving: false,
            error: Some(McpLoadFailure { error: "nope".into(), reason: None, timed_out: false }),
            target: Some(McpCodemodeSaveTarget::Mode),
        };
        assert_eq!(save.error_for(McpCodemodeSaveTarget::Mode).as_deref(), Some("nope"));
        assert_eq!(save.error_for(McpCodemodeSaveTarget::Preference), None);
        assert!(!save.busy_for(McpCodemodeSaveTarget::Mode));
    }

    #[test]
    fn a_group_switch_reports_what_it_left_undone() {
        let text = group_status_text(&McpGroupStatus {
            scope: McpScope::Project,
            kept_off: 2,
            failures: Vec::new(),
            total: 2,
            error: None,
        });
        assert_eq!(text.note.as_deref(), Some("2 server(s) that reference PI_WEB_PASSWORD stayed off."));
        assert_eq!(text.error, None);

        // Per-server failures, one line each.
        let text = group_status_text(&McpGroupStatus {
            scope: McpScope::Global,
            kept_off: 0,
            failures: vec![
                ("github".to_string(), McpActionFailure { error: "one".into(), ..McpActionFailure::default() }),
                ("linear".to_string(), McpActionFailure { error: "two".into(), ..McpActionFailure::default() }),
            ],
            total: 4,
            error: None,
        });
        assert_eq!(text.note, None);
        assert_eq!(text.error.as_deref(), Some("Could not change 2 of 4 servers:\ngithub: one\nlinear: two"));

        // The whole request failed.
        let text = group_status_text(&McpGroupStatus {
            scope: McpScope::Global,
            kept_off: 0,
            failures: vec![("github".to_string(), McpActionFailure::default())],
            total: 1,
            error: Some(McpActionFailure { error: "down".into(), ..McpActionFailure::default() }),
        });
        assert_eq!(text.error.as_deref(), Some("Could not change the server: down"));
    }

    #[test]
    fn the_undo_notice_and_the_focus_return() {
        let notice = McpUndoNotice {
            token: "t".into(),
            scope: McpScope::Global,
            name: "github".into(),
            path: "/home/ada/.pi/mcp.json".into(),
            expires_in_ms: 60_000,
            undoing: false,
            error: None,
        };
        assert!(notice.can_undo());
        assert_eq!(notice.error_text(), None);
        let undoing = McpUndoNotice { undoing: true, error: Some(McpActionFailure { error: "gone".into(), ..McpActionFailure::default() }), ..notice };
        assert!(!undoing.can_undo());
        assert_eq!(undoing.error_text().as_deref(), Some("gone"));

        assert_eq!(pressed_button(Some("BUTTON")), Some("button"));
        assert_eq!(pressed_button(Some("SELECT")), Some("select"));
        assert_eq!(pressed_button(Some("DIV")), None);
        assert_eq!(pressed_button(None), None);
    }

    #[test]
    fn the_add_notice() {
        let added = McpAddedNotice {
            scope: McpScope::Global,
            name: "github".into(),
            path: "/home/ada/.pi/mcp.json".into(),
            key: "global:github".into(),
            trusted_folder: None,
        };
        let view = mcp_added_notice_view(&added, Some("/work/repo"), None, true, true, false, false, false, None);
        assert!(view.text.starts_with("Added github to ") && view.text.contains(".pi/mcp.json."));
        assert!(view.text.ends_with("Testing its connection…"));
        assert!(view.testing);
        assert!(view.sign_in.is_none());

        // A project path is shown from the panel's folder.
        let project = McpAddedNotice {
            scope: McpScope::Project,
            path: "/work/repo/.pi/mcp.json".into(),
            trusted_folder: Some("/work/repo".into()),
            ..added.clone()
        };
        let view = mcp_added_notice_view(&project, Some("/work/repo"), None, true, false, false, false, false, None);
        assert!(view.text.starts_with("Added github to "));
        assert!(view.text.contains("and trusted this folder."));
        let view = mcp_added_notice_view(&project, Some("/other"), None, true, false, false, false, false, None);
        assert!(view.text.contains("and trusted /work/repo."));

        // A server that asks for a sign-in offers the button, unless one is
        // running or a sign-out would cancel it.
        let status = status(McpTestState::NeedsAuth);
        let view = mcp_added_notice_view(&added, None, Some(&status), true, false, false, false, false, None);
        assert!(view.needs_sign_in);
        assert_eq!(view.sign_in.as_deref(), Some("Sign in"));
        assert!(view.text.ends_with("It asks for a sign-in."));
        let view = mcp_added_notice_view(&added, None, Some(&status), true, false, false, true, false, None);
        assert!(view.sign_in.is_none());
        let view = mcp_added_notice_view(&added, None, Some(&status), true, false, false, false, true, None);
        assert!(view.sign_in.is_none());
        let view = mcp_added_notice_view(&added, None, Some(&status), true, false, false, false, false, Some(McpTestBlock::McpOff));
        assert!(view.sign_in.is_none());
        // A server that is not OAuth, or whose state came from a session, asks
        // for no sign-in.
        let view = mcp_added_notice_view(&added, None, Some(&status), false, false, false, false, false, None);
        assert!(!view.needs_sign_in);
        let mut session = status(McpTestState::NeedsAuth);
        session.origin = "session";
        let view = mcp_added_notice_view(&added, None, Some(&session), true, false, false, false, false, None);
        assert!(!view.needs_sign_in);
    }

    #[test]
    fn stderr_keeps_its_lines() {
        assert_eq!(reveal_lines("a\r\nb\nc"), "a\nb\nc");
        assert_eq!(reveal_lines("one"), "one");
        let lines = mcp_status_output(Some("boom"), Some("warn\nmore"));
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0].text, "Error:");
        assert_eq!(lines[0].chip.as_deref(), Some("boom"));
        assert_eq!(lines[1].text, "The last lines it wrote to stderr:");
        assert_eq!(lines[2].block.as_deref(), Some("warn\nmore"));
        assert_eq!(lines[2].class, "mcp-test-output");
        assert!(mcp_status_output(None, None).is_empty());
    }

    #[test]
    fn the_test_status_lines() {
        let status = status(McpTestState::Connected);
        let view = mcp_test_status_lines(&status, false, None, "12:00:00");
        assert_eq!(view.lines.len(), 1);
        assert_eq!(view.lines[0].text, "7 tool(s) listed in 1.2 s, tested at 12:00:00.");
        // With the state word in front when the entry's state came from elsewhere.
        let view = mcp_test_status_lines(&status, true, None, "12:00:00");
        assert_eq!(view.lines[0].text, "Connected 7 tool(s) listed in 1.2 s, tested at 12:00:00.");

        // The folder is named only when it is not the entry's own.
        let mut ran = status(McpTestState::Connected);
        ran.cwd = Some("/work/repo".to_string());
        assert_eq!(mcp_test_status_lines(&ran, false, Some("/work/repo"), "12:00:00").lines.len(), 1);
        assert_eq!(mcp_test_status_lines(&ran, false, None, "12:00:00").lines.len(), 2);
        // A wait under half a second is not worth a line.
        let mut queued = status(McpTestState::Connected);
        queued.queued_ms = Some(499.0);
        assert_eq!(mcp_test_status_lines(&queued, false, None, "12:00:00").lines.len(), 1);
        queued.queued_ms = Some(500.0);
        assert_eq!(mcp_test_status_lines(&queued, false, None, "12:00:00").lines.len(), 2);
        // Resources, and the server's own name and version.
        let mut rich = status(McpTestState::Connected);
        rich.resources = true;
        rich.server_info = Some(McpServerInfoText {
            name: "srv".into(),
            title: Some("My Server".into()),
            version: "1.2.3".into(),
        });
        let view = mcp_test_status_lines(&rich, false, None, "12:00:00");
        assert!(view.lines.iter().any(|line| line.text == "Server: My Server 1.2.3"));
        assert!(view.lines.iter().any(|line| line.text == "Offers resources."));
        let word = mcp_state_word("mcp.test.state.connected", McpStateTone::On);
        assert_eq!(word.class, "mcp-config-state is-on");
    }

    #[test]
    fn the_codemode_row_and_the_selection() {
        let codemode = McpCodemodeInfo {
            preference: None,
            preference_error: None,
            sandbox_state: None,
            builtin_disabled: false,
            builtin_settings_path: None,
            global_builtin_settings_path: None,
            project_override: None,
        };
        let row = mcp_codemode_row_view(&codemode);
        assert_eq!(row.title, "Code mode");
        assert_eq!(row.selection, "codemode");
        assert!(row.aria_label.starts_with("Code mode: "));
        assert_eq!(row.badge_class, format!("mcp-sidebar-badge is-{}", row.tone.as_str()));

        let servers = vec![McpServerInfo::default()];
        assert_eq!(selection_after_change(&servers, None, true), Some("codemode".to_string()));
        assert_eq!(selection_after_change(&[], None, false), None);
        assert_eq!(mcp_pane_kind(true), McpPaneKind::Add);
        assert_eq!(mcp_pane_kind(false), McpPaneKind::List);
    }
}

// ---------------------------------------------------------------------------
// One server's detail: what it is, why its controls are off, and its status.

/// `McpServerDetail`'s reading of one entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct McpDetailFlags {
    /// A connected test that listed tools: it goes under the Tools row's
    /// choice. A session's status lists nothing here.
    pub listed: bool,
    /// A refused entry never connects, so nothing in it runs or is sent.
    pub connects: bool,
    /// `transport === "http"`, or no transport and a url.
    pub http: bool,
    /// Neither http nor an explicit stdio: `transport === "stdio"` or a command.
    pub stdio: bool,
    /// The route never turns on an entry that references `PI_WEB_PASSWORD`;
    /// turning one off still works.
    pub password_keeps_off: bool,
    /// An entry that is not an object has no `enabled` to write; Remove still
    /// works.
    pub switchless: bool,
}

/// The entry's fields the detail pane reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct McpDetailInput<'a> {
    pub transport: Option<&'a str>,
    pub url: Option<&'a str>,
    pub command: Option<&'a str>,
    pub enabled: bool,
    pub web_password_field: Option<&'a str>,
    pub not_an_object: bool,
    pub invalid_error: Option<&'a str>,
    pub status_is_test: bool,
    pub status_connected: bool,
    pub status_tool_count: usize,
}

pub fn mcp_detail_flags(entry: &McpDetailInput<'_>) -> McpDetailFlags {
    let http = entry.transport == Some("http") || (entry.transport.is_none() && entry.url.is_some());
    let stdio = !http && (entry.transport == Some("stdio") || entry.command.is_some());
    McpDetailFlags {
        listed: entry.status_is_test && entry.status_connected && entry.status_tool_count > 0,
        connects: entry.invalid_error.is_none(),
        http,
        stdio,
        password_keeps_off: !entry.enabled && entry.web_password_field.is_some(),
        switchless: entry.not_an_object,
    }
}

/// The note under the controls: why they cannot be used, or, under
/// `-builtin:mcp`, that a change is written but no session connects its
/// servers. A block the notice above the list already states is not repeated
/// here; the controls point at that notice instead.
pub fn mcp_controls_note_key(
    block: Option<&str>,
    block_notice_id: Option<&str>,
    switchless: bool,
    password_keeps_off: bool,
    saved_while_off: bool,
) -> Option<String> {
    match block {
        Some(block) => {
            if block_notice_id.is_some() {
                None
            } else {
                Some(format!("mcp.reason.{}", block))
            }
        }
        None => {
            if switchless {
                Some("mcp.reason.entry-not-object".to_string())
            } else if password_keeps_off {
                Some("mcp.reason.web-password".to_string())
            } else if saved_while_off {
                Some("mcp.write.savedWhileOff".to_string())
            } else {
                None
            }
        }
    }
}

/// `saidAbove`: a test, sign-in or sign-out block that is the write block is
/// said by the notice above the list too.
pub fn mcp_block_said_above(reason: Option<&str>, block: Option<&str>, block_notice_id: Option<&str>) -> bool {
    reason.is_some() && reason == block && block_notice_id.is_some()
}

/// The detail header's three buttons.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpDetailButtons {
    /// `i18n.remove` / `i18n.removing`.
    pub remove_label_key: &'static str,
    pub remove_disabled: bool,
    pub switch_disabled: bool,
    pub switch_loading: bool,
    /// `mcp.server.switchOn` / `mcp.server.switchOff`.
    pub switch_label_key: &'static str,
    pub test_disabled: bool,
    pub test_busy: bool,
    /// `mcp.test.button` / `mcp.test.testing`.
    pub test_label_key: &'static str,
    /// Test points at the notice above the list when that notice already says
    /// why it cannot be used, and at its own line otherwise.
    pub test_described_by_notice: bool,
}

pub struct McpDetailButtonInput<'a> {
    pub busy: Option<&'a str>,
    pub key: &'a str,
    pub controls_busy: bool,
    pub blocked: bool,
    pub switchless: bool,
    pub password_keeps_off: bool,
    pub enabled: bool,
    pub test_running: bool,
    pub test_blocked: bool,
    pub test_block_said_above: bool,
}

pub fn mcp_detail_buttons(input: &McpDetailButtonInput<'_>) -> McpDetailButtons {
    let busy = |action: &str| input.busy == Some(format!("{}:{}", action, input.key).as_str());
    McpDetailButtons {
        remove_label_key: if busy("remove") { "i18n.removing" } else { "i18n.remove" },
        remove_disabled: input.controls_busy || input.blocked,
        switch_disabled: input.controls_busy || input.blocked || input.switchless || input.password_keeps_off,
        switch_loading: busy("switch"),
        switch_label_key: if input.enabled { "mcp.server.switchOff" } else { "mcp.server.switchOn" },
        test_disabled: input.test_running || input.test_blocked,
        test_busy: input.test_running,
        test_label_key: if input.test_running { "mcp.test.testing" } else { "mcp.test.button" },
        test_described_by_notice: input.test_blocked && input.test_block_said_above,
    }
}

/// `focusIfLost`'s trigger for Test: the button is disabled while its test
/// runs, which drops focus to the page behind Settings; it gets it back once
/// the answer is in, only from there.
pub fn mcp_test_focus_return(was_running: bool, running: bool) -> bool {
    was_running && !running
}

/// One line of the Status row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpStatusRowLine {
    /// `mcp-config-state is-<tone>`, or one of the line classes.
    pub class: String,
    /// The line's text, when it has one of its own (the chips and the status
    /// lines carry their own).
    pub text: Option<String>,
    pub role_alert: bool,
    /// The line carries the id Test points at.
    pub is_test_block_line: bool,
}

/// What the Status row reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpStatusRowInput {
    /// The row's state, as `mcpServerRowState` named it.
    pub state: String,
    pub state_label_key: &'static str,
    pub state_tone: McpStateTone,
    pub invalid_error: Option<String>,
    pub web_password_field: Option<String>,
    /// Whether the status's own state word is left out, because the label has
    /// just said it.
    pub show_status_state: bool,
    pub has_status: bool,
    /// `mcpRowStateDetailKey()`: what to do about what the label says.
    pub state_detail_key: Option<&'static str>,
    pub test_queue_timed_out: bool,
    pub test_error: Option<McpActionFailure>,
    pub test_block: Option<McpTestBlock>,
    /// A notice above the list already says why Test cannot be used.
    pub test_block_said: bool,
    /// The entry runs a shell command.
    pub has_command_fields: bool,
}

/// `McpStatusRow`'s lines, in order: the state word, a refusal's own line and
/// the web-password line (each carrying Test's id when it is what Test points
/// at), the status lines, the "not tested yet" line when there is no status and
/// Test is offered, the state detail, the test's own failures, why Test cannot
/// be used, and that a command is run.
pub fn mcp_status_row_lines(input: &McpStatusRowInput) -> Vec<McpStatusRowLine> {
    let mut lines = Vec::new();
    // The refusal's own line, when it already says why Test cannot be used.
    let block_said_by = match (input.test_block, input.state.as_str()) {
        (Some(McpTestBlock::Invalid), "invalid") => Some("state"),
        (Some(McpTestBlock::WebPassword), _) if input.web_password_field.is_some() => Some("password"),
        _ => None,
    };
    let block_said = block_said_by.is_some();
    lines.push(McpStatusRowLine {
        class: format!("mcp-config-state is-{}", input.state_tone.as_str()),
        text: Some(input.state_label_key.to_string()),
        role_alert: false,
        is_test_block_line: false,
    });
    if input.state == "invalid" {
        lines.push(McpStatusRowLine {
            class: "mcp-config-line is-warning".to_string(),
            text: Some(format!(
                "{} {}",
                message("mcp.server.invalid").unwrap_or("mcp.server.invalid"),
                reveal_hidden_characters(input.invalid_error.as_deref().unwrap_or(""))
            )),
            role_alert: false,
            is_test_block_line: block_said_by == Some("state"),
        });
    }
    // Whatever the state: it is also why a web-password entry's state has no
    // sentence of its own.
    if input.web_password_field.is_some() {
        lines.push(McpStatusRowLine {
            class: "mcp-config-line is-warning".to_string(),
            text: Some(message("mcp.server.webPassword").unwrap_or("mcp.server.webPassword").to_string()),
            role_alert: false,
            is_test_block_line: block_said_by == Some("password"),
        });
    }
    if input.has_status {
        // The status lines themselves are `mcp_test_status_lines`' and
        // `mcp_session_status_lines`'; this line only says the row has them.
        lines.push(McpStatusRowLine { class: "mcp-config-line".to_string(), text: None, role_alert: false, is_test_block_line: false });
    } else if input.test_block.is_none() {
        lines.push(McpStatusRowLine {
            class: "mcp-config-line is-dim".to_string(),
            text: Some(message("mcp.test.never").unwrap_or("mcp.test.never").to_string()),
            role_alert: false,
            is_test_block_line: false,
        });
    }
    // After the status lines: what to expect or do about what they report.
    if let Some(key) = input.state_detail_key {
        lines.push(McpStatusRowLine {
            class: "mcp-config-line".to_string(),
            text: Some(message(key).unwrap_or(key).to_string()),
            role_alert: false,
            is_test_block_line: false,
        });
    }
    if input.test_queue_timed_out {
        lines.push(McpStatusRowLine {
            class: "mcp-config-line is-error".to_string(),
            text: Some(message("mcp.test.queueTimedOut").unwrap_or("mcp.test.queueTimedOut").to_string()),
            role_alert: true,
            is_test_block_line: false,
        });
    }
    if let Some(error) = &input.test_error {
        lines.push(McpStatusRowLine {
            class: "mcp-config-line is-error".to_string(),
            text: Some(format!(
                "{} {}",
                message("mcp.test.requestFailed").unwrap_or("mcp.test.requestFailed"),
                test_failure_text(error)
            )),
            role_alert: true,
            is_test_block_line: false,
        });
    }
    if let Some(block) = input.test_block {
        if !block_said && !input.test_block_said {
            lines.push(McpStatusRowLine {
                class: "mcp-config-line is-dim".to_string(),
                text: Some(block.message_key().to_string()),
                role_alert: false,
                is_test_block_line: true,
            });
        }
    }
    // Its own line, so no locale has to join two sentences with a space.
    if input.test_block.is_none() && input.has_command_fields {
        lines.push(McpStatusRowLine {
            class: "mcp-config-line is-dim".to_string(),
            text: Some(super::mcp_config_helpers::MCP_TEST_SERIAL_KEY.to_string()),
            role_alert: false,
            is_test_block_line: false,
        });
    }
    lines
}

#[cfg(test)]
mod detail_tests {
    use super::*;

    #[test]
    fn an_entrys_detail_flags() {
        let http = McpDetailInput { transport: None, url: Some("https://x"), ..McpDetailInput::default() };
        let flags = mcp_detail_flags(&http);
        assert!(flags.http);
        assert!(!flags.stdio);
        assert!(flags.connects);

        let stdio = McpDetailInput { transport: Some("stdio"), command: Some("npx x"), ..McpDetailInput::default() };
        assert!(!mcp_detail_flags(&stdio).http);
        assert!(mcp_detail_flags(&stdio).stdio);

        // An explicit http transport needs no url to be http.
        let explicit = McpDetailInput { transport: Some("http"), ..McpDetailInput::default() };
        assert!(mcp_detail_flags(&explicit).http);
        assert!(!mcp_detail_flags(&explicit).stdio);

        // Only a connected test that listed tools shows them; a session does not.
        let listed = McpDetailInput { status_is_test: true, status_connected: true, status_tool_count: 3, ..McpDetailInput::default() };
        assert!(mcp_detail_flags(&listed).listed);
        assert!(!mcp_detail_flags(&McpDetailInput { status_tool_count: 3, ..McpDetailInput::default() }).listed);
        assert!(!mcp_detail_flags(&McpDetailInput { status_is_test: true, status_connected: false, status_tool_count: 3, ..McpDetailInput::default() }).listed);

        // A refused entry connects nothing; a web-password entry stays off;
        // an entry that is not an object has no switch.
        assert!(!mcp_detail_flags(&McpDetailInput { invalid_error: Some("bad"), ..McpDetailInput::default() }).connects);
        let password = McpDetailInput { enabled: false, web_password_field: Some("PI_WEB_PASSWORD"), ..McpDetailInput::default() };
        assert!(mcp_detail_flags(&password).password_keeps_off);
        // On, the route's refusal does not apply.
        assert!(!mcp_detail_flags(&McpDetailInput { enabled: true, web_password_field: Some("PI_WEB_PASSWORD"), ..McpDetailInput::default() }).password_keeps_off);
        assert!(mcp_detail_flags(&McpDetailInput { not_an_object: true, ..McpDetailInput::default() }).switchless);
    }

    #[test]
    fn the_controls_note() {
        // A block the notice above the list states is not repeated.
        assert_eq!(mcp_controls_note_key(Some("mcp-off"), Some("notice-1"), false, false, false), None);
        assert_eq!(mcp_controls_note_key(Some("mcp-off"), None, false, false, false).as_deref(), Some("mcp.reason.mcp-off"));
        // The block wins over the rest.
        assert_eq!(mcp_controls_note_key(Some("b"), None, true, true, true).as_deref(), Some("mcp.reason.b"));
        assert_eq!(mcp_controls_note_key(None, None, true, true, true).as_deref(), Some("mcp.reason.entry-not-object"));
        assert_eq!(mcp_controls_note_key(None, None, false, true, true).as_deref(), Some("mcp.reason.web-password"));
        assert_eq!(mcp_controls_note_key(None, None, false, false, true).as_deref(), Some("mcp.write.savedWhileOff"));
        assert_eq!(mcp_controls_note_key(None, None, false, false, false), None);
        assert_eq!(message("mcp.reason.web-password"), Some("It references PI_WEB_PASSWORD, so Pi Web does not turn it on."));
        assert_eq!(
            message("mcp.write.savedWhileOff"),
            Some("Changes are saved to the file, but no session connects these servers while builtin:mcp is off.")
        );

        assert!(mcp_block_said_above(Some("a"), Some("a"), Some("notice")));
        assert!(!mcp_block_said_above(Some("a"), Some("a"), None));
        assert!(!mcp_block_said_above(Some("a"), Some("b"), Some("notice")));
        assert!(!mcp_block_said_above(None, None, Some("notice")));
    }

    #[test]
    fn the_three_buttons() {
        let base = McpDetailButtonInput {
            busy: None,
            key: "k",
            controls_busy: false,
            blocked: false,
            switchless: false,
            password_keeps_off: false,
            enabled: false,
            test_running: false,
            test_blocked: false,
            test_block_said_above: false,
        };
        let idle = mcp_detail_buttons(&base);
        assert_eq!(idle.remove_label_key, "i18n.remove");
        assert!(!idle.remove_disabled);
        assert!(!idle.switch_disabled);
        assert!(!idle.switch_loading);
        assert_eq!(idle.switch_label_key, "mcp.server.switchOn");
        assert_eq!(idle.test_label_key, "mcp.test.button");
        assert!(!idle.test_disabled);
        assert!(!idle.test_busy);

        // Busy states name the entry.
        let removing = McpDetailButtonInput { busy: Some("remove:k"), ..base };
        assert_eq!(mcp_detail_buttons(&removing).remove_label_key, "i18n.removing");
        assert_eq!(mcp_detail_buttons(&McpDetailButtonInput { busy: Some("remove:other"), ..base }).remove_label_key, "i18n.remove");
        let switching = McpDetailButtonInput { busy: Some("switch:k"), enabled: true, ..base };
        let view = mcp_detail_buttons(&switching);
        assert!(view.switch_loading);
        assert_eq!(view.switch_label_key, "mcp.server.switchOff");

        // A blocked entry disables Remove and the switch; a switchless or
        // web-password entry disables only the switch.
        let blocked = mcp_detail_buttons(&McpDetailButtonInput { blocked: true, ..base });
        assert!(blocked.remove_disabled && blocked.switch_disabled);
        let password = mcp_detail_buttons(&McpDetailButtonInput { password_keeps_off: true, ..base });
        assert!(!password.remove_disabled && password.switch_disabled);
        let switchless = mcp_detail_buttons(&McpDetailButtonInput { switchless: true, controls_busy: true, ..base });
        assert!(switchless.switch_disabled);
        assert!(switchless.remove_disabled);

        // A running test is busy and disabled, and points at its own line
        // unless a notice above already says why it cannot be used.
        let testing = mcp_detail_buttons(&McpDetailButtonInput { test_running: true, ..base });
        assert!(testing.test_disabled && testing.test_busy);
        assert_eq!(testing.test_label_key, "mcp.test.testing");
        assert!(!testing.test_described_by_notice);
        let said = mcp_detail_buttons(&McpDetailButtonInput { test_blocked: true, test_block_said_above: true, ..base });
        assert!(said.test_disabled);
        assert!(said.test_described_by_notice);
        let unsaid = mcp_detail_buttons(&McpDetailButtonInput { test_blocked: true, ..base });
        assert!(!unsaid.test_described_by_notice);

        assert!(!mcp_test_focus_return(false, true));
        assert!(mcp_test_focus_return(true, false));
        assert!(!mcp_test_focus_return(true, true));
    }

    #[test]
    fn the_status_rows_lines() {
        let base = McpStatusRowInput {
            state: "connected".to_string(),
            state_label_key: "mcp.state.connected",
            state_tone: McpStateTone::On,
            invalid_error: None,
            web_password_field: None,
            show_status_state: false,
            has_status: true,
            state_detail_key: None,
            test_queue_timed_out: false,
            test_error: None,
            test_block: None,
            test_block_said: false,
            has_command_fields: false,
        };
        let lines = mcp_status_row_lines(&base);
        // The state word, then the status lines' own line.
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].text.as_deref(), Some("Connected when tested"));
        assert!(lines[0].class.starts_with("mcp-config-state is-"));
        assert_eq!(lines[1].text, None);

        // No status and no test block: "not tested yet".
        let never = McpStatusRowInput { has_status: false, state: "unknown".into(), ..base.clone() };
        let lines = mcp_status_row_lines(&never);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[1].text.as_deref(), Some("Not tested yet."));
        // With a test block, that line is the block's instead.
        let blocked = McpStatusRowInput { has_status: false, test_block: Some(McpTestBlock::McpOff), ..never.clone() };
        let lines = mcp_status_row_lines(&blocked);
        assert_eq!(lines[1].text.as_deref(), Some(McpTestBlock::McpOff.message_key()));
        assert!(lines[1].is_test_block_line);

        // A refused entry: the refusal's line carries Test's id.
        let invalid = McpStatusRowInput {
            state: "invalid".into(),
            invalid_error: Some("no command".into()),
            has_status: false,
            test_block: Some(McpTestBlock::Invalid),
            ..base.clone()
        };
        let lines = mcp_status_row_lines(&invalid);
        assert_eq!(lines.len(), 2);
        assert!(lines[1].is_test_block_line);
        assert!(lines[1].text.as_deref().unwrap().starts_with("Pi refuses this entry, so it never connects:"));

        // The web-password line carries it instead.
        let password = McpStatusRowInput {
            web_password_field: Some("PI_WEB_PASSWORD".into()),
            has_status: true,
            test_block: Some(McpTestBlock::WebPassword),
            ..base.clone()
        };
        let lines = mcp_status_row_lines(&password);
        assert_eq!(lines.len(), 3);
        assert!(lines[1].is_test_block_line);
        assert!(!lines[2].is_test_block_line, "the status line does not carry Test's id");

        // A notice above already says it: no extra line.
        let said = McpStatusRowInput { has_status: false, test_block: Some(McpTestBlock::McpOff), test_block_said: true, ..never.clone() };
        assert_eq!(mcp_status_row_lines(&said).len(), 1);

        // The state detail comes after the status lines; the test's own
        // failures are alerts.
        let detail = McpStatusRowInput {
            state_detail_key: Some("mcp.state.connected"),
            test_queue_timed_out: true,
            test_error: Some(McpActionFailure { error: "boom".into(), ..McpActionFailure::default() }),
            ..base.clone()
        };
        let lines = mcp_status_row_lines(&detail);
        assert_eq!(lines.len(), 5);
        assert_eq!(lines[2].text.as_deref(), Some("Connected when tested"));
        assert_eq!(lines[3].text.as_deref(), Some("Another test of a server that runs a shell command did not finish in time, so this one did not start. Try again."));
        assert!(lines[3].role_alert);
        assert!(lines[4].role_alert);
        assert!(lines[4].text.as_deref().unwrap().starts_with("Could not test the server:"));

        // A command's own line, only when Test is offered.
        let serial = McpStatusRowInput { has_command_fields: true, ..base.clone() };
        let lines = mcp_status_row_lines(&serial);
        assert_eq!(lines.last().unwrap().text.as_deref(), Some(message(super::super::mcp_config_helpers::MCP_TEST_SERIAL_KEY).unwrap()));
        let serial_blocked = McpStatusRowInput { has_command_fields: true, test_block: Some(McpTestBlock::McpOff), ..base };
        assert!(mcp_status_row_lines(&serial_blocked).iter().all(|line| line.text.as_deref() != Some(message(super::super::mcp_config_helpers::MCP_TEST_SERIAL_KEY).unwrap())));
    }
}

// ---------------------------------------------------------------------------
// The Code mode choice row.

/// `McpCodemodeDetail`'s Mode row: Automatic or Always on, and everything that
/// can be said about the choice.
#[derive(Debug, Clone, PartialEq)]
pub struct McpCodemodeChoiceView {
    /// A server change is on its way, so both options wait.
    pub waiting: bool,
    /// The preference could be read. When it could not, the row shows why.
    pub shows_preference: bool,
    pub preference: Option<super::mcp_config_helpers::McpCodemodePreference>,
    pub automatic_label_key: &'static str,
    pub always_label_key: &'static str,
    /// Always on is unavailable: the sandbox cannot run, or a setting turns it
    /// off.
    pub always_disabled: bool,
    /// The reason, as the option's description.
    pub always_disabled_reason: Option<McpNoticeText>,
    pub automatic_disabled: bool,
    /// The choice's own save, when the save is the choice's.
    pub choice_saving: bool,
    pub choice_error: Option<McpLoadFailure>,
    /// `mcp.codemode.automaticDescription` / `mcp.codemode.alwaysDescription`.
    pub description_key: &'static str,
    pub preference_error: Option<String>,
    /// A trusted project's own `defaultTools` decides it there, and whether
    /// automatic turns it on for the server that connects.
    pub notices: Vec<McpNoticeText>,
}

pub fn mcp_codemode_choice_view(
    codemode: &McpCodemodeInfo,
    auto_enable: super::mcp_config_helpers::McpAutoEnableCodemode,
    save: &McpCodemodeSaveState,
    server_busy: bool,
) -> McpCodemodeChoiceView {
    let waiting = save.saving || server_busy;
    // A save shows its progress and failure in the row it was made from.
    let choice_is_target = save.target.is_none() || save.target == Some(McpCodemodeSaveTarget::Preference);
    let choice = if choice_is_target { save } else { &McpCodemodeSaveState { saving: false, error: None, target: None } };
    let preference = super::mcp_config_helpers::mcp_effective_codemode_preference(codemode);
    let always_unavailable = super::mcp_config_helpers::mcp_codemode_always_unavailable_notice(codemode);
    let mut notices = Vec::new();
    if let Some(notice) = super::mcp_config_helpers::mcp_codemode_project_override_notice(codemode) {
        notices.push(notice);
    }
    if let Some(notice) = super::mcp_config_helpers::mcp_codemode_automatic_notice(codemode, auto_enable) {
        notices.push(notice);
    }
    McpCodemodeChoiceView {
        waiting,
        shows_preference: preference.is_some(),
        preference,
        automatic_label_key: mcp_codemode_state_key(super::mcp_config_helpers::McpCodemodeRowState::Automatic),
        always_label_key: mcp_codemode_state_key(super::mcp_config_helpers::McpCodemodeRowState::Always),
        always_disabled: waiting || always_unavailable.is_some(),
        always_disabled_reason: always_unavailable,
        automatic_disabled: waiting,
        choice_saving: choice.saving,
        choice_error: choice.error.clone(),
        description_key: match preference {
            Some(super::mcp_config_helpers::McpCodemodePreference::Always) => "mcp.codemode.alwaysDescription",
            _ => "mcp.codemode.automaticDescription",
        },
        preference_error: codemode.preference_error.clone(),
        notices,
    }
}

#[cfg(test)]
mod codemode_choice_tests {
    use super::*;

    fn codemode(preference: Option<super::mcp_config_helpers::McpCodemodePreference>, error: Option<&str>) -> McpCodemodeInfo {
        McpCodemodeInfo {
            preference,
            preference_error: error.map(str::to_string),
            sandbox_state: None,
            builtin_disabled: false,
            builtin_settings_path: None,
            global_builtin_settings_path: None,
            project_override: None,
        }
    }

    fn auto() -> super::mcp_config_helpers::McpAutoEnableCodemode {
        super::mcp_config_helpers::McpAutoEnableCodemode::False { path: String::new() }
    }

    #[test]
    fn the_choice_rows_options() {
        let automatic = codemode(Some(super::mcp_config_helpers::McpCodemodePreference::Automatic), None);
        let save = McpCodemodeSaveState { saving: false, error: None, target: None };
        let view = mcp_codemode_choice_view(&automatic, auto(), &save, false);
        assert!(view.shows_preference);
        assert_eq!(view.preference, Some(super::mcp_config_helpers::McpCodemodePreference::Automatic));
        assert_eq!(view.description_key, "mcp.codemode.automaticDescription");
        assert_eq!(message(view.description_key), Some("Turns on when an MCP server that uses code mode connects."));
        assert!(!view.automatic_disabled);
        assert_eq!(message(view.automatic_label_key).is_some(), true);

        // Always on names its own description.
        let always = codemode(Some(super::mcp_config_helpers::McpCodemodePreference::Always), None);
        let view = mcp_codemode_choice_view(&always, auto(), &save, false);
        assert_eq!(view.description_key, "mcp.codemode.alwaysDescription");
        assert_eq!(message(view.description_key), Some("Sessions start with Code mode on."));

        // A server change on its way makes both options wait.
        let busy = mcp_codemode_choice_view(&always, auto(), &save, true);
        assert!(busy.waiting);
        assert!(busy.automatic_disabled);
        assert!(busy.always_disabled);

        // A save for another row does not show here.
        let other = McpCodemodeSaveState { saving: true, error: None, target: Some(McpCodemodeSaveTarget::Mode) };
        assert!(!mcp_codemode_choice_view(&automatic, auto(), &other, false).choice_saving);
        let own = McpCodemodeSaveState { saving: true, error: None, target: Some(McpCodemodeSaveTarget::Preference) };
        assert!(mcp_codemode_choice_view(&automatic, auto(), &own, false).choice_saving);
        // A save without a target is the choice's.
        let untargeted = McpCodemodeSaveState { saving: true, error: None, target: None };
        assert!(mcp_codemode_choice_view(&automatic, auto(), &untargeted, false).choice_saving);
    }

    #[test]
    fn an_unreadable_preference_says_why() {
        let unreadable = codemode(None, Some("bad json"));
        let save = McpCodemodeSaveState { saving: false, error: None, target: None };
        let view = mcp_codemode_choice_view(&unreadable, auto(), &save, false);
        assert!(!view.shows_preference);
        assert_eq!(view.preference_error.as_deref(), Some("bad json"));
        assert_eq!(message("mcp.codemode.preferenceError"), Some("Cannot read the global settings file:"));
        assert_eq!(message("mcp.codemode.saveFailed"), Some("Could not save the choice:"));
        assert_eq!(message("i18n.saving"), Some("Saving…"));
    }
}

// ---------------------------------------------------------------------------
// The Code mode pane's mode and budget rows.

/// `McpCodemodeSaveFailure`: a Code mode save's reason, in the file's words
/// where they exist. A timeout and an internal error have none of their own,
/// so the timeout says it may not have saved and an internal one shows the
/// error text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpSaveFailureView {
    TimedOut(&'static str),
    /// `mcp.reason.{reason}`.
    Reason(String),
    /// The raw error, drawn in a chip.
    Text(String),
}

pub fn mcp_codemode_save_failure(error: &McpLoadFailure) -> McpSaveFailureView {
    if error.timed_out {
        return McpSaveFailureView::TimedOut("mcp.codemode.saveTimedOut");
    }
    match error.reason.as_deref() {
        Some(reason) if reason != "internal" => McpSaveFailureView::Reason(format!("mcp.reason.{}", reason)),
        _ => McpSaveFailureView::Text(reveal_hidden_characters(&error.error)),
    }
}

/// `McpCodemodeModeRow`: the global `codemode.mode`, whether the active
/// built-in and extension tools stay declared to the model while Code mode is
/// on (`on`, pi's default) or are reached only from scripts (`only`). Sessions
/// read it when they start. Choosing the pressed option saves too while the
/// stored value is not a mode, which that replaces.
#[derive(Debug, Clone, PartialEq)]
pub struct McpCodemodeModeRowView {
    pub label_key: &'static str,
    pub on_label_key: &'static str,
    pub only_label_key: &'static str,
    pub value: CodemodeMode,
    /// Both options wait while a save or a server change is on its way.
    pub disabled: bool,
    pub description_key: &'static str,
    pub notices: Vec<McpNoticeText>,
    /// The mode's own save, when the save is the mode's.
    pub own_saving: bool,
    pub own_error: Option<McpLoadFailure>,
    pub saving_key: &'static str,
    pub save_failed_key: &'static str,
}

pub fn mcp_codemode_mode_row_view(
    mode: &super::mcp_config_helpers::McpCodemodeMode,
    codemode: &McpCodemodeInfo,
    save: &McpCodemodeSaveState,
    waiting: bool,
) -> McpCodemodeModeRowView {
    let own = save.target == Some(McpCodemodeSaveTarget::Mode);
    McpCodemodeModeRowView {
        label_key: "mcp.codemode.toolMode",
        on_label_key: super::mcp_config_helpers::mcp_codemode_mode_key(CodemodeMode::On),
        only_label_key: super::mcp_config_helpers::mcp_codemode_mode_key(CodemodeMode::Only),
        value: mode.value,
        disabled: waiting,
        description_key: super::mcp_config_helpers::mcp_codemode_mode_description_key(mode.value),
        notices: super::mcp_config_helpers::mcp_codemode_mode_notices(codemode, Some(mode)),
        own_saving: own && save.saving,
        own_error: if own { save.error.clone() } else { None },
        saving_key: "i18n.saving",
        save_failed_key: "mcp.codemode.toolMode.saveFailed",
    }
}

/// Whether choosing an option saves: only a different value (or one that
/// replaces an unreadable stored value) does.
pub fn mcp_codemode_mode_choice_saves(mode: &super::mcp_config_helpers::McpCodemodeMode, value: CodemodeMode) -> bool {
    super::mcp_config_helpers::mcp_codemode_mode_changes(
        &super::mcp_config_helpers::CodemodeModeSetting { value: mode.value, invalid: mode.invalid.clone() },
        value,
    )
}

/// `McpCodemodeInlineBudgetRow`: the estimated tokens the codemode tool's
/// description may spend declaring tools. The field is empty for pi's default,
/// which its placeholder shows; Save (or Enter) writes the change, and saving
/// it empty removes the key. While any Code mode or server write is on its way
/// the field is read-only rather than disabled, so it keeps focus, and Save,
/// which is disabled then, gives focus back to the field once its answer is in.
#[derive(Debug, Clone, PartialEq)]
pub struct McpCodemodeBudgetRowView {
    pub label_key: &'static str,
    pub unit_key: &'static str,
    pub save_key: &'static str,
    pub saving_key: &'static str,
    pub description_key: &'static str,
    pub invalid_draft_key: &'static str,
    pub save_failed_key: &'static str,
    /// The field's text and its placeholder: pi's default.
    pub draft: String,
    pub placeholder: String,
    /// A whole number in range, or an empty field.
    pub valid: bool,
    /// The draft differs from what is stored.
    pub changes: bool,
    pub read_only: bool,
    pub save_disabled: bool,
    /// The hint under the field, with pi's default filled in.
    pub description: String,
    /// The invalid draft's sentence, with the maximum filled in.
    pub invalid_draft: String,
    pub notices: Vec<McpNoticeText>,
    pub own_saving: bool,
    pub own_error: Option<McpLoadFailure>,
}

pub fn mcp_codemode_budget_row_view(
    budget: &super::mcp_config_helpers::McpCodemodeInlineBudget,
    save: &McpCodemodeSaveState,
    waiting: bool,
    draft: &str,
) -> McpCodemodeBudgetRowView {
    let parsed = super::mcp_config_helpers::parse_mcp_inline_budget_draft(draft, budget.max);
    let changes = super::mcp_config_helpers::mcp_inline_budget_draft_changes(budget, parsed);
    let own = save.target == Some(McpCodemodeSaveTarget::InlineBudget);
    let number = |value: f64| value.to_string();
    let description = match message("mcp.codemode.inlineBudget.description") {
        Some(template) => interpolate_message(template, &[("default", &number(budget.default))]),
        None => "mcp.codemode.inlineBudget.description".to_string(),
    };
    let invalid_draft = match message("mcp.codemode.inlineBudget.invalidDraft") {
        Some(template) => interpolate_message(template, &[("max", &number(budget.max))]),
        None => "mcp.codemode.inlineBudget.invalidDraft".to_string(),
    };
    McpCodemodeBudgetRowView {
        label_key: "mcp.codemode.inlineBudget",
        unit_key: "mcp.codemode.inlineBudget.unit",
        save_key: "mcp.codemode.inlineBudget.save",
        saving_key: "i18n.saving",
        description_key: "mcp.codemode.inlineBudget.description",
        invalid_draft_key: "mcp.codemode.inlineBudget.invalidDraft",
        save_failed_key: "mcp.codemode.inlineBudget.saveFailed",
        draft: draft.to_string(),
        placeholder: number(budget.default),
        valid: parsed.ok(),
        changes,
        read_only: waiting,
        save_disabled: !changes || waiting,
        description,
        invalid_draft,
        notices: super::mcp_config_helpers::mcp_codemode_inline_budget_notices(budget),
        own_saving: own && save.saving,
        own_error: if own { save.error.clone() } else { None },
    }
}

/// The budget's Save: Enter or the button, only for a valid draft that differs
/// and while nothing is on its way.
pub fn mcp_budget_save_submits(valid: bool, changes: bool, waiting: bool) -> bool {
    valid && changes && !waiting
}

/// `focusIfLost` after a budget save: the button is disabled while the save
/// runs, so the field gets focus back once the answer is in.
pub fn mcp_budget_focus_return(was_saving: bool, saving: bool) -> bool {
    was_saving && !saving
}

#[cfg(test)]
mod codemode_rows_tests {
    use super::*;

    fn codemode_with_mode(_mode: CodemodeMode) -> McpCodemodeInfo {
        McpCodemodeInfo {
            preference: Some(super::mcp_config_helpers::McpCodemodePreference::Automatic),
            preference_error: None,
            sandbox_state: None,
            builtin_disabled: false,
            builtin_settings_path: None,
            global_builtin_settings_path: None,
            project_override: None,
        }
    }

    fn budget(value: Option<f64>, max: f64, default: f64) -> super::mcp_config_helpers::McpCodemodeInlineBudget {
        super::mcp_config_helpers::McpCodemodeInlineBudget {
            settings_path: "~/.pi/settings.json".into(),
            default,
            max,
            value,
            invalid: None,
            project_override: None,
        }
    }

    #[test]
    fn a_save_failure_names_its_reason() {
        let timed_out = McpLoadFailure { error: "aborted".into(), reason: None, timed_out: true };
        assert_eq!(
            mcp_codemode_save_failure(&timed_out),
            McpSaveFailureView::TimedOut("mcp.codemode.saveTimedOut")
        );
        assert_eq!(
            message("mcp.codemode.saveTimedOut"),
            Some("Pi Web did not answer in time, so the choice may not have been saved.")
        );
        // A reason in the file's words.
        let refused = McpLoadFailure { error: "nope".into(), reason: Some("read-only".into()), timed_out: false };
        assert_eq!(mcp_codemode_save_failure(&refused), McpSaveFailureView::Reason("mcp.reason.read-only".into()));
        // An internal error shows its own text.
        let internal = McpLoadFailure { error: "boom".into(), reason: Some("internal".into()), timed_out: false };
        assert_eq!(mcp_codemode_save_failure(&internal), McpSaveFailureView::Text("boom".into()));
        let bare = McpLoadFailure { error: "plain".into(), reason: None, timed_out: false };
        assert_eq!(mcp_codemode_save_failure(&bare), McpSaveFailureView::Text("plain".into()));
    }

    #[test]
    fn the_mode_rows_options() {
        let mode = super::mcp_config_helpers::McpCodemodeMode {
            settings_path: "~/.pi/settings.json".into(),
            value: CodemodeMode::On,
            invalid: None,
            project_override: None,
        };
        let codemode = codemode_with_mode(CodemodeMode::On);
        let save = McpCodemodeSaveState { saving: false, error: None, target: None };
        let view = mcp_codemode_mode_row_view(&mode, &codemode, &save, false);
        assert_eq!(view.label_key, "mcp.codemode.toolMode");
        assert_eq!(view.value, CodemodeMode::On);
        assert!(!view.disabled);
        assert_eq!(view.description_key, super::mcp_config_helpers::mcp_codemode_mode_description_key(CodemodeMode::On));
        assert_eq!(view.saving_key, "i18n.saving");
        assert!(!view.own_saving);
        assert_eq!(view.own_error, None);

        // Waiting disables both options.
        assert!(mcp_codemode_mode_row_view(&mode, &codemode, &save, true).disabled);
        // Its own save shows here; another row's does not.
        let own = McpCodemodeSaveState { saving: true, error: None, target: Some(McpCodemodeSaveTarget::Mode) };
        assert!(mcp_codemode_mode_row_view(&mode, &codemode, &own, false).own_saving);
        let other = McpCodemodeSaveState { saving: true, error: None, target: Some(McpCodemodeSaveTarget::InlineBudget) };
        assert!(!mcp_codemode_mode_row_view(&mode, &codemode, &other, false).own_saving);

        // Only a different value saves; an unreadable stored value saves too.
        assert!(!mcp_codemode_mode_choice_saves(&mode, CodemodeMode::On));
        assert!(mcp_codemode_mode_choice_saves(&mode, CodemodeMode::Only));
        let unreadable = super::mcp_config_helpers::McpCodemodeMode {
            invalid: Some("yes".into()),
            ..mode.clone()
        };
        assert!(mcp_codemode_mode_choice_saves(&unreadable, CodemodeMode::On));
        assert_eq!(message("mcp.codemode.toolMode"), Some("Built-in tools"));
        assert_eq!(message("mcp.codemode.toolMode.saveFailed"), Some("Could not save the setting:"));
    }

    #[test]
    fn the_budget_rows_field() {
        let stored = budget(Some(1_200.0), 10_000.0, 2_000.0);
        let save = McpCodemodeSaveState { saving: false, error: None, target: None };
        // The field shows the stored value; the placeholder is pi's default.
        let view = mcp_codemode_budget_row_view(&stored, &save, false, "1200");
        assert_eq!(view.draft, "1200");
        assert_eq!(view.placeholder, "2000");
        assert!(view.valid);
        assert!(!view.changes);
        assert!(!view.save_disabled);
        assert!(view.description.contains("2000"), "{}", view.description);
        assert!(view.description.starts_with("Tokens the code mode section"));
        assert!(view.invalid_draft.contains("10000"), "{}", view.invalid_draft);

        // A changed number can be saved; an empty field removes the key.
        let changed = mcp_codemode_budget_row_view(&stored, &save, false, "1500");
        assert!(changed.valid && changed.changes && !changed.save_disabled);
        assert!(mcp_budget_save_submits(changed.valid, changed.changes, false));
        let cleared = mcp_codemode_budget_row_view(&stored, &save, false, "");
        assert!(cleared.valid && cleared.changes);

        // An invalid draft cannot be saved and says so.
        let invalid = mcp_codemode_budget_row_view(&stored, &save, false, "20k");
        assert!(!invalid.valid);
        assert!(!invalid.changes);
        assert!(invalid.save_disabled);
        assert!(!mcp_budget_save_submits(invalid.valid, invalid.changes, false));
        // Over the maximum is invalid too.
        assert!(!mcp_codemode_budget_row_view(&stored, &save, false, "99999").valid);

        // While a write is on its way the field is read-only, not disabled.
        let waiting = mcp_codemode_budget_row_view(&stored, &save, true, "1200");
        assert!(waiting.read_only);
        assert!(waiting.save_disabled);

        // Its own save shows in this row.
        let own = McpCodemodeSaveState { saving: true, error: None, target: Some(McpCodemodeSaveTarget::InlineBudget) };
        assert!(mcp_codemode_budget_row_view(&stored, &own, true, "1200").own_saving);
        assert!(mcp_budget_focus_return(true, false));
        assert!(!mcp_budget_focus_return(false, true));
    }
}

// ---------------------------------------------------------------------------
// The sign-in poll's key.

/// `activeFlowsKey`: the flows the panel is waiting on, as one string, so the
/// poll's effect re-runs only when that set changes. Each flow is
/// `key\u{1}flowId`, the flows joined by `\u{2}`.
pub const ACTIVE_FLOW_SEPARATOR: char = '\u{2}';
pub const ACTIVE_FLOW_FIELD_SEPARATOR: char = '\u{1}';

pub fn active_sign_in_flows<'a>(runs: impl IntoIterator<Item = (&'a str, &'a super::mcp_sign_in_helpers::McpSignInRun)>) -> String {
    let mut flows: Vec<String> = Vec::new();
    for (key, run) in runs {
        if super::mcp_sign_in_helpers::mcp_sign_in_active(Some(run)) {
            if let Some(flow) = &run.flow {
                flows.push(format!("{}{}{}", key, ACTIVE_FLOW_FIELD_SEPARATOR, flow.flow_id));
            }
        }
    }
    flows.join(&ACTIVE_FLOW_SEPARATOR.to_string())
}

/// The poll's key split back into the server key and the flow to ask about.
pub fn parse_active_sign_in_flows(key: &str) -> Vec<(String, String)> {
    if key.is_empty() {
        return Vec::new();
    }
    key.split(ACTIVE_FLOW_SEPARATOR)
        .filter_map(|item| {
            let mut parts = item.splitn(2, ACTIVE_FLOW_FIELD_SEPARATOR);
            let server_key = parts.next()?;
            let flow_id = parts.next()?;
            Some((server_key.to_string(), flow_id.to_string()))
        })
        .collect()
}

#[cfg(test)]
mod sign_in_poll_tests {
    use super::super::mcp_sign_in_helpers::{McpSignInFlowInfo, McpSignInPhase, McpSignInRun, MCP_SIGN_IN_POLL_MS};
    use super::*;

    fn run(flow_id: &str, phase: McpSignInPhase) -> McpSignInRun {
        McpSignInRun {
            starting: false,
            flow: Some(McpSignInFlowInfo {
                scope: McpScope::Global,
                name: "github".into(),
                flow_id: flow_id.into(),
                config_key: "github".into(),
                phase,
                authorization_url: None,
                redirect_url: None,
                expires_in_ms: 300_000,
                already_signed_in: false,
                refreshed: false,
                result: None,
                failure: None,
                error: None,
            }),
            deadline_at: None,
            error: None,
            gone: false,
            pasting: false,
            paste_error: None,
            cancelling: false,
            cancel_error: None,
            sign_out_error: None,
            signed_out: None,
            version: None,
        }
    }

    #[test]
    fn only_waiting_flows_are_polled() {
        let waiting = run("flow-1", McpSignInPhase::Authorize);
        let ended = run("flow-2", McpSignInPhase::Failed);
        let starting = McpSignInRun { starting: true, flow: None, ..run("flow-3", McpSignInPhase::Authorize) };
        let key = active_sign_in_flows(vec![("github", &waiting), ("broken", &ended), ("new", &starting)]);
        assert_eq!(key, format!("github{}flow-1", ACTIVE_FLOW_FIELD_SEPARATOR));
        assert_eq!(parse_active_sign_in_flows(&key), vec![("github".to_string(), "flow-1".to_string())]);

        // Several flows are joined and split back in order.
        let second = run("flow-9", McpSignInPhase::Finishing);
        let key = active_sign_in_flows(vec![("a", &waiting), ("b", &second)]);
        assert_eq!(
            parse_active_sign_in_flows(&key),
            vec![("a".to_string(), "flow-1".to_string()), ("b".to_string(), "flow-9".to_string())]
        );
        // Nothing waiting: no poll.
        assert!(active_sign_in_flows(vec![("broken", &ended)]).is_empty());
        assert!(parse_active_sign_in_flows("").is_empty());
        assert_eq!(MCP_SIGN_IN_POLL_MS, 1_000);
    }
}

// ---------------------------------------------------------------------------
// A scope's group of servers in the list.

/// The group's switch: on only while every server it can turn on is, so a
/// partial group reads as off beside its count and one click completes it. An
/// entry it never turns on (`PI_WEB_PASSWORD`, not an object) cannot hold it
/// off.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpGroupSwitchView {
    pub enabled: usize,
    pub total: usize,
    pub checked: bool,
    pub disabled: bool,
    pub loading: bool,
    pub described_by_notice: bool,
    /// `mcp.groupSwitchOn` / `mcp.groupSwitchOff`, naming the scope.
    pub label: String,
}

/// One row of the group: the server's name, its dot's tone and its badge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpGroupRowView {
    pub key: String,
    pub name: String,
    /// The row's name for a screen reader: the dot is hidden, so the state is
    /// part of the name.
    pub aria_label: String,
    pub text_class: String,
    pub tone: McpStateTone,
    pub badge_key: Option<&'static str>,
    pub selected: bool,
}

/// `McpServerGroupList` as the list draws it.
#[derive(Debug, Clone, PartialEq)]
pub struct McpGroupListView {
    pub label: String,
    /// Absent when the group lists nothing to turn on.
    pub switch: Option<McpGroupSwitchView>,
    pub status_note: Option<String>,
    pub status_error: Option<String>,
    pub empty_key: Option<&'static str>,
    pub rows: Vec<McpGroupRowView>,
}

pub fn mcp_group_list_view(
    group: &super::mcp_config_helpers::McpServerGroup,
    context: super::mcp_config_helpers::McpRowContext,
    selected: Option<&str>,
    blocked: bool,
    busy: Option<&str>,
    controls_busy: bool,
    status: Option<&McpGroupStatus>,
) -> McpGroupListView {
    let (enabled, total) = super::mcp_group_counts(&group.servers);
    let checked = super::mcp_config_helpers::mcp_group_switch_checked(&group.servers);
    let scope_label = message(scope_label_key(group.scope)).unwrap_or("").to_string();
    let switch = if total > 0 {
        let key = if checked { "mcp.groupSwitchOn" } else { "mcp.groupSwitchOff" };
        let template = message(key).unwrap_or(key);
        Some(McpGroupSwitchView {
            enabled,
            total,
            checked,
            disabled: controls_busy || blocked,
            loading: busy == Some(format!("group:{}", group.scope.as_str()).as_str()),
            described_by_notice: blocked,
            label: interpolate_message(template, &[("group", &scope_label)]),
        })
    } else {
        None
    };
    let status_text = status.map(group_status_text);
    let rows = group
        .servers
        .iter()
        .map(|server| {
            let key = mcp_server_key(server);
            let state = super::mcp_config_helpers::mcp_server_row_state(server, context);
            let tone = super::mcp_config_helpers::mcp_row_state_tone(state);
            let name = reveal_hidden_characters(&server.name);
            let state_label = super::mcp_config_helpers::mcp_row_state_label_key(state, server.status.as_ref().map(|row| &row.0));
            let template = message("mcp.rowLabel").unwrap_or("mcp.rowLabel");
            let aria_label = interpolate_message(
                template,
                &[("name", &name), ("state", message(state_label).unwrap_or(state_label))],
            );
            McpGroupRowView {
                key: key.clone(),
                name: name.clone(),
                aria_label,
                text_class: if tone == McpStateTone::On { "is-grow".to_string() } else { "is-grow is-muted".to_string() },
                tone,
                badge_key: super::mcp_config_helpers::mcp_row_state_badge_key(state),
                selected: selected == Some(key.as_str()),
            }
        })
        .collect();
    McpGroupListView {
        label: scope_label,
        switch,
        status_note: status_text.as_ref().and_then(|text| text.note.clone()),
        status_error: status_text.and_then(|text| text.error),
        empty_key: super::mcp_config_helpers::mcp_group_empty_key(group),
        rows,
    }
}

#[cfg(test)]
mod group_list_tests {
    use super::*;
    use super::super::mcp_config_helpers::{McpRowContext, McpServerGroup, McpServerInfo, McpScope};

    fn server(name: &str, enabled: bool, _state: McpServerRowState) -> McpServerInfo {
        McpServerInfo { scope: Some(McpScope::Global), name: name.into(), enabled, ..McpServerInfo::default() }
    }

    fn group(servers: Vec<McpServerInfo>) -> McpServerGroup {
        McpServerGroup { scope: McpScope::Global, file: None, servers }
    }

    #[test]
    fn a_partial_group_reads_as_off() {
        let servers = vec![server("a", true, McpServerRowState::On), server("b", false, McpServerRowState::Off)];
        let context = McpRowContext { mcp_available: true, project_servers_load: false };
        let view = mcp_group_list_view(&group(servers), context, None, false, None, false, None);
        let switch = view.switch.expect("a group with servers has a switch");
        assert_eq!((switch.enabled, switch.total), (1, 2));
        // One server is off, so the switch reads off and one click completes it.
        assert!(!switch.checked);
        assert!(!switch.disabled);
        assert!(!switch.loading);
        assert_eq!(view.rows.len(), 2);
        assert!(!view.rows[0].selected);
        // The dot is hidden, so the state is part of the row's name.
        assert!(view.rows[0].aria_label.contains(':'), "{}", view.rows[0].aria_label);
        assert_eq!(view.rows[0].text_class, "is-grow");
        assert_eq!(view.rows[1].text_class, "is-grow is-muted");
    }

    #[test]
    fn an_empty_group_says_why() {
        let context = McpRowContext { mcp_available: true, project_servers_load: false };
        let view = mcp_group_list_view(&group(Vec::new()), context, None, false, None, false, None);
        assert!(view.switch.is_none());
        assert_eq!(view.empty_key, Some("mcp.group.notListed"));
        assert!(view.rows.is_empty());
        assert_eq!(message("mcp.group.empty"), Some("No servers"));
        assert_eq!(message("mcp.rowLabel"), Some("{name}: {state}"));
        assert_eq!(message("mcp.groupSwitchOn"), Some("Turn off every {group} server"));
        assert_eq!(message("mcp.groupSwitchOff"), Some("Turn on every {group} server"));
    }

    #[test]
    fn the_group_switch_states() {
        let servers = vec![server("a", true, McpServerRowState::On)];
        let context = McpRowContext { mcp_available: true, project_servers_load: false };
        // Loading names the scope.
        let loading = mcp_group_list_view(&group(servers.clone()), context, Some("global:a"), false, Some("group:global"), true, None);
        let switch = loading.switch.unwrap();
        assert!(switch.loading);
        assert!(switch.disabled);
        assert!(switch.checked);
        assert!(switch.label.starts_with("Turn off every "));
        assert_eq!(loading.rows[0].key, "global:a");
        assert!(loading.rows[0].selected);
        // A block disables the switch and points it at the notice.
        let blocked = mcp_group_list_view(&group(servers), context, None, true, None, false, None).switch.unwrap();
        assert!(blocked.disabled);
        assert!(blocked.described_by_notice);
        // Another scope's busy flag does not show here.
        let other = mcp_group_list_view(&group(vec![server("a", false, McpServerRowState::Off)]), context, None, false, Some("group:project"), false, None);
        assert!(!other.switch.unwrap().loading);
    }
}

// ---------------------------------------------------------------------------
// The pane's notices.

/// Every control waits while a change, a Code mode save or a load is on its
/// way, so the listing a click acts on is the one shown, and one write's
/// answer never replaces what another just saved.
pub fn mcp_controls_busy(busy: bool, refreshing: bool, codemode_saving: bool) -> bool {
    busy || refreshing || codemode_saving
}

/// Which notice above the list says why a switch cannot be used; a disabled
/// control points at it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpNoticeId {
    /// The MCP-off notice.
    Unavailable,
    /// The project's trust notice.
    Trust,
}

pub fn mcp_block_notice_id(block: Option<&str>, unavailable_notice: bool, trust_untrusted: bool) -> Option<McpNoticeId> {
    match block {
        Some("mcp-off") => {
            if unavailable_notice {
                Some(McpNoticeId::Unavailable)
            } else {
                None
            }
        }
        Some(_) => {
            if trust_untrusted {
                Some(McpNoticeId::Trust)
            } else {
                None
            }
        }
        None => None,
    }
}

/// The trust notice's message: the notice's own text, then, when the project
/// has servers of its own and is read-only for another reason, why.
pub fn mcp_trust_message(notice_text: &str, project_read_only_key: Option<&str>, has_project_servers: bool) -> String {
    match project_read_only_key {
        Some(key) if has_project_servers => {
            let extra = message(key).unwrap_or(key);
            format!("{} {}", notice_text, extra)
        }
        _ => notice_text.to_string(),
    }
}

/// The removal's Undo notice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpUndoNoticeView {
    /// `undo-unavailable`: the removal cannot be undone, so no button shows.
    pub action_hidden: bool,
    /// `mcp.undo` / `mcp.undoing`.
    pub action_key: &'static str,
    pub action_disabled: bool,
    pub message: String,
    /// The undo's own failure, after the message.
    pub failed_text: Option<String>,
}

pub fn mcp_undo_notice_view(
    undo_name: &str,
    undo_path: &str,
    undoing: bool,
    controls_busy: bool,
    undo_unavailable: bool,
    undo_error: Option<&McpActionFailure>,
) -> McpUndoNoticeView {
    let template = message("mcp.removed").unwrap_or("mcp.removed");
    McpUndoNoticeView {
        action_hidden: undo_unavailable,
        action_key: if undoing { "mcp.undoing" } else { "mcp.undo" },
        action_disabled: undoing || controls_busy,
        message: interpolate_message(
            template,
            &[("name", &reveal_hidden_characters(undo_name)), ("path", &display_mcp_path(undo_path))],
        ),
        failed_text: undo_error.map(|error| {
            format!(
                "{} {}",
                message("mcp.undoFailed").unwrap_or("mcp.undoFailed"),
                action_failure_text(error)
            )
        }),
    }
}

#[cfg(test)]
mod notice_tests {
    use super::*;

    #[test]
    fn every_control_waits() {
        assert!(!mcp_controls_busy(false, false, false));
        assert!(mcp_controls_busy(true, false, false));
        assert!(mcp_controls_busy(false, true, false));
        assert!(mcp_controls_busy(false, false, true));
    }

    #[test]
    fn a_block_points_at_its_notice() {
        // MCP off: the unavailable notice, when there is one.
        assert_eq!(mcp_block_notice_id(Some("mcp-off"), true, true), Some(McpNoticeId::Unavailable));
        assert_eq!(mcp_block_notice_id(Some("mcp-off"), false, true), None);
        // Any other block: the trust notice, when it is showing.
        assert_eq!(mcp_block_notice_id(Some("project-untrusted"), false, true), Some(McpNoticeId::Trust));
        assert_eq!(mcp_block_notice_id(Some("project-untrusted"), true, false), None);
        assert_eq!(mcp_block_notice_id(None, true, true), None);
    }

    #[test]
    fn the_trust_message() {
        assert_eq!(mcp_trust_message("Trust this folder", None, false), "Trust this folder");
        // Another read-only reason is added when the project has servers.
        let key = super::super::mcp_config_helpers::McpWriteBlock::ProjectUntrusted.read_only_key();
        let message = mcp_trust_message("Trust this folder", Some(key), true);
        assert!(message.starts_with("Trust this folder "), "{}", message);
        assert!(message.len() > "Trust this folder ".len());
        // With no project servers, the extra sentence is left out.
        assert_eq!(mcp_trust_message("Trust this folder", Some(key), false), "Trust this folder");
    }

    #[test]
    fn the_undo_notice() {
        let view = mcp_undo_notice_view("github", "/home/u/.pi/mcp.json", false, false, false, None);
        assert!(!view.action_hidden);
        assert_eq!(view.action_key, "mcp.undo");
        assert!(!view.action_disabled);
        assert!(view.message.starts_with("Removed github from "), "{}", view.message);
        assert_eq!(view.failed_text, None);

        // While the undo runs, or anything else waits, the button is disabled.
        let undoing = mcp_undo_notice_view("github", "~/.pi/mcp.json", true, false, false, None);
        assert_eq!(undoing.action_key, "mcp.undoing");
        assert!(undoing.action_disabled);
        assert!(mcp_undo_notice_view("github", "~/.pi/mcp.json", false, true, false, None).action_disabled);
        // A removal that cannot be undone shows no button.
        assert!(mcp_undo_notice_view("github", "~/.pi/mcp.json", false, false, true, None).action_hidden);
        // A failed undo says why.
        let failed = mcp_undo_notice_view(
            "github",
            "~/.pi/mcp.json",
            false,
            false,
            false,
            Some(&McpActionFailure { error: "gone".into(), ..McpActionFailure::default() }),
        );
        assert!(failed.failed_text.unwrap().starts_with("Could not undo:"));
        assert_eq!(message("mcp.undoing"), Some("Undoing…"));
    }
}

// ---------------------------------------------------------------------------
// One change's round trip.

/// The key a change reports under while it runs, so the control it came from
/// shows busy and every other control waits.
pub fn mcp_busy_key(action: &str, key: Option<&str>) -> String {
    match (action, key) {
        (action, Some(key)) => format!("{}:{}", action, key),
        (action, None) => action.to_string(),
    }
}

/// The busy keys the panel uses.
pub const BUSY_SWITCH: &str = "switch";
pub const BUSY_IN_PROJECT: &str = "in-project";
pub const BUSY_EXPOSURE: &str = "exposure";
pub const BUSY_REMOVE: &str = "remove";
pub const BUSY_SIGN_OUT: &str = "sign-out";
pub const BUSY_GROUP: &str = "group";
pub const BUSY_ADD: &str = "add";
pub const BUSY_UNDO: &str = "undo";

/// `runAction`'s cwd: the project's own only when the listing covers it — a
/// folder the route refused would refuse the change too.
pub fn mcp_action_write_cwd(loaded: bool, has_project: bool, cwd: Option<&str>) -> Option<String> {
    if loaded && has_project {
        cwd.map(str::to_string)
    } else {
        None
    }
}

/// What a change's answer means for the panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct McpActionOutcome {
    /// The overview is applied (and the selection moved, when the answer names
    /// a server).
    pub apply_overview: bool,
    /// The listing is read again: a refused change reloads it, since the file
    /// may no longer say what the panel showed, and a change that timed out may
    /// still have landed.
    pub refresh: bool,
    /// The failure belongs to this server's row.
    pub row_error: bool,
    /// Focus goes back to the control that was pressed.
    pub focus_back: bool,
    /// The removal worked, so its Undo notice shows.
    pub show_undo: bool,
}

/// `runAction` and the callers around it, per change.
pub fn mcp_action_outcome(ok: bool, action: &str, had_undo: bool) -> McpActionOutcome {
    let focus_on_failure = matches!(action, BUSY_REMOVE | BUSY_UNDO);
    McpActionOutcome {
        apply_overview: ok,
        refresh: !ok,
        row_error: !ok && !matches!(action, BUSY_UNDO | BUSY_ADD | BUSY_GROUP),
        focus_back: !ok || !focus_on_failure,
        show_undo: ok && had_undo && action == BUSY_REMOVE,
    }
}

/// `undoRemoval`'s notice update: only while the notice still shows the token
/// that was undone — a later removal's notice keeps its own state.
pub fn undo_notice_updates(current_token: Option<&str>, undone_token: &str) -> bool {
    current_token == Some(undone_token)
}

/// `signOut`: the route forgot what connections found, so this panel's own test
/// answers go too — or one would read Connected over the untested entry until
/// Settings closed.
pub fn sign_out_clears_test(ok: bool) -> bool {
    ok
}

/// `submitAdd`: edited while the request was out, the answer is about the draft
/// as it was sent, so it is dropped — acting on it would send the new draft
/// with the old answer's names.
pub fn add_answer_applies(draft_unchanged: bool) -> bool {
    draft_unchanged
}

/// `runAction` aborts the previous change before starting this one: a click
/// while something runs is not two changes.
pub fn action_aborts_previous() -> bool {
    true
}

/// A change that was closed meanwhile has nothing left to update.
pub fn action_still_current(is_current_controller: bool) -> bool {
    is_current_controller
}

#[cfg(test)]
mod action_tests {
    use super::*;

    #[test]
    fn the_busy_keys() {
        assert_eq!(mcp_busy_key(BUSY_SWITCH, Some("global:a")), "switch:global:a");
        assert_eq!(mcp_busy_key(BUSY_GROUP, Some("project")), "group:project");
        assert_eq!(mcp_busy_key(BUSY_ADD, None), "add");
        assert_eq!(mcp_busy_key(BUSY_UNDO, None), "undo");
        assert_eq!(mcp_busy_key(BUSY_SIGN_OUT, Some("k")), "sign-out:k");
    }

    #[test]
    fn the_project_only_when_the_listing_covers_it() {
        assert_eq!(mcp_action_write_cwd(true, true, Some("/p")).as_deref(), Some("/p"));
        assert_eq!(mcp_action_write_cwd(true, false, Some("/p")), None);
        assert_eq!(mcp_action_write_cwd(false, true, Some("/p")), None);
        assert_eq!(mcp_action_write_cwd(true, true, None), None);
    }

    #[test]
    fn what_an_answer_changes() {
        // A change that worked: the overview is applied, no reload.
        let ok = mcp_action_outcome(true, BUSY_SWITCH, false);
        assert!(ok.apply_overview && !ok.refresh && !ok.row_error && ok.focus_back);
        // A refusal reloads the listing and shows on the row.
        let refused = mcp_action_outcome(false, BUSY_SWITCH, false);
        assert!(!refused.apply_overview && refused.refresh && refused.row_error);
        // A switch always gets focus back.
        assert!(refused.focus_back);
        // A removal that worked moves focus to Undo, so the button does not take
        // it back; a failed one does.
        let removed = mcp_action_outcome(true, BUSY_REMOVE, true);
        assert!(removed.show_undo && !removed.focus_back);
        assert!(mcp_action_outcome(false, BUSY_REMOVE, false).focus_back);
        assert!(mcp_action_outcome(false, BUSY_UNDO, false).focus_back);
        // A removal with no Undo notice (the route kept nothing) shows none.
        assert!(!mcp_action_outcome(true, BUSY_REMOVE, false).show_undo);
        // The undo's own failure is not a row error.
        assert!(!mcp_action_outcome(false, BUSY_UNDO, false).row_error);
        assert!(mcp_action_outcome(true, BUSY_UNDO, false).apply_overview);
    }

    #[test]
    fn the_smaller_rules() {
        assert!(undo_notice_updates(Some("t1"), "t1"));
        assert!(!undo_notice_updates(Some("t2"), "t1"));
        assert!(!undo_notice_updates(None, "t1"));
        assert!(sign_out_clears_test(true));
        assert!(!sign_out_clears_test(false));
        assert!(add_answer_applies(true));
        assert!(!add_answer_applies(false));
        assert!(action_aborts_previous());
        assert!(action_still_current(true));
        assert!(!action_still_current(false));
    }
}

// ---------------------------------------------------------------------------
// The small rows: field chips, name chips, and the status lines' routing.

/// An env or header entry the panel shows a chip for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpFieldRef {
    /// `env`, `header` or `oauth-client-secret`.
    pub kind: String,
    pub name: Option<String>,
}

/// `mcpFieldLabel` (lib/mcp-server-display.ts): the client secret has no name
/// to show, env and header entries carry theirs with hidden characters
/// revealed. Translated here because this pane is its only caller.
pub fn mcp_field_label(field: &McpFieldRef) -> (String, Option<String>) {
    if field.kind == "oauth-client-secret" {
        return ("mcp.field.oauthClientSecret".to_string(), None);
    }
    let key = if field.kind == "env" { "mcp.field.env" } else { "mcp.field.header" };
    let name = crate::lib::mcp_server_display::reveal_hidden_characters(field.name.as_deref().unwrap_or(""));
    (key.to_string(), Some(name))
}

/// The chip's text: the label's message with the name in it.
pub fn mcp_field_chip_text(field: &McpFieldRef) -> String {
    let (key, name) = mcp_field_label(field);
    let template = message(&key).unwrap_or(&key);
    match name {
        Some(name) => crate::lib::lib_i18n_format::interpolate_message(template, &[("name", &name)]),
        None => template.to_string(),
    }
}

/// The chip's key: kind and name, so two entries of the same name in different
/// kinds do not share a node.
pub fn mcp_field_chip_key(field: &McpFieldRef) -> String {
    format!("{}\0{}", field.kind, field.name.as_deref().unwrap_or(""))
}

/// `McpNameList`: the values stay in the file and never reach the browser, so
/// only the names show — with hidden characters revealed, so a name that only
/// looks like another is told apart.
pub fn mcp_name_chips(names: &[String]) -> Vec<String> {
    names
        .iter()
        .map(|name| crate::lib::mcp_server_display::reveal_hidden_characters(name))
        .collect()
}

/// `McpStatusLines`: a status that came from a session reads as that session
/// (connected, closed, when); a test's result reads as the test (when, how
/// long, what the server said).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpStatusLinesKind {
    Session,
    Test,
}

pub fn mcp_status_lines_kind(origin: &str) -> McpStatusLinesKind {
    if origin == "session" {
        McpStatusLinesKind::Session
    } else {
        McpStatusLinesKind::Test
    }
}

/// The CSS class suffix of a tone (`is-${tone}`).
pub fn mcp_state_tone_suffix(tone: McpStateTone) -> &'static str {
    match tone {
        McpStateTone::On => "on",
        McpStateTone::Off => "off",
        McpStateTone::Warning => "warning",
        McpStateTone::Error => "error",
    }
}

/// `McpStatusStateWord`'s class: `mcp-config-state is-<tone>`.
pub fn mcp_state_word_class(tone: McpStateTone) -> String {
    format!("mcp-config-state is-{}", mcp_state_tone_suffix(tone))
}

#[cfg(test)]
mod chips_tests {
    use super::*;

    #[test]
    fn the_field_chips() {
        let env = McpFieldRef { kind: "env".into(), name: Some("API_KEY".into()) };
        assert_eq!(mcp_field_label(&env), ("mcp.field.env".to_string(), Some("API_KEY".to_string())));
        assert_eq!(mcp_field_chip_text(&env), "env API_KEY");
        let header = McpFieldRef { kind: "header".into(), name: Some("Authorization".into()) };
        assert_eq!(mcp_field_chip_text(&header), "header Authorization");
        // The client secret has no name to show.
        let secret = McpFieldRef { kind: "oauth-client-secret".into(), name: None };
        assert_eq!(mcp_field_label(&secret), ("mcp.field.oauthClientSecret".to_string(), None));
        assert_eq!(mcp_field_chip_text(&secret), "oauth.clientSecret");
        // Two entries of one name in different kinds keep their own nodes.
        assert_ne!(
            mcp_field_chip_key(&env),
            mcp_field_chip_key(&McpFieldRef { kind: "header".into(), name: Some("API_KEY".into()) })
        );
        // A name without one keeps the empty suffix.
        assert_eq!(mcp_field_chip_key(&McpFieldRef { kind: "env".into(), name: None }), "env\0");
    }

    #[test]
    fn the_name_chips_reveal_hidden_characters() {
        let chips = mcp_name_chips(&["PLAIN".to_string(), "HID\u{200b}DEN".to_string()]);
        assert_eq!(chips[0], "PLAIN");
        assert!(chips[1].contains("HID") && chips[1].contains("DEN"));
        assert!(mcp_name_chips(&[]).is_empty());
    }

    #[test]
    fn the_status_lines() {
        assert_eq!(mcp_status_lines_kind("session"), McpStatusLinesKind::Session);
        assert_eq!(mcp_status_lines_kind("test"), McpStatusLinesKind::Test);
        assert_eq!(mcp_status_lines_kind(""), McpStatusLinesKind::Test);
        assert_eq!(mcp_state_word_class(McpStateTone::On), "mcp-config-state is-on");
        assert_eq!(mcp_state_word_class(McpStateTone::Error), "mcp-config-state is-error");
        assert_eq!(mcp_state_tone_suffix(McpStateTone::Off), "off");
        assert_eq!(mcp_state_tone_suffix(McpStateTone::Warning), "warning");
        assert_eq!(mcp_state_tone_suffix(McpStateTone::Error), "error");
    }
}

// ---------------------------------------------------------------------------
// Loading the overview, signing in, and where focus lands.

/// `applyOverview`: a newer overview cancels the read still in flight, the
/// refreshing state ends, and the selection follows the list — the server the
/// answer named, else the one that was selected, else the first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverviewApplied {
    /// The request counter's next value; a read with an older one is dropped.
    pub request_id: u64,
    pub cancel_in_flight: bool,
    pub refreshing: bool,
    /// The project's error survives a reload, so a refused folder keeps its
    /// notice while the rest of the pane is usable.
    pub keeps_project_error: bool,
}

pub fn overview_applied(request_id: u64) -> OverviewApplied {
    OverviewApplied {
        request_id,
        cancel_in_flight: true,
        refreshing: false,
        keeps_project_error: true,
    }
}

/// `startSignIn`'s guard: a flow already starting or running for this server is
/// joined, not started again.
pub fn sign_in_start_allowed(starting: bool, active: bool) -> bool {
    !starting && !active
}

/// A refused start with a reason may mean the listing is out of date, as for a
/// test — but not a timeout, which says nothing of the file.
pub fn sign_in_start_refreshes(ok: bool, has_reason: bool, timed_out: bool) -> bool {
    !ok && has_reason && !timed_out
}

/// `pasteSignIn`: an answer belongs to the flow it was typed for — a newer
/// flow's paste box does not take an older flow's value.
pub fn sign_in_paste_applies(run_flow_id: Option<&str>, flow_id: &str) -> bool {
    run_flow_id == Some(flow_id)
}

/// `focusFallback`: the selected row, else the Add button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusFallback {
    SelectedRow,
    AddButton,
}

pub fn focus_fallback(has_selected_row: bool) -> FocusFallback {
    if has_selected_row {
        FocusFallback::SelectedRow
    } else {
        FocusFallback::AddButton
    }
}

/// The Add pane's trust offer going away unmounts its buttons, so focus would
/// fall to the page behind Settings: it moves to the fallback.
pub fn trust_offer_focus_returns(was_offered: bool, offered_now: bool) -> bool {
    was_offered && !offered_now
}

#[cfg(test)]
mod overview_tests {
    use super::*;

    #[test]
    fn a_new_overview() {
        let applied = overview_applied(4);
        assert_eq!(applied.request_id, 4);
        assert!(applied.cancel_in_flight);
        assert!(!applied.refreshing);
        assert!(applied.keeps_project_error);
    }

    #[test]
    fn starting_a_sign_in() {
        assert!(sign_in_start_allowed(false, false));
        assert!(!sign_in_start_allowed(true, false));
        assert!(!sign_in_start_allowed(false, true));
        // A refusal with a reason reloads the listing; a timeout does not.
        assert!(sign_in_start_refreshes(false, true, false));
        assert!(!sign_in_start_refreshes(false, true, true));
        assert!(!sign_in_start_refreshes(false, false, false));
        assert!(!sign_in_start_refreshes(true, true, false));
    }

    #[test]
    fn a_paste_belongs_to_its_flow() {
        assert!(sign_in_paste_applies(Some("f1"), "f1"));
        assert!(!sign_in_paste_applies(Some("f2"), "f1"));
        assert!(!sign_in_paste_applies(None, "f1"));
        assert_eq!(focus_fallback(true), FocusFallback::SelectedRow);
        assert_eq!(focus_fallback(false), FocusFallback::AddButton);
        assert!(trust_offer_focus_returns(true, false));
        assert!(!trust_offer_focus_returns(false, false));
        assert!(!trust_offer_focus_returns(true, true));
    }
}

// ---------------------------------------------------------------------------
// The tools a test listed.

/// One tool a test reported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpTestTool {
    pub name: String,
    pub description: Option<String>,
    pub read_only: bool,
    pub exposure: McpExposure,
}

/// What the tools list shows, per tool.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpTestToolRow {
    /// The row's key: the position and the name, so two tools of one name (an
    /// upstream bug) still have their own row.
    pub key: String,
    /// The name with hidden characters revealed.
    pub name: String,
    /// `mcp.test.readOnly` when the tool says so.
    pub read_only_tag: bool,
    /// The exposure's short key, only when it differs from the server's — the
    /// server's own exposure is what the detail row already says.
    pub exposure_key: Option<&'static str>,
    /// The description, revealed, shown dim.
    pub description: Option<String>,
}

pub fn mcp_test_tool_rows(tools: &[McpTestTool], server_exposure: Option<McpExposure>) -> Vec<McpTestToolRow> {
    let server_exposure = server_exposure.unwrap_or(McpExposure::Codemode);
    tools
        .iter()
        .enumerate()
        .map(|(index, tool)| McpTestToolRow {
            key: format!("{}\0{}", index, tool.name),
            name: crate::lib::mcp_server_display::reveal_hidden_characters(&tool.name),
            read_only_tag: tool.read_only,
            exposure_key: if tool.exposure != server_exposure {
                Some(mcp_exposure_short_key(tool.exposure))
            } else {
                None
            },
            description: tool
                .description
                .as_ref()
                .map(|description| crate::lib::mcp_server_display::reveal_hidden_characters(description)),
        })
        .collect()
}

/// `notShown`: the tools the answer counted but did not list.
pub fn mcp_test_tools_not_shown(tool_count: usize, listed: usize) -> usize {
    tool_count.saturating_sub(listed)
}

/// "and N more tools" when some were left out.
pub fn mcp_test_more_tools_text(not_shown: usize) -> Option<String> {
    if not_shown == 0 {
        return None;
    }
    match message("mcp.test.moreTools") {
        Some(template) => Some(crate::lib::lib_i18n_format::interpolate_message(
            template,
            &[("count", &not_shown.to_string())],
        )),
        None => None,
    }
}

#[cfg(test)]
mod test_tools_tests {
    use super::*;

    #[test]
    fn the_tool_rows() {
        let tools = vec![
            McpTestTool { name: "read_file".into(), description: Some("Read a file".into()), read_only: true, exposure: McpExposure::Direct },
            McpTestTool { name: "write".into(), description: None, read_only: false, exposure: McpExposure::Codemode },
        ];
        let rows = mcp_test_tool_rows(&tools, Some(McpExposure::Codemode));
        // The direct tool's exposure differs from the server's, so it is tagged;
        // the codemode one is not.
        assert_eq!(rows[0].exposure_key, Some(mcp_exposure_short_key(McpExposure::Direct)));
        assert_eq!(rows[1].exposure_key, None);
        assert!(rows[0].read_only_tag);
        assert!(!rows[1].read_only_tag);
        assert_eq!(rows[0].description.as_deref(), Some("Read a file"));
        assert_eq!(rows[1].description, None);
        assert_eq!(rows[0].key, "0\0read_file");
        assert_eq!(rows[1].key, "1\0write");

        // No exposure on the server reads as codemode.
        let defaulted = mcp_test_tool_rows(&tools[1..], None);
        assert_eq!(defaulted[0].exposure_key, None);
        let direct = mcp_test_tool_rows(&tools[..1], None);
        assert!(direct[0].exposure_key.is_some());
    }

    #[test]
    fn the_tools_left_out() {
        assert_eq!(mcp_test_tools_not_shown(12, 5), 7);
        assert_eq!(mcp_test_tools_not_shown(5, 5), 0);
        // A count below the list is not a negative.
        assert_eq!(mcp_test_tools_not_shown(2, 5), 0);
        assert_eq!(mcp_test_more_tools_text(0), None);
        assert_eq!(mcp_test_more_tools_text(3).as_deref(), Some("3 more not shown."));
    }
}

// ---------------------------------------------------------------------------
// A group's switch and the Code mode writes.

/// `switchGroup` before the request: the entries not already as asked and able
/// to change, and the heading's status — shown at once when the switch keeps
/// something off, so the user sees why those stay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupSwitchPlan {
    pub targets: Vec<(McpScope, String)>,
    pub kept_off: usize,
    pub busy_key: String,
    /// `null` unless something is kept off.
    pub status: Option<McpGroupStatus>,
}

pub fn group_switch_plan(scope: McpScope, servers: &[McpServerInfo], enabled: bool) -> GroupSwitchPlan {
    let targets = mcp_group_switch_targets(servers, enabled);
    let plan = GroupSwitchPlan {
        targets: targets
            .targets
            .iter()
            .map(|server| (server.scope.unwrap_or(scope), server.name.clone()))
            .collect(),
        kept_off: targets.kept_off,
        busy_key: mcp_busy_key(BUSY_GROUP, Some(scope.as_str())),
        status: None,
    };
    let mut plan = plan;
    if plan.kept_off > 0 {
        plan.status = Some(McpGroupStatus {
            scope,
            kept_off: plan.kept_off,
            failures: Vec::new(),
            total: 0,
            error: None,
        });
    }
    plan
}

/// After the answer: the whole request's failure, or the entries it refused —
/// the status stays only while something was kept off or refused.
pub fn group_switch_status(
    scope: McpScope,
    kept_off: usize,
    asked: usize,
    ok: bool,
    error: Option<McpActionFailure>,
    results: &[(String, Option<String>, Option<String>)],
) -> Option<McpGroupStatus> {
    if !ok {
        return Some(McpGroupStatus {
            scope,
            kept_off,
            failures: Vec::new(),
            total: asked,
            error,
        });
    }
    let failures: Vec<(String, McpActionFailure)> = results
        .iter()
        .filter(|(_, _, reason)| reason.is_some())
        .map(|(name, error, reason)| {
            (
                name.clone(),
                McpActionFailure {
                    error: error.clone().unwrap_or_default(),
                    reason: reason.clone(),
                    ..McpActionFailure::default()
                },
            )
        })
        .collect();
    if failures.is_empty() && kept_off == 0 {
        return None;
    }
    Some(McpGroupStatus { scope, kept_off, failures, total: results.len(), error: None })
}

/// A group switch always gives focus back to the control that was pressed.
pub fn group_switch_returns_focus() -> bool {
    true
}

/// Which Code mode write is running — the choice, the mode and the budget share
/// one save state, so each waits for the others.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodemodeSaveTarget {
    Preference,
    Mode,
    InlineBudget,
}

impl CodemodeSaveTarget {
    pub fn as_str(self) -> &'static str {
        match self {
            CodemodeSaveTarget::Preference => "preference",
            CodemodeSaveTarget::Mode => "mode",
            CodemodeSaveTarget::InlineBudget => "inlineBudget",
        }
    }
}

/// A save started: the pane shows it saving, with nothing to report yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CodemodeSaving {
    pub saving: bool,
    pub target: CodemodeSaveTarget,
}

pub fn codemode_saving(target: CodemodeSaveTarget) -> CodemodeSaving {
    CodemodeSaving { saving: true, target }
}

/// `saveCodemode*` after the answer: the pane's state, whether the loaded data
/// takes the answer, and that the file is read back — a save that timed out may
/// still land, and one refused because the file no longer parses should show
/// that file's error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodemodeSaveDone {
    pub saving: bool,
    pub error: Option<McpActionFailure>,
    pub target: CodemodeSaveTarget,
    pub apply_answer: bool,
    pub refresh: bool,
}

pub fn codemode_save_done(target: CodemodeSaveTarget, ok: bool, error: Option<McpActionFailure>, still_current: bool) -> Option<CodemodeSaveDone> {
    if !still_current {
        return None;
    }
    Some(CodemodeSaveDone {
        saving: false,
        error: if ok { None } else { error },
        target,
        apply_answer: ok,
        refresh: true,
    })
}

#[cfg(test)]
mod group_switch_tests {
    use super::*;

    fn server(name: &str, enabled: bool, web_password: Option<&str>) -> McpServerInfo {
        McpServerInfo {
            scope: Some(McpScope::Global),
            name: name.into(),
            enabled,
            web_password_field: web_password.map(str::to_string),
            ..McpServerInfo::default()
        }
    }

    #[test]
    fn a_group_switch() {
        let servers = vec![server("on", true, None), server("off", false, None), server("pw", false, Some("env:PI_WEB_PASSWORD"))];
        // Turning the group on: the off ones are asked for, the password entry is
        // kept off and said so at once.
        let plan = group_switch_plan(McpScope::Global, &servers, true);
        assert_eq!(plan.targets, vec![(McpScope::Global, "off".to_string())]);
        assert_eq!(plan.kept_off, 1);
        assert_eq!(plan.busy_key, "group:global");
        assert!(plan.status.is_some());
        assert_eq!(plan.status.as_ref().unwrap().kept_off, 1);

        // Turning it off: the on one is asked for, nothing kept off, no status.
        let off = group_switch_plan(McpScope::Global, &servers, false);
        assert_eq!(off.targets, vec![(McpScope::Global, "on".to_string())]);
        assert_eq!(off.kept_off, 0);
        assert_eq!(off.status, None);
    }

    #[test]
    fn what_the_group_switch_answered() {
        let failure = McpActionFailure { error: "boom".into(), ..McpActionFailure::default() };
        // The whole request failed: the status names it.
        let failed = group_switch_status(McpScope::Global, 0, 2, false, Some(failure.clone()), &[]).unwrap();
        assert_eq!(failed.total, 2);
        assert_eq!(failed.error, Some(failure));

        // Everything worked and nothing was kept off: no status at all.
        assert_eq!(
            group_switch_status(McpScope::Global, 0, 2, true, None, &[("a".into(), None, None), ("b".into(), None, None)]),
            None
        );

        // One refused: the status lists it out of the answered count.
        let refused = group_switch_status(
            McpScope::Global,
            0,
            2,
            true,
            None,
            &[("a".into(), None, None), ("b".into(), Some("no".into()), Some("forbidden".into()))],
        )
        .unwrap();
        assert_eq!(refused.failures.len(), 1);
        assert_eq!(refused.failures[0].0, "b");
        assert_eq!(refused.failures[0].1.reason.as_deref(), Some("forbidden"));
        assert_eq!(refused.total, 2);

        // Nothing refused but something kept off: the note still shows.
        assert!(group_switch_status(McpScope::Global, 1, 1, true, None, &[]).is_some());
        assert!(group_switch_returns_focus());
    }

    #[test]
    fn the_code_mode_saves() {
        assert_eq!(CodemodeSaveTarget::Preference.as_str(), "preference");
        assert_eq!(CodemodeSaveTarget::Mode.as_str(), "mode");
        assert_eq!(CodemodeSaveTarget::InlineBudget.as_str(), "inlineBudget");
        assert_eq!(codemode_saving(CodemodeSaveTarget::Mode), CodemodeSaving { saving: true, target: CodemodeSaveTarget::Mode });

        // A save closed meanwhile leaves nothing to update.
        assert_eq!(codemode_save_done(CodemodeSaveTarget::Mode, true, None, false), None);
        let ok = codemode_save_done(CodemodeSaveTarget::Mode, true, None, true).unwrap();
        assert!(!ok.saving && ok.error.is_none() && ok.apply_answer && ok.refresh);
        let refused = codemode_save_done(
            CodemodeSaveTarget::InlineBudget,
            false,
            Some(McpActionFailure { error: "bad".into(), ..McpActionFailure::default() }),
            true,
        )
        .unwrap();
        assert!(!refused.apply_answer && refused.refresh && refused.error.is_some());
    }
}

// ---------------------------------------------------------------------------
// One test.

/// `testServer`: one test per server at a time — a second click on a running
/// test does nothing.
pub fn test_server_allowed(already_running: bool) -> bool {
    !already_running
}

/// The test as it starts: running from now, with the previous answer's error,
/// queue timeout and config key dropped (they belonged to the old run).
#[derive(Debug, Clone, PartialEq)]
pub struct TestStarted {
    pub running: bool,
    pub started_at: f64,
    pub error: Option<String>,
    pub queue_timed_out: Option<bool>,
    pub config_key: Option<String>,
}

pub fn test_started(now_ms: f64) -> TestStarted {
    TestStarted { running: true, started_at: now_ms, error: None, queue_timed_out: None, config_key: None }
}

/// The test's request identity: an answer for a request that is no longer the
/// one this panel is waiting for is dropped — the panel closed, or the test was
/// let go.
pub fn test_answer_current(request_is_current: bool) -> bool {
    request_is_current
}

/// The test's cwd, as for a change: the project only when the listing covers
/// it. A global stdio server runs there, else in the home folder.
pub fn test_write_cwd(loaded: bool, has_project: bool, cwd: Option<&str>) -> Option<String> {
    mcp_action_write_cwd(loaded, has_project, cwd)
}

/// After the answer: the run is recorded, and the listing is read again only
/// when the answer outdates it (a result for an entry that has since changed).
pub fn test_answer_refreshes(outdated: bool) -> bool {
    outdated
}

/// Tests are never aborted when the panel closes: the route stops a test nobody
/// waits for and records nothing, while one left running records its result for
/// the next time Settings opens.
pub fn test_is_never_aborted() -> bool {
    true
}

/// Sign-ins are let go when the panel closes — they go on on the server, and
/// Sign in joins one again.
pub fn sign_ins_are_let_go() -> bool {
    true
}

#[cfg(test)]
mod test_run_tests {
    use super::*;

    #[test]
    fn starting_a_test() {
        assert!(test_server_allowed(false));
        assert!(!test_server_allowed(true));
        let started = test_started(1_000.0);
        assert!(started.running);
        assert_eq!(started.started_at, 1_000.0);
        // The previous run's leftovers are gone.
        assert!(started.error.is_none() && started.queue_timed_out.is_none() && started.config_key.is_none());
    }

    #[test]
    fn the_test_round_trip() {
        assert!(test_answer_current(true));
        assert!(!test_answer_current(false));
        // The cwd follows the change's rule.
        assert_eq!(test_write_cwd(true, true, Some("/p")).as_deref(), Some("/p"));
        assert_eq!(test_write_cwd(true, false, Some("/p")), None);
        assert_eq!(test_write_cwd(false, true, Some("/p")), None);
        assert!(test_answer_refreshes(true));
        assert!(!test_answer_refreshes(false));
        assert!(test_is_never_aborted());
        assert!(sign_ins_are_let_go());
    }
}

// ---------------------------------------------------------------------------
// What a status says, line by line.

/// The last test's status, as the lines under the entry show it.
#[derive(Debug, Clone, PartialEq)]
pub struct McpTestStatusInput<'a> {
    pub state: McpTestState,
    /// The test timed out (the run knows; the recorded status does not).
    pub timed_out: bool,
    pub tested_at: f64,
    pub tool_count: usize,
    pub duration_ms: f64,
    pub error: Option<&'a str>,
    pub stderr: Option<&'a str>,
    /// `name`, its `title` if it has one, and its `version`.
    pub server_info: Option<(&'a str, Option<&'a str>, Option<&'a str>)>,
    pub resources: bool,
    /// The folder a stdio server ran in, and the entry's own `cwd` as written.
    pub cwd: Option<&'a str>,
    pub entry_cwd: Option<&'a str>,
    pub queued_ms: Option<f64>,
}

/// `mcpTestStatusLines`: the state word and its sentence, then the error and
/// the stderr, then what the server said about itself, its resources, the folder
/// it ran in (unless the Working directory row names that very folder), and how
/// long it waited behind another test of a shell-command server.
pub fn mcp_test_status_lines(
    input: &McpTestStatusInput,
    show_state: bool,
    format_time: impl Fn(f64) -> String,
) -> Vec<McpStatusLine> {
    let mut lines = Vec::new();
    let summary_key = mcp_test_summary_key(input.state, input.timed_out, false);
    let summary = interpolate_message(
        message(summary_key).unwrap_or(summary_key),
        &[
            ("count", &input.tool_count.to_string()),
            ("seconds", &mcp_seconds(input.duration_ms)),
            ("time", &format_time(input.tested_at)),
        ],
    );
    let text = if show_state {
        let view = mcp_test_state_view(input.state, input.timed_out);
        let word = mcp_state_word(view.key, view.tone);
        format!("{} {}", word.text, summary)
    } else {
        summary
    };
    lines.push(McpStatusLine { class: "mcp-config-line", chip: None, block: None, text });
    lines.extend(mcp_status_output(input.error, input.stderr));
    if let Some((name, title, version)) = input.server_info {
        let name = reveal_hidden_characters(title.filter(|title| !title.is_empty()).unwrap_or(name));
        let version = reveal_hidden_characters(version.unwrap_or(""));
        let key = "mcp.test.serverInfo";
        lines.push(McpStatusLine {
            class: "mcp-config-line is-dim",
            chip: None,
            block: None,
            text: interpolate_message(
                message(key).unwrap_or(key),
                &[("name", &name), ("version", &version)],
            ),
        });
    }
    if input.resources {
        let key = "mcp.test.resources";
        lines.push(McpStatusLine {
            class: "mcp-config-line is-dim",
            chip: None,
            block: None,
            text: message(key).unwrap_or(key).to_string(),
        });
    }
    // A global stdio server runs in each session's own folder, so its own line
    // only says something when the entry's `cwd` is not that folder.
    if let Some(cwd) = input.cwd {
        if Some(cwd) != input.entry_cwd {
            let key = "mcp.test.ranIn";
            lines.push(McpStatusLine {
                class: "mcp-config-line is-dim",
                chip: None,
                block: None,
                text: interpolate_message(message(key).unwrap_or(key), &[("path", &display_mcp_path(cwd))]),
            });
        }
    }
    if let Some(queued_ms) = input.queued_ms {
        if queued_ms >= MCP_QUEUED_NOTICE_MS {
            let key = "mcp.test.queued";
            lines.push(McpStatusLine {
                class: "mcp-config-line is-dim",
                chip: None,
                block: None,
                text: interpolate_message(message(key).unwrap_or(key), &[("seconds", &mcp_seconds(queued_ms))]),
            });
        }
    }
    lines
}

/// A wait this long behind another test is worth a line.
pub const MCP_QUEUED_NOTICE_MS: f64 = 500.0;

/// What a session last saw of an entry.
#[derive(Debug, Clone, PartialEq)]
pub struct McpSessionStatusInput<'a> {
    pub state: McpSessionState,
    pub updated_at: f64,
    pub closed_at: Option<f64>,
    pub cwd: &'a str,
    pub error: Option<&'a str>,
    pub stderr: Option<&'a str>,
    /// The folder of the entry that registered the name first.
    pub conflict: Option<&'a str>,
}

/// `mcpSessionStatusLines`: the state and its sentence — the folder of the
/// session that reported it, when, and when it closed it if it has — then the
/// name's other owner, then the error and stderr.
pub fn mcp_session_status_lines(
    input: &McpSessionStatusInput,
    show_state: bool,
    format_time: impl Fn(f64) -> String,
) -> Vec<McpStatusLine> {
    let key = mcp_session_summary_key(input.state, input.closed_at);
    let mut params: Vec<(&str, String)> = vec![
        ("path", display_mcp_path(input.cwd)),
        ("time", format_time(input.updated_at)),
    ];
    if let Some(closed_at) = input.closed_at {
        params.push(("closedTime", format_time(closed_at)));
    }
    let borrowed: Vec<(&str, &str)> = params.iter().map(|(key, value)| (*key, value.as_str())).collect();
    let summary = interpolate_message(message(key).unwrap_or(key), &borrowed);
    let text = if show_state {
        let view = mcp_session_state_view(input.state, input.closed_at);
        let word = mcp_state_word(view.key, view.tone);
        format!("{} {}", word.text, summary)
    } else {
        summary
    };
    let mut lines = vec![McpStatusLine { class: "mcp-config-line", chip: None, block: None, text }];
    if let Some(conflict) = input.conflict {
        let key = "mcp.session.conflictOwner";
        lines.push(McpStatusLine {
            class: "mcp-config-line is-error",
            chip: Some(display_mcp_path(conflict)),
            block: None,
            text: message(key).unwrap_or(key).to_string(),
        });
    }
    lines.extend(mcp_status_output(input.error, input.stderr));
    lines
}

#[cfg(test)]
mod status_lines_tests {
    use super::*;

    fn time(at: f64) -> String {
        format!("{}:00", at as i64)
    }

    #[test]
    fn a_connected_test() {
        let input = McpTestStatusInput {
            state: McpTestState::Connected,
            timed_out: false,
            tested_at: 1.0,
            tool_count: 3,
            duration_ms: 1_500.0,
            error: None,
            stderr: None,
            server_info: None,
            resources: false,
            cwd: None,
            entry_cwd: None,
            queued_ms: None,
        };
        let lines = mcp_test_status_lines(&input, false, time);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].text, "3 tool(s) listed in 1.5 s, tested at 1:00.");
        // With the state word, it comes first.
        let shown = mcp_test_status_lines(&input, true, time);
        assert!(shown[0].text.starts_with("Connected 3 tool(s)"));
    }

    #[test]
    fn the_extra_lines() {
        let input = McpTestStatusInput {
            state: McpTestState::Connected,
            timed_out: false,
            tested_at: 1.0,
            tool_count: 0,
            duration_ms: 500.0,
            error: Some("boom"),
            stderr: Some("stack"),
            server_info: Some(("fs", Some("Files"), Some("1.2"))),
            resources: true,
            cwd: Some("/work"),
            entry_cwd: Some("/other"),
            queued_ms: Some(1_200.0),
        };
        let lines = mcp_test_status_lines(&input, false, time);
        let texts: Vec<&str> = lines.iter().map(|line| line.text.as_str()).collect();
        assert!(texts.iter().any(|text| *text == "Server: Files 1.2"));
        assert!(texts.iter().any(|text| *text == "Offers resources."));
        assert!(texts.iter().any(|text| text.starts_with("Ran in ")));
        assert!(texts.iter().any(|text| text.starts_with("Waited 1.2 s")));
        // The error and the stderr come before the server's own words.
        let error_at = texts.iter().position(|text| text.contains("boom")).unwrap();
        let info_at = texts.iter().position(|text| *text == "Server: Files 1.2").unwrap();
        assert!(error_at < info_at);
        assert!(lines.iter().any(|line| line.block.as_deref() == Some("stack")));
    }

    #[test]
    fn the_folder_line_is_left_out_for_the_entrys_own() {
        let input = McpTestStatusInput {
            state: McpTestState::Failed,
            timed_out: false,
            tested_at: 1.0,
            tool_count: 0,
            duration_ms: 0.0,
            error: None,
            stderr: None,
            server_info: None,
            resources: false,
            cwd: Some("/work"),
            entry_cwd: Some("/work"),
            queued_ms: None,
        };
        assert_eq!(mcp_test_status_lines(&input, false, time).len(), 1);
        // A wait under half a second is not worth a line.
        let quick = McpTestStatusInput { queued_ms: Some(499.0), ..input.clone() };
        assert_eq!(mcp_test_status_lines(&quick, false, time).len(), 1);
        // An entry without a cwd always shows the folder it ran in.
        let no_entry = McpTestStatusInput { entry_cwd: None, ..input };
        assert_eq!(mcp_test_status_lines(&no_entry, false, time).len(), 2);
    }

    #[test]
    fn a_session() {
        let input = McpSessionStatusInput {
            state: McpSessionState::Connected,
            updated_at: 1.0,
            closed_at: None,
            cwd: "/work",
            error: None,
            stderr: None,
            conflict: None,
        };
        let lines = mcp_session_status_lines(&input, false, time);
        assert_eq!(lines.len(), 1);
        assert!(lines[0].text.contains("/work"));
        assert!(lines[0].text.contains("1:00"));

        // A closed connection says when.
        let closed = McpSessionStatusInput { closed_at: Some(2.0), ..input.clone() };
        let text = &mcp_session_status_lines(&closed, false, time)[0].text;
        assert!(text.contains("2:00"));

        // The name's other owner is a chip on an error line.
        let conflict = McpSessionStatusInput { state: McpSessionState::Conflict, conflict: Some("/elsewhere"), ..input };
        let lines = mcp_session_status_lines(&conflict, true, time);
        assert_eq!(lines[1].class, "mcp-config-line is-error");
        assert!(lines[1].chip.is_some());
        assert!(lines[0].text.starts_with("Name taken "));
    }
}

// ---------------------------------------------------------------------------
// What an Add's answer does to the pane.

/// `submitAdd` on a refusal: the failure shows only when the draft has not been
/// edited since it was sent — a refusal of the old draft says nothing of the
/// new one, and acting on it (the host-variable confirmation, Use <name>) would
/// send the new draft with the old answer's names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddRefusal {
    pub show_failure: bool,
    /// A folder whose trust changed under the step: the page shows its trust as
    /// it is now.
    pub trust_changed: Option<(bool, bool)>,
    pub focus_back: bool,
}

pub fn add_refusal(edited: bool, trust: Option<(bool, bool)>, has_cwd: bool) -> AddRefusal {
    AddRefusal {
        show_failure: !edited,
        trust_changed: if has_cwd { trust } else { None },
        focus_back: true,
    }
}

/// `submitAdd` on success: the pane's own Add step is done, the draft is
/// cleared only if it was not edited since (what was typed is kept for the next
/// Add), and focus goes to the new server's row — the pane went with its button
/// and its box.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddAccepted {
    pub adding: bool,
    pub reset_draft: bool,
    pub focus_selected_row: bool,
    /// The server written, with its key, and the folder trusted with it.
    pub added: Option<String>,
    pub trusted_folder: Option<String>,
    pub trust_changed: Option<(bool, bool)>,
    /// The listed entry to test once, as the ADR has it — only when the entry
    /// does not block a test.
    pub test_key: Option<String>,
}

pub fn add_accepted(
    edited: bool,
    added_key: Option<&str>,
    trusted_folder: Option<&str>,
    trust: Option<(bool, bool)>,
    has_cwd: bool,
    test_blocked: bool,
) -> AddAccepted {
    let added = added_key.map(str::to_string);
    AddAccepted {
        adding: false,
        reset_draft: !edited,
        focus_selected_row: true,
        trusted_folder: if added.is_some() && has_cwd { trusted_folder.map(str::to_string) } else { None },
        trust_changed: if added.is_some() && has_cwd { trust } else { None },
        test_key: match (&added, test_blocked) {
            (Some(key), false) => Some(key.clone()),
            _ => None,
        },
        added,
    }
}

/// An Add is busy under this key, so its button shows it and every other
/// control waits.
pub fn add_busy_key() -> String {
    mcp_busy_key(BUSY_ADD, None)
}

/// The Undo notice's timer: when it expires, the notice goes — but only if it is
/// still the one that was offered (a later removal's notice keeps its own).
pub fn undo_notice_expired(current_token: Option<&str>, expired_token: &str) -> bool {
    current_token == Some(expired_token)
}

#[cfg(test)]
mod add_answer_tests {
    use super::*;

    #[test]
    fn a_refused_add() {
        let refused = add_refusal(false, Some((false, true)), true);
        assert!(refused.show_failure);
        assert_eq!(refused.trust_changed, Some((false, true)));
        assert!(refused.focus_back);

        // Edited since: the failure is about the old draft, so it does not show;
        // the folder's trust still updates.
        let edited = add_refusal(true, Some((true, false)), true);
        assert!(!edited.show_failure);
        assert_eq!(edited.trust_changed, Some((true, false)));

        // No folder: no trust to report.
        assert_eq!(add_refusal(false, Some((true, false)), false).trust_changed, None);
    }

    #[test]
    fn an_accepted_add() {
        let added = add_accepted(false, Some("global:fs"), Some("/p"), Some((true, true)), true, false);
        assert!(!added.adding);
        assert!(added.reset_draft && added.focus_selected_row);
        assert_eq!(added.added.as_deref(), Some("global:fs"));
        assert_eq!(added.trusted_folder.as_deref(), Some("/p"));
        assert_eq!(added.trust_changed, Some((true, true)));
        // The server is tested once.
        assert_eq!(added.test_key.as_deref(), Some("global:fs"));

        // Edited since: the draft stays for the next Add.
        assert!(!add_accepted(true, Some("global:fs"), None, None, true, false).reset_draft);

        // Nothing written: no notice, no test, no trust.
        let nothing = add_accepted(false, None, Some("/p"), Some((true, true)), true, false);
        assert!(nothing.added.is_none() && nothing.test_key.is_none() && nothing.trust_changed.is_none());
        assert!(nothing.trusted_folder.is_none());

        // A test the route would refuse is not started.
        assert!(add_accepted(false, Some("k"), None, None, true, true).test_key.is_none());
        assert_eq!(add_busy_key(), "add");
    }

    #[test]
    fn the_undo_notice_timer() {
        assert!(undo_notice_expired(Some("t1"), "t1"));
        assert!(!undo_notice_expired(Some("t2"), "t1"));
        assert!(!undo_notice_expired(None, "t1"));
    }
}

// ---------------------------------------------------------------------------
// The Test button and a sign-in's cancel.

/// `McpTestButton`'s label and whether it takes a click: while its test runs it
/// says so and waits, and a test the route would refuse stays disabled with the
/// reason named by the Status row's line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestButtonView {
    pub label_key: &'static str,
    pub disabled: bool,
    pub busy: bool,
    /// The id of the line that says why Test cannot be used.
    pub described_by: Option<String>,
}

pub fn test_button_view(running: bool, has_block: bool, described_by: Option<&str>) -> TestButtonView {
    TestButtonView {
        label_key: if running { "mcp.test.testing" } else { "mcp.test.button" },
        disabled: running || has_block,
        busy: running,
        described_by: if has_block { described_by.map(str::to_string) } else { None },
    }
}

/// The button is disabled while its test runs, which drops focus to the page
/// behind Settings; it gets it back once the answer is in, and only from there.
pub fn test_button_focus_returns(was_running: bool, running: bool, focus_is_on_page: bool) -> bool {
    was_running && !running && focus_is_on_page
}

/// `cancelSignIn`: the cancel shows only on the flow it was asked for — a newer
/// flow's Cancel button does not take an older flow's answer.
pub fn sign_in_cancel_applies(run_flow_id: Option<&str>, flow_id: &str) -> bool {
    run_flow_id == Some(flow_id)
}

/// A cancel's answer is dropped when the run it belongs to is gone, or when the
/// answer leaves the run exactly as it was.
pub fn sign_in_cancel_keeps_run(next_is_some: bool, next_same_as_run: bool) -> bool {
    next_is_some && !next_same_as_run
}

/// The panel asks where a sign-in stands about once a second while one runs:
/// the flow moves on by itself when the browser reaches the loopback listener,
/// and a round ends with a new round number, which schedules the next.
pub fn sign_in_poll_interval_ms() -> u64 {
    crate::components::mcp_sign_in_helpers::MCP_SIGN_IN_POLL_MS
}

#[cfg(test)]
mod test_button_tests {
    use super::*;

    #[test]
    fn the_test_button() {
        let idle = test_button_view(false, false, None);
        assert_eq!(idle.label_key, "mcp.test.button");
        assert!(!idle.disabled && !idle.busy && idle.described_by.is_none());
        let running = test_button_view(true, false, None);
        assert_eq!(running.label_key, "mcp.test.testing");
        assert!(running.disabled && running.busy);
        // A refusal disables it and points at the line that says why.
        let blocked = test_button_view(false, true, Some("status-reason"));
        assert!(blocked.disabled && !blocked.busy);
        assert_eq!(blocked.described_by.as_deref(), Some("status-reason"));

        // Focus comes back only as the test ends and only from the page.
        assert!(test_button_focus_returns(true, false, true));
        assert!(!test_button_focus_returns(true, false, false));
        assert!(!test_button_focus_returns(false, false, true));
        assert!(!test_button_focus_returns(true, true, true));
    }

    #[test]
    fn cancelling_a_sign_in() {
        assert!(sign_in_cancel_applies(Some("f1"), "f1"));
        assert!(!sign_in_cancel_applies(Some("f2"), "f1"));
        assert!(!sign_in_cancel_applies(None, "f1"));
        assert!(sign_in_cancel_keeps_run(true, false));
        assert!(!sign_in_cancel_keeps_run(true, true));
        assert!(!sign_in_cancel_keeps_run(false, false));
        assert_eq!(sign_in_poll_interval_ms(), 1_000);
    }
}
