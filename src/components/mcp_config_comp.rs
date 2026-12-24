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
        let codemode = McpCodemodeInfo::default();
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
