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
//! to, and the status lines' words and thresholds.

use crate::lib::display_path::display_path_within;
use crate::lib::lib_i18n_format::interpolate_message;
use crate::lib::lib_i18n_messages_en::message;
use crate::lib::mcp_server_display::reveal_hidden_characters;

use super::mcp_config_helpers::{
    mcp_codemode_state_key, mcp_codemode_tone, mcp_group_counts, mcp_row_state_label_key, mcp_row_state_tone,
    mcp_seconds, mcp_server_groups, mcp_server_key, mcp_test_refusal_key, mcp_test_state_view, mcp_test_summary_key,
    mcp_write_block, mcp_writes_off, pick_mcp_selection, CodemodeMode, McpActionFailure, McpAvailability, McpCodemodeInfo,
    McpLoadFailure, McpNoticeText, McpProjectInfo, McpScope, McpServerInfo, McpServerRowState, McpStateTone, McpTestBlock,
    McpTestState, McpWriteBlock,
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
