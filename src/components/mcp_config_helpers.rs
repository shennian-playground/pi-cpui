//! Translated from pi-web components/mcp-config-helpers.ts.
//!
//! Pure helpers for Settings › MCP: what each row shows, how the groups are
//! built, and how the overview is loaded. Every state here is derived from the
//! files `GET /api/mcp` read, refined by a server's last known status.
//!
//! TODO(untranslated): the `fetch` round trips themselves (`requestMcpJson`,
//! `withinDeadline`, `postMcpAction`, `postMcpTest`) — there is no promise
//! runtime here; their decisions (acceptance, refusal, deadline outcome, the
//! `cwd` the body carries) are translated. Locale-dependent text
//! (`toLocaleTimeString`) is formatted in UTC.

use crate::lib::lib_i18n_messages_en::message;

/// The sidebar selection of the Code mode row; a server's key always holds a NUL.
pub const MCP_CODEMODE_SELECTION: &str = "codemode";
/// How long a load may take, both requests included.
pub const MCP_OVERVIEW_TIMEOUT_MS: u64 = 15_000;
/// How long a change may take.
pub const MCP_ACTION_TIMEOUT_MS: u64 = 15_000;
/// How long a Code mode save may take.
pub const MCP_CODEMODE_SAVE_TIMEOUT_MS: u64 = 15_000;
/// How long the panel waits for a test.
pub const MCP_TEST_TIMEOUT_MS: u64 = 60_000;
/// What a test does, by how the server is reached; a shell-command server adds
/// `MCP_TEST_SERIAL_KEY`.
pub const MCP_TEST_SERIAL_KEY: &str = "mcp.test.serial";

/// `mcpServerKey`: scope, a NUL, then the name.
pub fn mcp_server_key(scope: McpScope, name: &str) -> String {
    format!("{}\u{0}{}", scope.as_str(), name)
}

/// `McpScope`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum McpScope {
    Project,
    Global,
}

impl McpScope {
    pub fn as_str(self) -> &'static str {
        match self {
            McpScope::Project => "project",
            McpScope::Global => "global",
        }
    }

    pub fn from_str(value: &str) -> Option<McpScope> {
        match value {
            "project" => Some(McpScope::Project),
            "global" => Some(McpScope::Global),
            _ => None,
        }
    }
}

/// What a row says about an entry, most important first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpServerRowState {
    Invalid,
    WebPassword,
    Disabled,
    NotTrusted,
    Replaced,
    Overridden,
    McpOff,
    Connected,
    NeedsAuth,
    Failed,
    Connecting,
    Disconnected,
    Conflict,
    On,
}

/// `MCP_SERVER_ROW_STATES`, in source order.
pub const MCP_SERVER_ROW_STATES: [McpServerRowState; 14] = [
    McpServerRowState::Invalid,
    McpServerRowState::WebPassword,
    McpServerRowState::Disabled,
    McpServerRowState::NotTrusted,
    McpServerRowState::Replaced,
    McpServerRowState::Overridden,
    McpServerRowState::McpOff,
    McpServerRowState::Connected,
    McpServerRowState::NeedsAuth,
    McpServerRowState::Failed,
    McpServerRowState::Connecting,
    McpServerRowState::Disconnected,
    McpServerRowState::Conflict,
    McpServerRowState::On,
];

impl McpServerRowState {
    pub fn as_str(self) -> &'static str {
        match self {
            McpServerRowState::Invalid => "invalid",
            McpServerRowState::WebPassword => "web-password",
            McpServerRowState::Disabled => "disabled",
            McpServerRowState::NotTrusted => "not-trusted",
            McpServerRowState::Replaced => "replaced",
            McpServerRowState::Overridden => "overridden",
            McpServerRowState::McpOff => "mcp-off",
            McpServerRowState::Connected => "connected",
            McpServerRowState::NeedsAuth => "needs-auth",
            McpServerRowState::Failed => "failed",
            McpServerRowState::Connecting => "connecting",
            McpServerRowState::Disconnected => "disconnected",
            McpServerRowState::Conflict => "conflict",
            McpServerRowState::On => "on",
        }
    }
}

/// `McpStateTone`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpStateTone {
    On,
    Off,
    Warning,
    Error,
}

impl McpStateTone {
    pub fn as_str(self) -> &'static str {
        match self {
            McpStateTone::On => "on",
            McpStateTone::Off => "off",
            McpStateTone::Warning => "warning",
            McpStateTone::Error => "error",
        }
    }
}

/// A test's result states.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpTestState {
    Connected,
    NeedsAuth,
    Failed,
}

impl McpTestState {
    pub fn as_str(self) -> &'static str {
        match self {
            McpTestState::Connected => "connected",
            McpTestState::NeedsAuth => "needs-auth",
            McpTestState::Failed => "failed",
        }
    }

    /// The row state it maps to.
    pub fn row_state(self) -> McpServerRowState {
        match self {
            McpTestState::Connected => McpServerRowState::Connected,
            McpTestState::NeedsAuth => McpServerRowState::NeedsAuth,
            McpTestState::Failed => McpServerRowState::Failed,
        }
    }
}

/// The states an open session reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpSessionState {
    Connecting,
    Connected,
    NeedsAuth,
    Failed,
    Disconnected,
    Conflict,
    NotTrusted,
}

impl McpSessionState {
    pub fn as_str(self) -> &'static str {
        match self {
            McpSessionState::Connecting => "connecting",
            McpSessionState::Connected => "connected",
            McpSessionState::NeedsAuth => "needs-auth",
            McpSessionState::Failed => "failed",
            McpSessionState::Disconnected => "disconnected",
            McpSessionState::Conflict => "conflict",
            McpSessionState::NotTrusted => "not-trusted",
        }
    }

    pub fn row_state(self) -> McpServerRowState {
        match self {
            McpSessionState::Connecting => McpServerRowState::Connecting,
            McpSessionState::Connected => McpServerRowState::Connected,
            McpSessionState::NeedsAuth => McpServerRowState::NeedsAuth,
            McpSessionState::Failed => McpServerRowState::Failed,
            McpSessionState::Disconnected => McpServerRowState::Disconnected,
            McpSessionState::Conflict => McpServerRowState::Conflict,
            McpSessionState::NotTrusted => McpServerRowState::NotTrusted,
        }
    }
}

/// A server's last known status: a test's answer or a session's report.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum McpServerStatus {
    Test { state: McpTestState, tested_at: f64 },
    Session { state: McpSessionState, updated_at: f64, closed_at: Option<f64> },
}

impl McpServerStatus {
    /// `status.origin === "session"`.
    pub fn from_session(&self) -> bool {
        matches!(self, McpServerStatus::Session { .. })
    }
}

/// `ProjectTrustStatus`, the fields these helpers read.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProjectTrust {
    pub requires_trust: bool,
    pub trusted: bool,
    /// `undefined` when no decision is recorded.
    pub decision: Option<bool>,
    pub inherited: bool,
    pub decision_path: Option<String>,
}

/// `McpProjectInfo`, the fields these helpers read.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct McpProjectInfo {
    pub trust: Option<ProjectTrust>,
}

/// `McpConfigFileProblem`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpConfigFileProblem {
    pub reason: String,
}

/// `McpConfigFileInfo`, the fields these helpers read.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct McpConfigFileInfo {
    pub scope: Option<McpScope>,
    pub path: String,
    pub exists: bool,
    pub problems: Vec<McpConfigFileProblem>,
    pub auto_enable_codemode: Option<bool>,
}

/// `McpServerInfo`, the fields these helpers read.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct McpServerInfo {
    pub scope: Option<McpScope>,
    pub name: String,
    pub enabled: bool,
    pub invalid_error: Option<String>,
    pub web_password_field: Option<String>,
    pub not_an_object: bool,
    pub validated: bool,
    pub shadowed_by_project: bool,
    pub overridden_by_project: bool,
    pub override_keys: Vec<String>,
    pub config_key: Option<String>,
    pub exposure: Option<McpExposure>,
    pub status: Option<McpServerStatusRow>,
}

/// The status as a plain value the helpers can hold (no floats in `Eq` types).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct McpServerStatusRow(pub McpServerStatus);

impl Eq for McpServerStatusRow {}

/// The exposure a validated entry's tools get.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpExposure {
    Codemode,
    Deferred,
    Direct,
    Hidden,
}

impl McpExposure {
    pub fn as_str(self) -> &'static str {
        match self {
            McpExposure::Codemode => "codemode",
            McpExposure::Deferred => "deferred",
            McpExposure::Direct => "direct",
            McpExposure::Hidden => "hidden",
        }
    }
}

/// `MCP_EXPOSURE_OPTIONS`, in the order the SDK lists them.
pub const MCP_EXPOSURE_OPTIONS: [McpExposure; 4] = [
    McpExposure::Codemode,
    McpExposure::Deferred,
    McpExposure::Direct,
    McpExposure::Hidden,
];

/// `MCP_EXPOSURE_KEYS`.
pub fn mcp_exposure_key(exposure: McpExposure) -> &'static str {
    match exposure {
        McpExposure::Codemode => "mcp.exposure.codemode",
        McpExposure::Deferred => "mcp.exposure.deferred",
        McpExposure::Direct => "mcp.exposure.direct",
        McpExposure::Hidden => "mcp.exposure.hidden",
    }
}

/// `MCP_EXPOSURE_SHORT_KEYS`.
pub fn mcp_exposure_short_key(exposure: McpExposure) -> &'static str {
    match exposure {
        McpExposure::Codemode => "mcp.exposureShort.codemode",
        McpExposure::Deferred => "mcp.exposureShort.deferred",
        McpExposure::Direct => "mcp.exposureShort.direct",
        McpExposure::Hidden => "mcp.exposureShort.hidden",
    }
}

/// `McpRowContext`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct McpRowContext {
    pub mcp_available: bool,
    pub project_servers_load: bool,
}

/// `mcpProjectServersLoad`: only while a decision trusts the folder.
pub fn mcp_project_servers_load(project: Option<&McpProjectInfo>) -> bool {
    project
        .and_then(|project| project.trust.as_ref())
        .map(|trust| trust.decision == Some(true))
        .unwrap_or(false)
}

/// `mcpRowContext`.
pub fn mcp_row_context(mcp_available: bool, project: Option<&McpProjectInfo>) -> McpRowContext {
    McpRowContext { mcp_available, project_servers_load: mcp_project_servers_load(project) }
}

/// `mcpStatusRowState`: a test's answer is its own state; a session's report
/// reads `on` when the session closed the connection since or found the
/// project untrusted (the listing is newer), else its state.
pub fn mcp_status_row_state(status: McpServerStatus) -> McpServerRowState {
    match status {
        McpServerStatus::Test { state, .. } => state.row_state(),
        McpServerStatus::Session { state, closed_at, .. } => {
            if closed_at.is_some() || state == McpSessionState::NotTrusted {
                McpServerRowState::On
            } else {
                state.row_state()
            }
        }
    }
}

/// `mcpServerRowState`: the file's word first, then the context, then the last
/// known status.
pub fn mcp_server_row_state(server: &McpServerInfo, context: McpRowContext) -> McpServerRowState {
    if server.invalid_error.is_some() {
        return McpServerRowState::Invalid;
    }
    if server.web_password_field.is_some() {
        return McpServerRowState::WebPassword;
    }
    if !server.enabled {
        return McpServerRowState::Disabled;
    }
    if server.scope == Some(McpScope::Project) && !context.project_servers_load {
        return McpServerRowState::NotTrusted;
    }
    if server.scope == Some(McpScope::Global) && server.shadowed_by_project && context.project_servers_load {
        return McpServerRowState::Replaced;
    }
    if server.scope == Some(McpScope::Global) && server.overridden_by_project && context.project_servers_load {
        return McpServerRowState::Overridden;
    }
    if !context.mcp_available {
        return McpServerRowState::McpOff;
    }
    match &server.status {
        Some(status) => mcp_status_row_state(status.0),
        None => McpServerRowState::On,
    }
}

/// `MCP_ROW_STATE_LABEL_KEYS`.
pub fn mcp_row_state_label_key_for(state: McpServerRowState) -> &'static str {
    match state {
        McpServerRowState::Invalid => "mcp.state.invalid",
        McpServerRowState::WebPassword => "mcp.state.web-password",
        McpServerRowState::Disabled => "mcp.state.disabled",
        McpServerRowState::NotTrusted => "mcp.state.not-trusted",
        McpServerRowState::Replaced => "mcp.state.replaced",
        McpServerRowState::Overridden => "mcp.state.overridden",
        McpServerRowState::McpOff => "mcp.state.mcp-off",
        McpServerRowState::Connected => "mcp.state.connected",
        McpServerRowState::NeedsAuth => "mcp.state.needs-auth",
        McpServerRowState::Failed => "mcp.state.failed",
        McpServerRowState::Connecting => "mcp.state.connecting",
        McpServerRowState::Disconnected => "mcp.state.disconnected",
        McpServerRowState::Conflict => "mcp.state.conflict",
        McpServerRowState::On => "mcp.state.on",
    }
}

/// `MCP_SESSION_ROW_STATE_LABEL_KEYS`: the states a session words differently.
pub fn mcp_session_row_state_label_key(state: McpServerRowState) -> Option<&'static str> {
    match state {
        McpServerRowState::Connected => Some("mcp.state.session.connected"),
        McpServerRowState::Failed => Some("mcp.state.session.failed"),
        _ => None,
    }
}

/// `mcpRowStateLabelKey`: a session's words when a session reported the state.
pub fn mcp_row_state_label_key(state: McpServerRowState, status: Option<&McpServerStatus>) -> &'static str {
    if status.map(McpServerStatus::from_session).unwrap_or(false) {
        if let Some(key) = mcp_session_row_state_label_key(state) {
            return key;
        }
    }
    mcp_row_state_label_key_for(state)
}

/// `mcpRowStateDetailKey`: only the states whose label and status lines leave
/// something to say.
pub fn mcp_row_state_detail_key(state: McpServerRowState) -> Option<&'static str> {
    match state {
        McpServerRowState::Disconnected => Some("mcp.stateDetail.disconnected"),
        McpServerRowState::Conflict => Some("mcp.stateDetail.conflict"),
        _ => None,
    }
}

/// `MCP_ROW_STATE_BADGE_KEYS`: the short text beside the name.
pub fn mcp_row_state_badge_key(state: McpServerRowState) -> Option<&'static str> {
    match state {
        McpServerRowState::Invalid => Some("mcp.stateShort.invalid"),
        McpServerRowState::WebPassword => Some("mcp.stateShort.web-password"),
        McpServerRowState::Disabled => Some("mcp.stateShort.disabled"),
        McpServerRowState::NotTrusted => Some("mcp.stateShort.not-trusted"),
        McpServerRowState::Replaced => Some("mcp.stateShort.replaced"),
        McpServerRowState::Overridden => Some("mcp.stateShort.overridden"),
        McpServerRowState::NeedsAuth => Some("mcp.stateShort.needs-auth"),
        McpServerRowState::Failed => Some("mcp.stateShort.failed"),
        McpServerRowState::Connecting => Some("mcp.stateShort.connecting"),
        McpServerRowState::Disconnected => Some("mcp.stateShort.disconnected"),
        McpServerRowState::Conflict => Some("mcp.stateShort.conflict"),
        McpServerRowState::On | McpServerRowState::Connected | McpServerRowState::McpOff => None,
    }
}

/// `mcpRowStateTone`: how a state is colored.
pub fn mcp_row_state_tone(state: McpServerRowState) -> McpStateTone {
    match state {
        McpServerRowState::On | McpServerRowState::Connected => McpStateTone::On,
        McpServerRowState::Invalid
        | McpServerRowState::WebPassword
        | McpServerRowState::Failed
        | McpServerRowState::Conflict => McpStateTone::Error,
        McpServerRowState::NotTrusted | McpServerRowState::NeedsAuth | McpServerRowState::Disconnected => {
            McpStateTone::Warning
        }
        _ => McpStateTone::Off,
    }
}

/// `mcpStatusDot`: `ConfigStatusDot` props for a tone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpStatusDot {
    Active,
    Inactive,
    Color(&'static str),
}

pub fn mcp_status_dot(tone: McpStateTone) -> McpStatusDot {
    match tone {
        McpStateTone::On => McpStatusDot::Active,
        McpStateTone::Off => McpStatusDot::Inactive,
        McpStateTone::Error => McpStatusDot::Color("var(--danger)"),
        McpStateTone::Warning => McpStatusDot::Color("var(--warning)"),
    }
}

/// `mcpStatusTime`: a test's end, or a session's report or closing.
pub fn mcp_status_time(status: McpServerStatus) -> f64 {
    match status {
        McpServerStatus::Test { tested_at, .. } => tested_at,
        McpServerStatus::Session { updated_at, closed_at, .. } => closed_at.unwrap_or(updated_at),
    }
}

/// `mcpSessionStateView`: the state word and its tone; a connection closed
/// since is neutral.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct McpSessionStateView {
    pub key: &'static str,
    pub tone: McpStateTone,
}

pub fn mcp_session_state_view(state: McpSessionState, closed_at: Option<f64>) -> McpSessionStateView {
    if closed_at.is_some() {
        return McpSessionStateView { key: "mcp.session.state.closed", tone: McpStateTone::Off };
    }
    let (key, tone) = match state {
        McpSessionState::Connecting => ("mcp.session.state.connecting", McpStateTone::Off),
        McpSessionState::Connected => ("mcp.session.state.connected", McpStateTone::On),
        McpSessionState::NeedsAuth => ("mcp.session.state.needs-auth", McpStateTone::Warning),
        McpSessionState::Failed => ("mcp.session.state.failed", McpStateTone::Error),
        McpSessionState::Disconnected => ("mcp.session.state.disconnected", McpStateTone::Warning),
        McpSessionState::Conflict => ("mcp.session.state.conflict", McpStateTone::Error),
        McpSessionState::NotTrusted => ("mcp.session.state.not-trusted", McpStateTone::Warning),
    };
    McpSessionStateView { key, tone }
}

/// `mcpSessionSummaryKey`.
pub fn mcp_session_summary_key(state: McpSessionState, closed_at: Option<f64>) -> &'static str {
    if closed_at.is_some() {
        return "mcp.session.summary.closed";
    }
    match state {
        McpSessionState::Connecting => "mcp.session.summary.connecting",
        McpSessionState::Connected => "mcp.session.summary.connected",
        McpSessionState::NeedsAuth => "mcp.session.summary.needs-auth",
        McpSessionState::Failed => "mcp.session.summary.failed",
        McpSessionState::Disconnected => "mcp.session.summary.disconnected",
        McpSessionState::Conflict => "mcp.session.summary.conflict",
        McpSessionState::NotTrusted => "mcp.session.summary.not-trusted",
    }
}

/// `isBlockingFileProblem`: every reason but the auto-enable one hides the
/// file's servers.
pub fn is_blocking_file_problem(problem: &McpConfigFileProblem) -> bool {
    problem.reason != "auto-enable-codemode-invalid"
}

/// `McpServerGroup`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpServerGroup {
    pub scope: McpScope,
    /// Absent when the file was not read.
    pub file: Option<McpConfigFileInfo>,
    pub servers: Vec<McpServerInfo>,
}

/// `mcpServerGroups`: Project first, but only with a project; Global always.
pub fn mcp_server_groups(
    files: &[McpConfigFileInfo],
    servers: &[McpServerInfo],
    has_project: bool,
) -> Vec<McpServerGroup> {
    let scopes: &[McpScope] = if has_project {
        &[McpScope::Project, McpScope::Global]
    } else {
        &[McpScope::Global]
    };
    scopes
        .iter()
        .map(|scope| McpServerGroup {
            scope: *scope,
            file: files.iter().find(|file| file.scope == Some(*scope)).cloned(),
            servers: servers.iter().filter(|server| server.scope == Some(*scope)).cloned().collect(),
        })
        .collect()
}

/// `mcpGroupCounts`: the `n/m` a heading shows.
pub fn mcp_group_counts(servers: &[McpServerInfo]) -> (usize, usize) {
    (servers.iter().filter(|server| server.enabled).count(), servers.len())
}

/// `mcpGroupEmptyKey`: why a group lists nothing.
pub fn mcp_group_empty_key(group: &McpServerGroup) -> Option<&'static str> {
    if !group.servers.is_empty() {
        return None;
    }
    match &group.file {
        None => Some("mcp.group.notListed"),
        Some(file) if file.problems.iter().any(is_blocking_file_problem) => Some("mcp.group.fileProblem"),
        Some(_) => Some("mcp.group.empty"),
    }
}

/// `mcpEmptyDetailKey`: what the detail pane says with no row selected.
pub fn mcp_empty_detail_key(server_count: usize, files: &[McpConfigFileInfo]) -> &'static str {
    if server_count > 0 {
        return "mcp.selectItem";
    }
    if files.iter().any(|file| file.problems.iter().any(is_blocking_file_problem)) {
        "mcp.emptyFileProblem"
    } else {
        "mcp.empty"
    }
}

/// `pickMcpSelection`: the remembered row while it exists, else the first
/// server, else none.
pub fn pick_mcp_selection(groups: &[McpServerGroup], current: Option<&str>) -> Option<String> {
    let keys: Vec<String> = groups
        .iter()
        .flat_map(|group| {
            group
                .servers
                .iter()
                .map(|server| mcp_server_key(server.scope.unwrap_or(McpScope::Global), &server.name))
        })
        .collect();
    if current == Some(MCP_CODEMODE_SELECTION) {
        return current.map(str::to_string);
    }
    if let Some(current) = current {
        if keys.iter().any(|key| key == current) {
            return Some(current.to_string());
        }
    }
    keys.into_iter().next()
}

/// `McpNoticeText`: a message key with its `{…}` parameters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpNoticeText {
    pub key: &'static str,
    pub params: Vec<(&'static str, String)>,
}

impl McpNoticeText {
    pub fn new(key: &'static str) -> Self {
        McpNoticeText { key, params: Vec::new() }
    }

    pub fn with(key: &'static str, params: Vec<(&'static str, String)>) -> Self {
        McpNoticeText { key, params }
    }

    /// The English text with its parameters filled in.
    pub fn text(&self) -> String {
        let template = message(self.key).unwrap_or(self.key);
        let borrowed: Vec<(&str, &str)> = self.params.iter().map(|(key, value)| (*key, value.as_str())).collect();
        crate::lib::lib_i18n_format::interpolate_message(template, &borrowed)
    }
}

/// `McpAvailability`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct McpAvailability {
    pub available: bool,
    pub reason: Option<String>,
    pub settings_path: Option<String>,
}

/// `mcpUnavailableNotice`: why no session connects any server.
pub fn mcp_unavailable_notice(mcp: &McpAvailability) -> Option<McpNoticeText> {
    if mcp.available {
        return None;
    }
    if mcp.reason.as_deref() == Some("builtin-disabled") {
        return Some(match &mcp.settings_path {
            Some(path) => McpNoticeText::with(
                "mcp.unavailable.builtin-disabled",
                vec![("path", path.clone())],
            ),
            None => McpNoticeText::new("mcp.unavailable.builtin-disabled-unknown"),
        });
    }
    Some(McpNoticeText::new(if mcp.reason.as_deref() == Some("operator-disabled") {
        "mcp.unavailable.operator-disabled"
    } else {
        "mcp.unavailable.internals-unavailable"
    }))
}

/// `McpTrustNotice`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpTrustNotice {
    /// `untrusted`: the project's servers do not connect; `inherited`: they
    /// connect because an ancestor is trusted.
    pub kind: McpTrustKind,
    pub notice: McpNoticeText,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpTrustKind {
    Untrusted,
    Inherited,
}

/// `mcpTrustNotice`: what the panel says about the project's trust, only when
/// the project has a `.pi/mcp.json` (or a problem with one).
pub fn mcp_trust_notice(
    project: Option<&McpProjectInfo>,
    project_file: Option<&McpConfigFileInfo>,
) -> Option<McpTrustNotice> {
    let project = project?;
    let file = project_file?;
    if !file.exists && file.problems.is_empty() {
        return None;
    }
    let trust = match &project.trust {
        Some(trust) => trust,
        None => {
            return Some(McpTrustNotice {
                kind: McpTrustKind::Untrusted,
                notice: McpNoticeText::new("mcp.trust.unreadable"),
            })
        }
    };
    if !trust.requires_trust && trust.decision != Some(false) {
        return None;
    }
    if trust.decision == Some(true) {
        return match (&trust.inherited, &trust.decision_path) {
            (true, Some(path)) => Some(McpTrustNotice {
                kind: McpTrustKind::Inherited,
                notice: McpNoticeText::with(
                    "mcp.trust.trustedThrough",
                    vec![("path", path.clone())],
                ),
            }),
            _ => None,
        };
    }
    if trust.decision == Some(false) && trust.inherited {
        if let Some(path) = &trust.decision_path {
            return Some(McpTrustNotice {
                kind: McpTrustKind::Untrusted,
                notice: McpNoticeText::with(
                    "mcp.trust.untrustedThrough",
                    vec![("path", path.clone())],
                ),
            });
        }
    }
    Some(McpTrustNotice { kind: McpTrustKind::Untrusted, notice: McpNoticeText::new("mcp.trust.untrusted") })
}

/// `mcpProjectTrustable`: only while the folder requires trust and is not
/// trusted.
pub fn mcp_project_trustable(project: Option<&McpProjectInfo>) -> bool {
    project
        .and_then(|project| project.trust.as_ref())
        .map(|trust| trust.requires_trust && !trust.trusted)
        .unwrap_or(false)
}

/// `mcpFileProblems`: every file problem, the global file's first.
pub fn mcp_file_problems(files: &[McpConfigFileInfo]) -> Vec<(McpConfigFileInfo, McpConfigFileProblem)> {
    let mut sorted: Vec<&McpConfigFileInfo> = files.iter().collect();
    sorted.sort_by_key(|file| if file.scope == Some(McpScope::Global) { 0 } else { 1 });
    sorted
        .into_iter()
        .flat_map(|file| {
            file.problems
                .iter()
                .map(move |problem| (file.clone(), problem.clone()))
        })
        .collect()
}

/// `McpCodemodePreference`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpCodemodePreference {
    Automatic,
    Always,
}

impl McpCodemodePreference {
    pub fn as_str(self) -> &'static str {
        match self {
            McpCodemodePreference::Automatic => "automatic",
            McpCodemodePreference::Always => "always",
        }
    }

    pub fn from_str(value: &str) -> Option<McpCodemodePreference> {
        match value {
            "automatic" => Some(McpCodemodePreference::Automatic),
            "always" => Some(McpCodemodePreference::Always),
            _ => None,
        }
    }
}

/// `isCodemodePreferenceValue`.
pub fn is_codemode_preference_value(value: &str) -> bool {
    value == "automatic" || value == "always"
}

/// `McpAutoEnableCodemode`: the value and the file that sets it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpAutoEnableCodemode {
    True { path: Option<String> },
    False { path: String },
}

impl McpAutoEnableCodemode {
    pub fn value(&self) -> bool {
        matches!(self, McpAutoEnableCodemode::True { .. })
    }

    pub fn path(&self) -> Option<&str> {
        match self {
            McpAutoEnableCodemode::True { path } => path.as_deref(),
            McpAutoEnableCodemode::False { path } => Some(path.as_str()),
        }
    }
}

/// `mcpEffectiveAutoEnableCodemode`: the project file's value where a session
/// reads that file, else the global file's, else true.
pub fn mcp_effective_auto_enable_codemode(
    files: &[McpConfigFileInfo],
    project: Option<&McpProjectInfo>,
) -> McpAutoEnableCodemode {
    let project_file = files.iter().find(|file| file.scope == Some(McpScope::Project));
    if let Some(file) = project_file {
        if let Some(value) = file.auto_enable_codemode {
            if mcp_project_servers_load(project) {
                return if value {
                    McpAutoEnableCodemode::True { path: Some(file.path.clone()) }
                } else {
                    McpAutoEnableCodemode::False { path: file.path.clone() }
                };
            }
        }
    }
    let global_file = files.iter().find(|file| file.scope == Some(McpScope::Global));
    if let Some(file) = global_file {
        if let Some(value) = file.auto_enable_codemode {
            return if value {
                McpAutoEnableCodemode::True { path: Some(file.path.clone()) }
            } else {
                McpAutoEnableCodemode::False { path: file.path.clone() }
            };
        }
    }
    McpAutoEnableCodemode::True { path: None }
}

/// A project's own Code mode settings (`defaultTools` of its `.pi/settings.json`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodemodeProjectOverride {
    pub preference: McpCodemodePreference,
    pub settings_path: String,
}

/// `CodemodeMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodemodeMode {
    On,
    Only,
}

impl CodemodeMode {
    pub fn as_str(self) -> &'static str {
        match self {
            CodemodeMode::On => "on",
            CodemodeMode::Only => "only",
        }
    }
}

/// `CodemodeModeSetting`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodemodeModeSetting {
    pub value: CodemodeMode,
    pub invalid: Option<String>,
}

/// `isCodemodeModeSetting`.
pub fn is_codemode_mode_setting(value: CodemodeMode, invalid: Option<&str>) -> bool {
    matches!(value, CodemodeMode::On | CodemodeMode::Only) && invalid.map(|invalid| !invalid.is_empty()).unwrap_or(true)
}

/// A project's own mode setting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodemodeModeOverride {
    pub value: CodemodeMode,
    pub settings_path: String,
}

/// `McpCodemodeMode`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpCodemodeMode {
    pub settings_path: String,
    pub value: CodemodeMode,
    pub invalid: Option<String>,
    pub project_override: Option<CodemodeModeOverride>,
}

/// A project's own inline budget.
#[derive(Debug, Clone, PartialEq)]
pub struct CodemodeInlineBudgetOverride {
    pub value: Option<f64>,
    pub settings_path: String,
}

/// `McpCodemodeInlineBudget`.
#[derive(Debug, Clone, PartialEq)]
pub struct McpCodemodeInlineBudget {
    pub settings_path: String,
    pub default: f64,
    pub max: f64,
    pub value: Option<f64>,
    pub invalid: Option<String>,
    pub project_override: Option<CodemodeInlineBudgetOverride>,
}

/// `CodemodeInlineBudgetSetting`: what a save answers with.
#[derive(Debug, Clone, PartialEq)]
pub struct CodemodeInlineBudgetSetting {
    pub value: Option<f64>,
    pub invalid: Option<String>,
}

/// `McpCodemodeInfo`, the fields these helpers read.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct McpCodemodeInfo {
    pub preference: Option<McpCodemodePreference>,
    pub preference_error: Option<String>,
    /// `codemode.sandbox.state`.
    pub sandbox_state: Option<String>,
    pub builtin_disabled: bool,
    pub builtin_settings_path: Option<String>,
    pub global_builtin_settings_path: Option<String>,
    pub project_override: Option<CodemodeProjectOverride>,
}

/// `mcpEffectiveCodemodePreference`: the project's own decision, else the
/// global choice; undefined when the global settings cannot be read.
pub fn mcp_effective_codemode_preference(codemode: &McpCodemodeInfo) -> Option<McpCodemodePreference> {
    codemode
        .project_override
        .as_ref()
        .map(|override_settings| override_settings.preference)
        .or(codemode.preference)
}

/// `mcpCodemodeReachNotice`: why `codemode` exposure tools may not be callable.
pub fn mcp_codemode_reach_notice(
    codemode: &McpCodemodeInfo,
    auto_enable: &McpAutoEnableCodemode,
) -> Option<McpNoticeText> {
    if codemode.sandbox_state.as_deref() == Some("unavailable") {
        return Some(McpNoticeText::new("mcp.exposure.sandboxUnavailable"));
    }
    if codemode.builtin_disabled {
        return Some(McpNoticeText::new("mcp.exposure.builtinDisabled"));
    }
    if !auto_enable.value() && mcp_effective_codemode_preference(codemode) != Some(McpCodemodePreference::Always) {
        return Some(McpNoticeText::with(
            "mcp.exposure.autoEnableOff",
            vec![("path", auto_enable.path().unwrap_or("").to_string())],
        ));
    }
    None
}

/// `mcpExposureReachNotice`: the same for the exposure a row shows.
pub fn mcp_exposure_reach_notice(
    exposure: McpExposure,
    codemode: &McpCodemodeInfo,
    tool_search_disabled_settings_path: Option<&str>,
    tool_search_disabled: bool,
    auto_enable: &McpAutoEnableCodemode,
) -> Option<McpNoticeText> {
    if exposure == McpExposure::Codemode {
        return mcp_codemode_reach_notice(codemode, auto_enable);
    }
    if exposure != McpExposure::Deferred || !tool_search_disabled {
        return None;
    }
    match tool_search_disabled_settings_path {
        Some(path) => Some(McpNoticeText::with(
            "mcp.exposure.toolSearchDisabled",
            vec![("path", path.to_string())],
        )),
        None => Some(McpNoticeText::new("mcp.exposure.toolSearchDisabledUnknown")),
    }
}

/// `mcpCodemodeAutomaticNotice`: Automatic in effect while the file setting
/// keeps it from ever turning Code mode on.
pub fn mcp_codemode_automatic_notice(
    codemode: &McpCodemodeInfo,
    auto_enable: &McpAutoEnableCodemode,
) -> Option<McpNoticeText> {
    if mcp_effective_codemode_preference(codemode) != Some(McpCodemodePreference::Automatic) || auto_enable.value() {
        return None;
    }
    Some(McpNoticeText::with(
        "mcp.codemode.autoEnableOff",
        vec![("path", auto_enable.path().unwrap_or("").to_string())],
    ))
}

/// `mcpCodemodeAlwaysUnavailableNotice`: why Always on cannot be chosen.
pub fn mcp_codemode_always_unavailable_notice(codemode: &McpCodemodeInfo) -> Option<McpNoticeText> {
    if codemode.sandbox_state.as_deref() == Some("unavailable") {
        return Some(McpNoticeText::new("mcp.codemode.alwaysUnavailable.sandbox"));
    }
    match &codemode.global_builtin_settings_path {
        None => None,
        Some(path) => Some(McpNoticeText::with(
            "mcp.codemode.alwaysUnavailable.builtin",
            vec![("path", path.clone())],
        )),
    }
}

/// `mcpCodemodeBuiltinNotice`: the Built-in line of the Code mode pane.
pub fn mcp_codemode_builtin_notice(codemode: &McpCodemodeInfo) -> Option<McpNoticeText> {
    if !codemode.builtin_disabled {
        return None;
    }
    let path = match &codemode.builtin_settings_path {
        Some(path) => path,
        None => return Some(McpNoticeText::new("mcp.codemode.builtinDisabledUnknown")),
    };
    if codemode.global_builtin_settings_path.is_some() {
        Some(McpNoticeText::with("mcp.codemode.builtinDisabled", vec![("path", path.clone())]))
    } else {
        Some(McpNoticeText::with(
            "mcp.codemode.builtinDisabledProject",
            vec![("path", path.clone())],
        ))
    }
}

/// `mcpCodemodeProjectOverrideNotice`: that the project decides Code mode for
/// its own sessions, naming the file.
pub fn mcp_codemode_project_override_notice(codemode: &McpCodemodeInfo) -> Option<McpNoticeText> {
    let override_settings = codemode.project_override.as_ref()?;
    let key = match override_settings.preference {
        McpCodemodePreference::Always => "mcp.codemode.projectOverride.always",
        McpCodemodePreference::Automatic => "mcp.codemode.projectOverride.automatic",
    };
    Some(McpNoticeText::with(key, vec![("path", override_settings.settings_path.clone())]))
}

/// `withMcpCodemodePreference`: the stored preference, and no read error.
pub fn with_mcp_codemode_preference(codemode: &McpCodemodeInfo, preference: McpCodemodePreference) -> McpCodemodeInfo {
    let mut next = codemode.clone();
    next.preference = Some(preference);
    next.preference_error = None;
    next
}

/// `MCP_CODEMODE_MODE_KEYS`.
pub fn mcp_codemode_mode_key(mode: CodemodeMode) -> &'static str {
    match mode {
        CodemodeMode::On => "mcp.codemode.toolMode.on",
        CodemodeMode::Only => "mcp.codemode.toolMode.only",
    }
}

/// `MCP_CODEMODE_MODE_DESCRIPTION_KEYS`.
pub fn mcp_codemode_mode_description_key(mode: CodemodeMode) -> &'static str {
    match mode {
        CodemodeMode::On => "mcp.codemode.toolMode.onDescription",
        CodemodeMode::Only => "mcp.codemode.toolMode.onlyDescription",
    }
}

/// `mcpCodemodeModeChanges`: another mode, or a stored value pi reads as "on"
/// without it being a mode.
pub fn mcp_codemode_mode_changes(mode: &CodemodeModeSetting, value: CodemodeMode) -> bool {
    value != mode.value || mode.invalid.is_some()
}

/// `mcpCodemodeModeNotices`: the lines under the mode switch.
pub fn mcp_codemode_mode_notices(codemode: &McpCodemodeInfo, mode: Option<&McpCodemodeMode>) -> Vec<McpNoticeText> {
    let mode = match mode {
        Some(mode) => mode,
        None => return Vec::new(),
    };
    let mut notices = Vec::new();
    if let Some(invalid) = &mode.invalid {
        notices.push(McpNoticeText::with(
            "mcp.codemode.toolMode.invalid",
            vec![("path", mode.settings_path.clone()), ("value", invalid.clone())],
        ));
    }
    if let Some(project) = &mode.project_override {
        let key = match project.value {
            CodemodeMode::On => "mcp.codemode.toolMode.projectOverride.on",
            CodemodeMode::Only => "mcp.codemode.toolMode.projectOverride.only",
        };
        notices.push(McpNoticeText::with(key, vec![("path", project.settings_path.clone())]));
    }
    let effective_value = mode.project_override.as_ref().map(|project| project.value).unwrap_or(mode.value);
    if effective_value == CodemodeMode::Only
        && mcp_effective_codemode_preference(codemode) == Some(McpCodemodePreference::Automatic)
    {
        notices.push(McpNoticeText::new("mcp.codemode.toolMode.automaticNote"));
    }
    notices
}

/// `withMcpCodemodeMode`: the stored value, keeping the file and the project's
/// own.
pub fn with_mcp_codemode_mode(mode: Option<&McpCodemodeMode>, stored: &CodemodeModeSetting) -> Option<McpCodemodeMode> {
    let current = mode?;
    Some(McpCodemodeMode {
        settings_path: current.settings_path.clone(),
        value: stored.value,
        invalid: stored.invalid.clone(),
        project_override: current.project_override.clone(),
    })
}

/// `withMcpCodemodeInlineBudget`: the stored value, keeping the default, the
/// limit and the project's own.
pub fn with_mcp_codemode_inline_budget(
    budget: Option<&McpCodemodeInlineBudget>,
    stored: &CodemodeInlineBudgetSetting,
) -> Option<McpCodemodeInlineBudget> {
    let current = budget?;
    Some(McpCodemodeInlineBudget {
        settings_path: current.settings_path.clone(),
        default: current.default,
        max: current.max,
        value: stored.value,
        invalid: stored.invalid.clone(),
        project_override: current.project_override.clone(),
    })
}

/// `isInlineBudgetSetting`.
pub fn is_inline_budget_setting(value: Option<f64>, invalid: Option<&str>) -> bool {
    value.map(f64::is_finite).unwrap_or(true) && invalid.map(|invalid| !invalid.is_empty()).unwrap_or(true)
}

/// `mcpInlineBudgetDraftOf`: the field's text, empty for pi's default.
pub fn mcp_inline_budget_draft_of(value: Option<f64>) -> String {
    value.map(js_number_text).unwrap_or_default()
}

fn js_number_text(value: f64) -> String {
    value.to_string()
}

/// `McpInlineBudgetDraft`: what the field asks to save.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum McpInlineBudgetDraft {
    Value(Option<f64>),
    Invalid,
}

impl McpInlineBudgetDraft {
    pub fn ok(&self) -> bool {
        matches!(self, McpInlineBudgetDraft::Value(_))
    }

    pub fn value(&self) -> Option<f64> {
        match self {
            McpInlineBudgetDraft::Value(value) => *value,
            McpInlineBudgetDraft::Invalid => None,
        }
    }
}

/// `parseMcpInlineBudgetDraft`: a whole number up to `max`, or an empty field
/// for pi's default.
pub fn parse_mcp_inline_budget_draft(text: &str, max: f64) -> McpInlineBudgetDraft {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return McpInlineBudgetDraft::Value(None);
    }
    if !trimmed.chars().all(|character| character.is_ascii_digit()) {
        return McpInlineBudgetDraft::Invalid;
    }
    match trimmed.parse::<f64>() {
        Ok(value) if value <= max => McpInlineBudgetDraft::Value(Some(value)),
        _ => McpInlineBudgetDraft::Invalid,
    }
}

/// `mcpInlineBudgetDraftChanges`: a different budget, or an empty field over a
/// value pi ignores.
pub fn mcp_inline_budget_draft_changes(budget: &McpCodemodeInlineBudget, draft: McpInlineBudgetDraft) -> bool {
    match draft {
        McpInlineBudgetDraft::Invalid => false,
        McpInlineBudgetDraft::Value(None) => budget.invalid.is_some(),
        McpInlineBudgetDraft::Value(Some(value)) => Some(value) != budget.value,
    }
}

/// `mcpCodemodeInlineBudgetNotices`: the warnings under the budget field.
pub fn mcp_codemode_inline_budget_notices(budget: &McpCodemodeInlineBudget) -> Vec<McpNoticeText> {
    let mut notices = Vec::new();
    if let Some(invalid) = &budget.invalid {
        notices.push(McpNoticeText::with(
            "mcp.codemode.inlineBudget.invalid",
            vec![
                ("path", budget.settings_path.clone()),
                ("value", invalid.clone()),
                ("default", js_number_text(budget.default)),
            ],
        ));
    }
    if let Some(project) = &budget.project_override {
        match project.value {
            Some(value) => notices.push(McpNoticeText::with(
                "mcp.codemode.inlineBudget.projectOverride",
                vec![("path", project.settings_path.clone()), ("value", js_number_text(value))],
            )),
            None => notices.push(McpNoticeText::with(
                "mcp.codemode.inlineBudget.projectOverrideDefault",
                vec![
                    ("path", project.settings_path.clone()),
                    ("default", js_number_text(budget.default)),
                ],
            )),
        }
    }
    notices
}

/// `McpCodemodeRowState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpCodemodeRowState {
    Automatic,
    Always,
    Unavailable,
    Unknown,
}

/// `mcpCodemodeRowState`: unavailable when no session can offer Code mode,
/// unknown when the global settings cannot be read, else the preference.
pub fn mcp_codemode_row_state(codemode: &McpCodemodeInfo) -> McpCodemodeRowState {
    if codemode.builtin_disabled || codemode.sandbox_state.as_deref() == Some("unavailable") {
        return McpCodemodeRowState::Unavailable;
    }
    match codemode.preference {
        Some(McpCodemodePreference::Automatic) => McpCodemodeRowState::Automatic,
        Some(McpCodemodePreference::Always) => McpCodemodeRowState::Always,
        None => McpCodemodeRowState::Unknown,
    }
}

/// `MCP_CODEMODE_STATE_KEYS`.
pub fn mcp_codemode_state_key(state: McpCodemodeRowState) -> &'static str {
    match state {
        McpCodemodeRowState::Automatic => "mcp.codemode.automatic",
        McpCodemodeRowState::Always => "mcp.codemode.always",
        McpCodemodeRowState::Unavailable => "mcp.codemode.unavailable",
        McpCodemodeRowState::Unknown => "i18n.unknown",
    }
}

/// `mcpCodemodeTone`.
pub fn mcp_codemode_tone(state: McpCodemodeRowState) -> McpStateTone {
    match state {
        McpCodemodeRowState::Unavailable => McpStateTone::Error,
        McpCodemodeRowState::Unknown => McpStateTone::Off,
        _ => McpStateTone::On,
    }
}

/// Why loading failed: a route refusal carries its `reason`; a network failure
/// has none.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct McpLoadFailure {
    pub error: String,
    pub reason: Option<String>,
    /// No answer within the deadline; the request was aborted.
    pub timed_out: bool,
}

/// `McpLoadResult`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpLoadResult {
    Ok { project_error: Option<McpLoadFailure> },
    Failed(McpLoadFailure),
}

/// The reason codes the load treats as a refused folder.
pub const CWD_REFUSALS: [&str; 3] = ["cwd-invalid", "cwd-denied", "cwd-not-directory"];

/// `mcpOverviewUrl`: the global file alone without a project.
pub fn mcp_overview_url(cwd: Option<&str>) -> String {
    match cwd {
        Some(cwd) if !cwd.is_empty() => format!("/api/mcp?cwd={}", encode_uri_component(cwd)),
        _ => "/api/mcp".to_string(),
    }
}

/// `encodeURIComponent`: everything but the unreserved marks and `!'()*` is
/// percent-encoded.
pub fn encode_uri_component(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')' => {
                encoded.push(byte as char)
            }
            _ => encoded.push_str(&format!("%{:02X}", byte)),
        }
    }
    encoded
}

/// `loadWithin`'s decision: a first answer that failed for a folder reason
/// (`cwd-*`) with a project listed sends the project error on and reads the
/// global file again; anything else stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpLoadRetry {
    /// Answer with the first result.
    Stand,
    /// Ask again without `cwd`, keeping the first failure as `projectError`.
    GlobalOnly,
}

pub fn mcp_load_retry(cwd: Option<&str>, first: &McpLoadResult) -> McpLoadRetry {
    match first {
        McpLoadResult::Ok { .. } => McpLoadRetry::Stand,
        McpLoadResult::Failed(failure) => {
            let has_project = cwd.map(|cwd| !cwd.is_empty()).unwrap_or(false);
            match &failure.reason {
                Some(reason) if has_project && CWD_REFUSALS.contains(&reason.as_str()) => McpLoadRetry::GlobalOnly,
                _ => McpLoadRetry::Stand,
            }
        }
    }
}

/// The body of a refusal, as much of `McpErrorResponse` as the panel reads.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RefusalBody {
    pub error: Option<String>,
    pub reason: Option<String>,
    pub path: Option<String>,
    pub name: Option<String>,
    pub suggested_name: Option<String>,
    pub names: Option<Vec<String>>,
    pub fields: Option<Vec<String>>,
    pub notes: Option<Vec<String>>,
    pub breadth_kind: Option<String>,
    pub breadth_path: Option<String>,
    pub trust_requires_trust: Option<bool>,
    pub trust_trusted: Option<bool>,
    pub trust_kept: bool,
}

/// A refused change: the reason, plus the file and the server it names.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct McpActionFailure {
    pub error: String,
    pub reason: Option<String>,
    pub timed_out: bool,
    pub path: Option<String>,
    pub name: Option<String>,
    pub suggested_name: Option<String>,
    pub names: Option<Vec<String>>,
    pub fields: Option<Vec<String>>,
    pub notes: Option<Vec<String>>,
    pub breadth: Option<(String, String)>,
    pub trust: Option<(bool, bool)>,
    pub trust_kept: bool,
}

/// `refusalFailure`: the diagnostic and reason code, or `HTTP <status>` when
/// the body carries none.
pub fn refusal_failure(body: Option<&RefusalBody>, status: u16) -> McpActionFailure {
    let body = body.cloned().unwrap_or_default();
    McpActionFailure {
        error: body.error.unwrap_or_else(|| format!("HTTP {}", status)),
        reason: body.reason,
        timed_out: false,
        path: body.path,
        name: body.name,
        suggested_name: body.suggested_name,
        names: body.names,
        fields: body.fields,
        notes: body.notes,
        breadth: match (body.breadth_kind, body.breadth_path) {
            (Some(kind), Some(path)) => Some((kind, path)),
            _ => None,
        },
        trust: match (body.trust_requires_trust, body.trust_trusted) {
            (Some(requires_trust), Some(trusted)) => Some((requires_trust, trusted)),
            _ => None,
        },
        trust_kept: body.trust_kept,
    }
}

/// `requestMcpJson`'s answer: the accepted body when the response was ok,
/// else the refusal it carries, else the HTTP status.
///
/// TODO(untranslated): the `fetch(..., { cache: "no-store" })` call and reading
/// the body as JSON (a parse failure answers `HTTP <status>` too).
pub fn mcp_json_answer<T>(
    ok: bool,
    status: u16,
    body: Option<&RefusalBody>,
    accepted: Option<T>,
) -> Result<T, McpActionFailure> {
    if ok {
        if let Some(accepted) = accepted {
            return Ok(accepted);
        }
    }
    Err(refusal_failure(body, status))
}

/// `mcpWritesOff`: MCP being off leaves the panel read-only, unless a project
/// can turn it back on (`-builtin:mcp`).
pub fn mcp_writes_off(mcp: &McpAvailability) -> bool {
    !mcp.available && mcp.reason.as_deref() != Some("builtin-disabled")
}

/// Why the panel cannot change a server of a scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpWriteBlock {
    McpOff,
    ProjectUntrusted,
    TrustUnreadable,
}

impl McpWriteBlock {
    pub fn as_str(self) -> &'static str {
        match self {
            McpWriteBlock::McpOff => "mcp-off",
            McpWriteBlock::ProjectUntrusted => "project-untrusted",
            McpWriteBlock::TrustUnreadable => "trust-unreadable",
        }
    }

    /// `MCP_READ_ONLY_KEYS`.
    pub fn read_only_key(self) -> &'static str {
        match self {
            McpWriteBlock::McpOff => "mcp.readOnly.mcp-off",
            McpWriteBlock::ProjectUntrusted => "mcp.readOnly.project-untrusted",
            McpWriteBlock::TrustUnreadable => "mcp.readOnly.trust-unreadable",
        }
    }
}

/// `mcpWriteBlock`: why no server of `scope` can be changed here.
pub fn mcp_write_block(
    scope: McpScope,
    mcp: &McpAvailability,
    project: Option<&McpProjectInfo>,
) -> Option<McpWriteBlock> {
    if mcp_writes_off(mcp) {
        return Some(McpWriteBlock::McpOff);
    }
    if scope == McpScope::Project {
        let trust = project.and_then(|project| project.trust.as_ref());
        if trust.is_none() {
            return Some(McpWriteBlock::TrustUnreadable);
        }
        if !mcp_project_servers_load(project) {
            return Some(McpWriteBlock::ProjectUntrusted);
        }
    }
    None
}

/// What a global server's "This project" row offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpInProjectView {
    /// A switch for the project alone.
    Switch,
    /// A link to the project's override; `applies` is false for an override pi
    /// refuses.
    Override { key: String, keys: Vec<String>, applies: bool },
}

/// `mcpInProjectView`: the "This project" row of a global server.
pub fn mcp_in_project_view(
    server: &McpServerInfo,
    files: &[McpConfigFileInfo],
    servers: &[McpServerInfo],
    project: Option<&McpProjectInfo>,
) -> Option<McpInProjectView> {
    if server.scope != Some(McpScope::Global) || server.invalid_error.is_some() || server.not_an_object {
        return None;
    }
    if !mcp_project_servers_load(project) {
        return None;
    }
    let file = files.iter().find(|file| file.scope == Some(McpScope::Project))?;
    if file.problems.iter().any(is_blocking_file_problem) {
        return None;
    }
    let entry = servers
        .iter()
        .find(|entry| entry.scope == Some(McpScope::Project) && entry.name == server.name);
    let entry = match entry {
        Some(entry) => entry,
        None => return Some(McpInProjectView::Switch),
    };
    if entry.override_keys.is_empty() {
        return None;
    }
    Some(McpInProjectView::Override {
        key: mcp_server_key(McpScope::Project, &entry.name),
        keys: entry.override_keys.clone(),
        applies: server.overridden_by_project,
    })
}

/// `itemsToSwitch`: the entries not already as asked.
pub fn items_to_switch<T: Clone>(items: &[T], enabled: bool, is_enabled: impl Fn(&T) -> bool) -> Vec<T> {
    items
        .iter()
        .filter(|item| is_enabled(item) != enabled)
        .cloned()
        .collect()
}

/// `mcpServerSwitchable`: an entry that is not an object has no `enabled` to
/// write.
pub fn mcp_server_switchable(not_an_object: bool) -> bool {
    !not_an_object
}

/// `mcpServerCanTurnOn`: the route refuses an entry that references
/// PI_WEB_PASSWORD.
pub fn mcp_server_can_turn_on(not_an_object: bool, web_password_field: Option<&str>) -> bool {
    mcp_server_switchable(not_an_object) && web_password_field.is_none()
}

/// What a group switch sends: the servers not already as asked, minus the ones
/// it cannot change, and how many PI_WEB_PASSWORD entries it keeps off.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpGroupSwitchTargets {
    pub targets: Vec<McpServerInfo>,
    pub kept_off: usize,
}

pub fn mcp_group_switch_targets(servers: &[McpServerInfo], enabled: bool) -> McpGroupSwitchTargets {
    let sendable: Vec<McpServerInfo> = items_to_switch(servers, enabled, |server| server.enabled)
        .into_iter()
        .filter(|server| {
            if enabled {
                mcp_server_can_turn_on(server.not_an_object, server.web_password_field.as_deref())
            } else {
                mcp_server_switchable(server.not_an_object)
            }
        })
        .collect();
    let kept_off = if enabled {
        servers
            .iter()
            .filter(|server| {
                !server.enabled
                    && mcp_server_switchable(server.not_an_object)
                    && !mcp_server_can_turn_on(server.not_an_object, server.web_password_field.as_deref())
            })
            .count()
    } else {
        0
    };
    McpGroupSwitchTargets { targets: sendable, kept_off }
}

/// `mcpGroupSwitchChecked`: some server is on, and every server it could turn
/// on is.
pub fn mcp_group_switch_checked(servers: &[McpServerInfo]) -> bool {
    let some_on = servers.iter().any(|server| server.enabled && mcp_server_switchable(server.not_an_object));
    let all_on = servers.iter().all(|server| {
        server.enabled || !mcp_server_can_turn_on(server.not_an_object, server.web_password_field.as_deref())
    });
    some_on && all_on
}

/// What the panel asks `POST /api/mcp` to do; the body is the request plus
/// `cwd` when the overview covers a project.
pub fn post_mcp_action_body(action: &str, name: &str, scope: McpScope, cwd: Option<&str>) -> String {
    let cwd_part = match cwd {
        Some(cwd) if !cwd.is_empty() => format!(",\"cwd\":\"{}\"", json_escape(cwd)),
        _ => String::new(),
    };
    format!("{{\"action\":\"{}\",\"scope\":\"{}\",\"name\":\"{}\"{}}}", action, scope.as_str(), name, cwd_part)
}

/// `JSON.stringify` of a string's contents: quotes, backslashes and control
/// characters escaped.
pub fn json_escape(value: &str) -> String {
    let mut escaped = String::new();
    for character in value.chars() {
        match character {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            character if (character as u32) < 0x20 => escaped.push_str(&format!("\\u{:04x}", character as u32)),
            character => escaped.push(character),
        }
    }
    escaped
}

/// Why Test cannot be used for a server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpTestBlock {
    McpOff,
    ProjectUntrusted,
    TrustUnreadable,
    Invalid,
    WebPassword,
}

impl McpTestBlock {
    pub fn as_str(self) -> &'static str {
        match self {
            McpTestBlock::McpOff => "mcp-off",
            McpTestBlock::ProjectUntrusted => "project-untrusted",
            McpTestBlock::TrustUnreadable => "trust-unreadable",
            McpTestBlock::Invalid => "invalid",
            McpTestBlock::WebPassword => "web-password",
        }
    }

    /// `MCP_TEST_BLOCK_KEYS`.
    pub fn message_key(self) -> &'static str {
        match self {
            McpTestBlock::McpOff => "mcp.test.blocked.mcp-off",
            McpTestBlock::ProjectUntrusted => "mcp.test.blocked.project-untrusted",
            McpTestBlock::TrustUnreadable => "mcp.test.blocked.trust-unreadable",
            McpTestBlock::Invalid => "mcp.test.blocked.invalid",
            McpTestBlock::WebPassword => "mcp.test.blocked.web-password",
        }
    }
}

/// `mcpTestBlock`: the route's own check, so the button is never offered for a
/// request that would be refused.
pub fn mcp_test_block(
    scope: McpScope,
    invalid_error: Option<&str>,
    validated: bool,
    web_password_field: Option<&str>,
    mcp: &McpAvailability,
    project: Option<&McpProjectInfo>,
) -> Option<McpTestBlock> {
    if let Some(block) = mcp_write_block(scope, mcp, project) {
        return Some(match block {
            McpWriteBlock::McpOff => McpTestBlock::McpOff,
            McpWriteBlock::ProjectUntrusted => McpTestBlock::ProjectUntrusted,
            McpWriteBlock::TrustUnreadable => McpTestBlock::TrustUnreadable,
        });
    }
    if invalid_error.is_some() || !validated {
        return Some(McpTestBlock::Invalid);
    }
    if web_password_field.is_some() {
        return Some(McpTestBlock::WebPassword);
    }
    None
}

/// `MCP_TEST_REFUSAL_KEYS`: a refusal in the words of a test.
pub fn mcp_test_refusal_key(reason: &str) -> Option<&'static str> {
    Some(match reason {
        "mcp-off" => "mcp.test.blocked.mcp-off",
        "project-untrusted" => "mcp.test.blocked.project-untrusted",
        "trust-unreadable" => "mcp.test.blocked.trust-unreadable",
        "server-invalid" => "mcp.test.blocked.invalid",
        "web-password" => "mcp.test.blocked.web-password",
        "entry-not-object" => "mcp.test.refused.entry-not-object",
        "invalid-request" => "mcp.test.refused.invalid-request",
        "unparsable" => "mcp.test.refused.unparsable",
        "invalid-shape" => "mcp.test.refused.invalid-shape",
        "link-dangling" => "mcp.test.refused.link-dangling",
        "link-outside" => "mcp.test.refused.link-outside",
        "not-a-file" => "mcp.test.refused.not-a-file",
        "too-large" => "mcp.test.refused.too-large",
        "too-many-servers" => "mcp.test.refused.too-many-servers",
        _ => return None,
    })
}

/// The state line of a test result: its label and tone; a deadline that passed
/// reads as no answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct McpTestStateView {
    pub key: &'static str,
    pub tone: McpStateTone,
}

pub fn mcp_test_state_view(state: McpTestState, timed_out: bool) -> McpTestStateView {
    if timed_out {
        return McpTestStateView { key: "mcp.test.state.timedOut", tone: McpStateTone::Error };
    }
    McpTestStateView { key: mcp_test_state_key(state), tone: mcp_row_state_tone(state.row_state()) }
}

/// `MCP_TEST_STATE_KEYS`.
pub fn mcp_test_state_key(state: McpTestState) -> &'static str {
    match state {
        McpTestState::Connected => "mcp.test.state.connected",
        McpTestState::NeedsAuth => "mcp.test.state.needs-auth",
        McpTestState::Failed => "mcp.test.state.failed",
    }
}

/// `mcpTestSummaryKey`: the sentence after the state, in a sign-in's words
/// when the connection followed one.
pub fn mcp_test_summary_key(state: McpTestState, timed_out: bool, after_sign_in: bool) -> &'static str {
    if timed_out {
        return if after_sign_in {
            "mcp.signIn.summary.timedOut"
        } else {
            "mcp.test.summary.timedOut"
        };
    }
    match (after_sign_in, state) {
        (true, McpTestState::Connected) => "mcp.signIn.summary.connected",
        (true, McpTestState::NeedsAuth) => "mcp.signIn.summary.needs-auth",
        (true, McpTestState::Failed) => "mcp.signIn.summary.failed",
        (false, McpTestState::Connected) => "mcp.test.summary.connected",
        (false, McpTestState::NeedsAuth) => "mcp.test.summary.needs-auth",
        (false, McpTestState::Failed) => "mcp.test.summary.failed",
    }
}

/// `mcpSeconds`: milliseconds as seconds with one decimal.
pub fn mcp_seconds(ms: f64) -> String {
    let seconds = ms.max(0.0) / 1000.0;
    format!("{:.1}", seconds)
}

/// `McpTestRun`: a Test the panel started for one server.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct McpTestRun {
    pub running: bool,
    pub started_at: Option<f64>,
    pub signed_out_at: Option<f64>,
    pub response: Option<McpTestResponse>,
    pub error: Option<McpActionFailure>,
    pub queue_timed_out: bool,
    pub config_key: Option<String>,
}

/// `McpTestResponse`.
#[derive(Debug, Clone, PartialEq)]
pub struct McpTestResponse {
    pub config_key: String,
    pub name: String,
    pub scope: McpScope,
    pub result: McpTestResult,
}

/// `McpTestResult`.
#[derive(Debug, Clone, PartialEq)]
pub struct McpTestResult {
    pub state: McpTestState,
    pub tested_at: f64,
    pub queue_timed_out: bool,
    pub tools: Vec<String>,
}

/// `mcpTestRunAfter`: an answer replaces the last one unless it never left the
/// queue; a failed request keeps the last answer and says why; a test sent
/// before a Sign out that worked is dropped.
pub fn mcp_test_run_after(
    previous: Option<&McpTestRun>,
    result: Result<&McpTestResponse, &McpActionFailure>,
    pressed_config_key: Option<&str>,
) -> McpTestRun {
    let signed_out_at = previous.and_then(|previous| previous.signed_out_at);
    let started_at = previous.and_then(|previous| previous.started_at);
    if let Some(signed_out) = signed_out_at {
        if started_at.unwrap_or(0.0) <= signed_out {
            return McpTestRun { running: false, started_at, signed_out_at: Some(signed_out), ..Default::default() };
        }
    }
    let kept = previous.and_then(|previous| previous.response.clone());
    match result {
        Err(error) => McpTestRun {
            running: false,
            started_at,
            signed_out_at,
            response: kept,
            error: Some(error.clone()),
            config_key: pressed_config_key.map(str::to_string),
            ..Default::default()
        },
        Ok(response) => {
            if response.result.queue_timed_out {
                return McpTestRun {
                    running: false,
                    started_at,
                    signed_out_at,
                    response: kept,
                    queue_timed_out: true,
                    config_key: Some(response.config_key.clone()),
                    ..Default::default()
                };
            }
            McpTestRun {
                running: false,
                started_at,
                signed_out_at,
                response: Some(response.clone()),
                ..Default::default()
            }
        }
    }
}

/// `mcpTestRunAfterSignOut`: the kept answer goes; a test still running stays
/// running, and its answer is dropped when it comes.
pub fn mcp_test_run_after_sign_out(previous: Option<&McpTestRun>, now: f64) -> Option<McpTestRun> {
    let previous = previous?;
    Some(McpTestRun {
        running: previous.running,
        started_at: previous.started_at,
        signed_out_at: Some(now),
        ..Default::default()
    })
}

/// `mcpTestRunFor`: a failure or a queue timeout about another version of the
/// entry is left out.
pub fn mcp_test_run_for(run: Option<&McpTestRun>, server_config_key: Option<&str>) -> Option<McpTestRun> {
    let run = run?;
    match &run.config_key {
        None => Some(run.clone()),
        Some(config_key) if Some(config_key.as_str()) == server_config_key => Some(run.clone()),
        Some(_) => Some(McpTestRun { running: run.running, response: run.response.clone(), ..Default::default() }),
    }
}

/// `mcpTestAnswerOutdates`: whether a test's answer says the listing is out of
/// date, so the panel loads it again.
pub fn mcp_test_answer_outdates(
    result: Result<&McpTestResponse, &McpActionFailure>,
    listed_config_key: Option<&str>,
) -> bool {
    match result {
        Err(error) => error.reason.is_some() && !error.timed_out,
        Ok(response) => listed_config_key != Some(response.config_key.as_str()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn server(scope: McpScope, name: &str, enabled: bool) -> McpServerInfo {
        McpServerInfo { scope: Some(scope), name: name.to_string(), enabled, validated: true, ..Default::default() }
    }

    fn trusted_project(decision: bool) -> McpProjectInfo {
        McpProjectInfo {
            trust: Some(ProjectTrust { requires_trust: true, trusted: decision, decision: Some(decision), ..Default::default() }),
        }
    }

    #[test]
    fn mcp_config_helpers_matches_source() {
        assert_eq!(MCP_CODEMODE_SELECTION, "codemode");
        assert_eq!(MCP_SERVER_ROW_STATES.len(), 14);
        assert_eq!(MCP_OVERVIEW_TIMEOUT_MS, 15_000);
        assert_eq!(MCP_TEST_TIMEOUT_MS, 60_000);
        assert_eq!(mcp_server_key(McpScope::Global, "fs"), "global\u{0}fs");
        assert_eq!(MCP_EXPOSURE_OPTIONS[0], McpExposure::Codemode);
    }

    #[test]
    fn row_state_follows_the_file_then_the_context() {
        let mut invalid = server(McpScope::Global, "a", true);
        invalid.invalid_error = Some("bad".into());
        assert_eq!(mcp_server_row_state(&invalid, McpRowContext { mcp_available: true, project_servers_load: true }), McpServerRowState::Invalid);

        let mut password = server(McpScope::Global, "a", true);
        password.web_password_field = Some("token".into());
        assert_eq!(
            mcp_server_row_state(&password, McpRowContext { mcp_available: true, project_servers_load: true }),
            McpServerRowState::WebPassword
        );

        assert_eq!(
            mcp_server_row_state(&server(McpScope::Global, "a", false), McpRowContext { mcp_available: true, project_servers_load: true }),
            McpServerRowState::Disabled
        );
        assert_eq!(
            mcp_server_row_state(&server(McpScope::Project, "a", true), McpRowContext { mcp_available: true, project_servers_load: false }),
            McpServerRowState::NotTrusted
        );

        let mut shadowed = server(McpScope::Global, "a", true);
        shadowed.shadowed_by_project = true;
        assert_eq!(
            mcp_server_row_state(&shadowed, McpRowContext { mcp_available: true, project_servers_load: true }),
            McpServerRowState::Replaced
        );
        // The override only counts where the project file is read.
        assert_eq!(
            mcp_server_row_state(&shadowed, McpRowContext { mcp_available: true, project_servers_load: false }),
            McpServerRowState::On
        );

        let mut overridden = server(McpScope::Global, "a", true);
        overridden.overridden_by_project = true;
        assert_eq!(
            mcp_server_row_state(&overridden, McpRowContext { mcp_available: true, project_servers_load: true }),
            McpServerRowState::Overridden
        );
        assert_eq!(
            mcp_server_row_state(&server(McpScope::Global, "a", true), McpRowContext { mcp_available: false, project_servers_load: true }),
            McpServerRowState::McpOff
        );
    }

    #[test]
    fn status_states_and_labels() {
        assert_eq!(
            mcp_status_row_state(McpServerStatus::Test { state: McpTestState::Connected, tested_at: 1.0 }),
            McpServerRowState::Connected
        );
        assert_eq!(
            mcp_status_row_state(McpServerStatus::Session {
                state: McpSessionState::Disconnected,
                updated_at: 1.0,
                closed_at: Some(2.0),
            }),
            McpServerRowState::On
        );
        assert_eq!(
            mcp_status_row_state(McpServerStatus::Session {
                state: McpSessionState::NotTrusted,
                updated_at: 1.0,
                closed_at: None,
            }),
            McpServerRowState::On
        );
        assert_eq!(
            mcp_status_row_state(McpServerStatus::Session {
                state: McpSessionState::Failed,
                updated_at: 1.0,
                closed_at: None,
            }),
            McpServerRowState::Failed
        );

        let session = McpServerStatus::Session { state: McpSessionState::Connected, updated_at: 5.0, closed_at: None };
        assert_eq!(mcp_row_state_label_key(McpServerRowState::Connected, Some(&session)), "mcp.state.session.connected");
        assert_eq!(mcp_row_state_label_key(McpServerRowState::Connected, None), "mcp.state.connected");
        assert_eq!(mcp_row_state_label_key(McpServerRowState::Failed, Some(&session)), "mcp.state.session.failed");
        assert_eq!(mcp_row_state_detail_key(McpServerRowState::Disconnected), Some("mcp.stateDetail.disconnected"));
        assert_eq!(mcp_row_state_detail_key(McpServerRowState::Connected), None);
        assert_eq!(mcp_row_state_badge_key(McpServerRowState::On), None);
        assert_eq!(mcp_row_state_badge_key(McpServerRowState::McpOff), None);
        assert_eq!(mcp_row_state_badge_key(McpServerRowState::Conflict), Some("mcp.stateShort.conflict"));
    }

    #[test]
    fn tones_and_dots() {
        assert_eq!(mcp_row_state_tone(McpServerRowState::On), McpStateTone::On);
        assert_eq!(mcp_row_state_tone(McpServerRowState::Conflict), McpStateTone::Error);
        assert_eq!(mcp_row_state_tone(McpServerRowState::NeedsAuth), McpStateTone::Warning);
        assert_eq!(mcp_row_state_tone(McpServerRowState::Disabled), McpStateTone::Off);
        assert_eq!(mcp_status_dot(McpStateTone::On), McpStatusDot::Active);
        assert_eq!(mcp_status_dot(McpStateTone::Off), McpStatusDot::Inactive);
        assert_eq!(mcp_status_dot(McpStateTone::Error), McpStatusDot::Color("var(--danger)"));
        assert_eq!(mcp_status_dot(McpStateTone::Warning), McpStatusDot::Color("var(--warning)"));
    }

    #[test]
    fn status_time_and_session_view() {
        assert_eq!(mcp_status_time(McpServerStatus::Test { state: McpTestState::Failed, tested_at: 7.0 }), 7.0);
        assert_eq!(
            mcp_status_time(McpServerStatus::Session { state: McpSessionState::Connected, updated_at: 7.0, closed_at: Some(9.0) }),
            9.0
        );
        assert_eq!(
            mcp_status_time(McpServerStatus::Session { state: McpSessionState::Connected, updated_at: 7.0, closed_at: None }),
            7.0
        );
        assert_eq!(
            mcp_session_state_view(McpSessionState::Connected, Some(1.0)),
            McpSessionStateView { key: "mcp.session.state.closed", tone: McpStateTone::Off }
        );
        assert_eq!(
            mcp_session_state_view(McpSessionState::Conflict, None),
            McpSessionStateView { key: "mcp.session.state.conflict", tone: McpStateTone::Error }
        );
        assert_eq!(mcp_session_summary_key(McpSessionState::Failed, Some(1.0)), "mcp.session.summary.closed");
        assert_eq!(mcp_session_summary_key(McpSessionState::Failed, None), "mcp.session.summary.failed");
    }

    #[test]
    fn groups_counts_and_selection() {
        let files = vec![
            McpConfigFileInfo { scope: Some(McpScope::Global), path: "/g/mcp.json".into(), exists: true, ..Default::default() },
        ];
        let servers = vec![server(McpScope::Global, "a", true), server(McpScope::Global, "b", false)];
        let groups = mcp_server_groups(&files, &servers, false);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].scope, McpScope::Global);
        assert_eq!(groups[0].file.as_ref().map(|file| file.path.as_str()), Some("/g/mcp.json"));
        assert_eq!(mcp_group_counts(&groups[0].servers), (1, 2));
        assert_eq!(mcp_group_empty_key(&groups[0]), None);

        let with_project = mcp_server_groups(&files, &servers, true);
        assert_eq!(with_project.len(), 2);
        assert_eq!(with_project[0].scope, McpScope::Project);
        assert_eq!(mcp_group_empty_key(&with_project[0]), Some("mcp.group.notListed"));

        let blocked = McpServerGroup {
            scope: McpScope::Global,
            file: Some(McpConfigFileInfo {
                scope: Some(McpScope::Global),
                problems: vec![McpConfigFileProblem { reason: "unparsable".into() }],
                ..Default::default()
            }),
            servers: Vec::new(),
        };
        assert_eq!(mcp_group_empty_key(&blocked), Some("mcp.group.fileProblem"));
        let ignored = McpServerGroup {
            scope: McpScope::Global,
            file: Some(McpConfigFileInfo {
                scope: Some(McpScope::Global),
                problems: vec![McpConfigFileProblem { reason: "auto-enable-codemode-invalid".into() }],
                ..Default::default()
            }),
            servers: Vec::new(),
        };
        assert_eq!(mcp_group_empty_key(&ignored), Some("mcp.group.empty"));

        assert_eq!(mcp_empty_detail_key(2, &files), "mcp.selectItem");
        assert_eq!(mcp_empty_detail_key(0, &files), "mcp.empty");
        assert_eq!(mcp_empty_detail_key(0, &[blocked.file.clone().unwrap()]), "mcp.emptyFileProblem");

        assert_eq!(pick_mcp_selection(&groups, Some("codemode")), Some("codemode".to_string()));
        assert_eq!(pick_mcp_selection(&groups, Some("global\u{0}b")), Some("global\u{0}b".to_string()));
        assert_eq!(pick_mcp_selection(&groups, Some("gone")), Some("global\u{0}a".to_string()));
        assert_eq!(pick_mcp_selection(&[], None), None);
    }

    #[test]
    fn notices_and_trust() {
        let available = McpAvailability { available: true, ..Default::default() };
        assert_eq!(mcp_unavailable_notice(&available), None);
        let disabled = McpAvailability { available: false, reason: Some("operator-disabled".into()), ..Default::default() };
        assert_eq!(mcp_unavailable_notice(&disabled).unwrap().key, "mcp.unavailable.operator-disabled");
        let builtin = McpAvailability {
            available: false,
            reason: Some("builtin-disabled".into()),
            settings_path: Some("/s/settings.json".into()),
        };
        let notice = mcp_unavailable_notice(&builtin).unwrap();
        assert_eq!(notice.key, "mcp.unavailable.builtin-disabled");
        assert_eq!(
            notice.text(),
            "MCP is off: the extensions setting in /s/settings.json turns off builtin:mcp, so no session connects these servers."
        );
        let unknown = McpAvailability { available: false, reason: Some("builtin-disabled".into()), ..Default::default() };
        assert_eq!(mcp_unavailable_notice(&unknown).unwrap().key, "mcp.unavailable.builtin-disabled-unknown");

        let file = McpConfigFileInfo { scope: Some(McpScope::Project), path: "/p/.pi/mcp.json".into(), exists: true, ..Default::default() };
        assert_eq!(mcp_trust_notice(None, Some(&file)), None);
        let missing = McpConfigFileInfo { scope: Some(McpScope::Project), exists: false, ..Default::default() };
        assert_eq!(mcp_trust_notice(Some(&trusted_project(true)), Some(&missing)), None);

        let untrusted = trusted_project(false);
        let notice = mcp_trust_notice(Some(&untrusted), Some(&file)).unwrap();
        assert_eq!(notice.kind, McpTrustKind::Untrusted);
        assert_eq!(notice.notice.key, "mcp.trust.untrusted");

        let inherited = McpProjectInfo {
            trust: Some(ProjectTrust {
                requires_trust: true,
                trusted: true,
                decision: Some(true),
                inherited: true,
                decision_path: Some("/work".into()),
            }),
        };
        let notice = mcp_trust_notice(Some(&inherited), Some(&file)).unwrap();
        assert_eq!(notice.kind, McpTrustKind::Inherited);
        assert_eq!(notice.notice.params[0].1, "/work");
        assert_eq!(mcp_trust_notice(Some(&trusted_project(true)), Some(&file)), None);
        assert!(mcp_project_trustable(Some(&untrusted)));
        assert!(!mcp_project_trustable(Some(&trusted_project(true))));
        assert!(!mcp_project_trustable(None));
    }

    #[test]
    fn file_problems_put_the_global_file_first() {
        let project = McpConfigFileInfo {
            scope: Some(McpScope::Project),
            problems: vec![McpConfigFileProblem { reason: "link-dangling".into() }],
            ..Default::default()
        };
        let global = McpConfigFileInfo {
            scope: Some(McpScope::Global),
            problems: vec![McpConfigFileProblem { reason: "unparsable".into() }],
            ..Default::default()
        };
        let problems = mcp_file_problems(&[project, global]);
        assert_eq!(problems.len(), 2);
        assert_eq!(problems[0].1.reason, "unparsable");
        assert_eq!(problems[1].1.reason, "link-dangling");
    }

    #[test]
    fn auto_enable_and_codemode_preference() {
        let files = vec![
            McpConfigFileInfo { scope: Some(McpScope::Project), path: "/p".into(), auto_enable_codemode: Some(false), ..Default::default() },
            McpConfigFileInfo { scope: Some(McpScope::Global), path: "/g".into(), auto_enable_codemode: Some(true), ..Default::default() },
        ];
        // The project file only counts where a session reads it.
        let read = mcp_effective_auto_enable_codemode(&files, Some(&trusted_project(true)));
        assert_eq!(read, McpAutoEnableCodemode::False { path: "/p".into() });
        assert!(!read.value());
        let unread = mcp_effective_auto_enable_codemode(&files, Some(&trusted_project(false)));
        assert_eq!(unread, McpAutoEnableCodemode::True { path: Some("/g".into()) });
        assert!(unread.value());
        assert_eq!(
            mcp_effective_auto_enable_codemode(&[], None),
            McpAutoEnableCodemode::True { path: None }
        );

        let mut codemode = McpCodemodeInfo { preference: Some(McpCodemodePreference::Automatic), ..Default::default() };
        assert_eq!(mcp_effective_codemode_preference(&codemode), Some(McpCodemodePreference::Automatic));
        codemode.project_override = Some(CodemodeProjectOverride {
            preference: McpCodemodePreference::Always,
            settings_path: "/p/.pi/settings.json".into(),
        });
        assert_eq!(mcp_effective_codemode_preference(&codemode), Some(McpCodemodePreference::Always));
        let stored = with_mcp_codemode_preference(&codemode, McpCodemodePreference::Automatic);
        assert_eq!(stored.preference, Some(McpCodemodePreference::Automatic));
        assert_eq!(stored.preference_error, None);
    }

    #[test]
    fn codemode_notices() {
        let mut codemode = McpCodemodeInfo { preference: Some(McpCodemodePreference::Automatic), ..Default::default() };
        let auto_off = McpAutoEnableCodemode::False { path: "/g".into() };
        assert_eq!(mcp_codemode_reach_notice(&codemode, &auto_off).unwrap().key, "mcp.exposure.autoEnableOff");
        let auto_on = McpAutoEnableCodemode::True { path: None };
        assert_eq!(mcp_codemode_reach_notice(&codemode, &auto_on), None);
        assert_eq!(
            mcp_codemode_automatic_notice(&codemode, &auto_off).unwrap().key,
            "mcp.codemode.autoEnableOff"
        );
        assert_eq!(mcp_codemode_automatic_notice(&codemode, &auto_on), None);

        codemode.sandbox_state = Some("unavailable".into());
        assert_eq!(mcp_codemode_reach_notice(&codemode, &auto_on).unwrap().key, "mcp.exposure.sandboxUnavailable");
        assert_eq!(
            mcp_codemode_always_unavailable_notice(&codemode).unwrap().key,
            "mcp.codemode.alwaysUnavailable.sandbox"
        );
        assert_eq!(mcp_codemode_row_state(&codemode), McpCodemodeRowState::Unavailable);

        codemode.sandbox_state = None;
        codemode.builtin_disabled = true;
        codemode.builtin_settings_path = Some("/s".into());
        codemode.global_builtin_settings_path = Some("/s".into());
        assert_eq!(mcp_codemode_builtin_notice(&codemode).unwrap().key, "mcp.codemode.builtinDisabled");
        assert_eq!(mcp_codemode_reach_notice(&codemode, &auto_on).unwrap().key, "mcp.exposure.builtinDisabled");

        codemode.builtin_disabled = false;
        assert_eq!(mcp_codemode_row_state(&codemode), McpCodemodeRowState::Automatic);
        assert_eq!(mcp_codemode_state_key(McpCodemodeRowState::Unknown), "i18n.unknown");
        assert_eq!(mcp_codemode_tone(McpCodemodeRowState::Unavailable), McpStateTone::Error);
        assert_eq!(mcp_codemode_tone(McpCodemodeRowState::Unknown), McpStateTone::Off);
        assert_eq!(mcp_codemode_tone(McpCodemodeRowState::Always), McpStateTone::On);

        let override_notice = mcp_codemode_project_override_notice(&McpCodemodeInfo {
            preference: Some(McpCodemodePreference::Automatic),
            project_override: Some(CodemodeProjectOverride {
                preference: McpCodemodePreference::Always,
                settings_path: "/p/.pi/settings.json".into(),
            }),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(override_notice.key, "mcp.codemode.projectOverride.always");

        // Deferred exposure: only tool search turned off matters.
        assert_eq!(
            mcp_exposure_reach_notice(McpExposure::Deferred, &codemode, None, false, &auto_on),
            None
        );
        assert_eq!(
            mcp_exposure_reach_notice(McpExposure::Deferred, &codemode, Some("/s"), true, &auto_on)
                .unwrap()
                .key,
            "mcp.exposure.toolSearchDisabled"
        );
        assert_eq!(
            mcp_exposure_reach_notice(McpExposure::Direct, &codemode, Some("/s"), true, &auto_on),
            None
        );
    }

    #[test]
    fn mode_and_budget_drafts() {
        let mode = CodemodeModeSetting { value: CodemodeMode::On, invalid: None };
        assert!(mcp_codemode_mode_changes(&mode, CodemodeMode::Only));
        assert!(!mcp_codemode_mode_changes(&mode, CodemodeMode::On));
        let invalid_mode = CodemodeModeSetting { value: CodemodeMode::On, invalid: Some("weird".into()) };
        assert!(mcp_codemode_mode_changes(&invalid_mode, CodemodeMode::On));

        let codemode = McpCodemodeInfo { preference: Some(McpCodemodePreference::Automatic), ..Default::default() };
        let current = McpCodemodeMode {
            settings_path: "/g".into(),
            value: CodemodeMode::Only,
            invalid: Some("x".into()),
            project_override: Some(CodemodeModeOverride { value: CodemodeMode::Only, settings_path: "/p".into() }),
        };
        let notices = mcp_codemode_mode_notices(&codemode, Some(&current));
        assert_eq!(notices.len(), 3);
        assert_eq!(notices[0].key, "mcp.codemode.toolMode.invalid");
        assert_eq!(notices[1].key, "mcp.codemode.toolMode.projectOverride.only");
        assert_eq!(notices[2].key, "mcp.codemode.toolMode.automaticNote");
        assert!(mcp_codemode_mode_notices(&codemode, None).is_empty());

        let stored = with_mcp_codemode_mode(Some(&current), &mode).unwrap();
        assert_eq!(stored.value, CodemodeMode::On);
        assert_eq!(stored.invalid, None);
        assert_eq!(stored.settings_path, "/g");
        assert!(stored.project_override.is_some());
        assert_eq!(with_mcp_codemode_mode(None, &mode), None);

        let budget = McpCodemodeInlineBudget {
            settings_path: "/g".into(),
            default: 8_000.0,
            max: 40_000.0,
            value: Some(10_000.0),
            invalid: None,
            project_override: None,
        };
        assert_eq!(mcp_inline_budget_draft_of(Some(10_000.0)), "10000");
        assert_eq!(mcp_inline_budget_draft_of(None), "");
        assert_eq!(parse_mcp_inline_budget_draft("  12000 ", 40_000.0), McpInlineBudgetDraft::Value(Some(12_000.0)));
        assert_eq!(parse_mcp_inline_budget_draft("", 40_000.0), McpInlineBudgetDraft::Value(None));
        assert_eq!(parse_mcp_inline_budget_draft("1.5", 40_000.0), McpInlineBudgetDraft::Invalid);
        assert_eq!(parse_mcp_inline_budget_draft("50000", 40_000.0), McpInlineBudgetDraft::Invalid);
        assert!(mcp_inline_budget_draft_changes(&budget, McpInlineBudgetDraft::Value(Some(9_000.0))));
        assert!(!mcp_inline_budget_draft_changes(&budget, McpInlineBudgetDraft::Value(Some(10_000.0))));
        assert!(!mcp_inline_budget_draft_changes(&budget, McpInlineBudgetDraft::Value(None)));
        assert!(!mcp_inline_budget_draft_changes(&budget, McpInlineBudgetDraft::Invalid));

        let invalid_budget = McpCodemodeInlineBudget {
            invalid: Some("lots".into()),
            project_override: Some(CodemodeInlineBudgetOverride { value: None, settings_path: "/p".into() }),
            ..budget.clone()
        };
        let notices = mcp_codemode_inline_budget_notices(&invalid_budget);
        assert_eq!(notices.len(), 2);
        assert_eq!(notices[0].key, "mcp.codemode.inlineBudget.invalid");
        assert_eq!(notices[1].key, "mcp.codemode.inlineBudget.projectOverrideDefault");
        assert!(mcp_inline_budget_draft_changes(&invalid_budget, McpInlineBudgetDraft::Value(None)));

        let stored_budget = with_mcp_codemode_inline_budget(
            Some(&budget),
            &CodemodeInlineBudgetSetting { value: None, invalid: None },
        )
        .unwrap();
        assert_eq!(stored_budget.value, None);
        assert_eq!(stored_budget.default, 8_000.0);
        assert_eq!(stored_budget.max, 40_000.0);
        assert_eq!(with_mcp_codemode_inline_budget(None, &CodemodeInlineBudgetSetting { value: None, invalid: None }), None);
    }

    #[test]
    fn urls_and_load_retry() {
        assert_eq!(mcp_overview_url(None), "/api/mcp");
        assert_eq!(mcp_overview_url(Some("/work/a b")), "/api/mcp?cwd=%2Fwork%2Fa%20b");
        let refused = McpLoadResult::Failed(McpLoadFailure {
            error: "denied".into(),
            reason: Some("cwd-denied".into()),
            timed_out: false,
        });
        assert_eq!(mcp_load_retry(Some("/work"), &refused), McpLoadRetry::GlobalOnly);
        assert_eq!(mcp_load_retry(None, &refused), McpLoadRetry::Stand);
        assert_eq!(mcp_load_retry(Some("/work"), &McpLoadResult::Ok { project_error: None }), McpLoadRetry::Stand);
        let other = McpLoadResult::Failed(McpLoadFailure { error: "x".into(), reason: Some("unparsable".into()), timed_out: false });
        assert_eq!(mcp_load_retry(Some("/work"), &other), McpLoadRetry::Stand);
    }

    #[test]
    fn refusals_and_json_answers() {
        let body = RefusalBody {
            reason: Some("too-many-servers".into()),
            name: Some("fs".into()),
            names: Some(vec!["a".into(), "b".into()]),
            breadth_kind: Some("folder".into()),
            breadth_path: Some("/work".into()),
            trust_requires_trust: Some(true),
            trust_trusted: Some(false),
            trust_kept: true,
            ..Default::default()
        };
        let failure = refusal_failure(Some(&body), 409);
        assert_eq!(failure.error, "HTTP 409");
        assert_eq!(failure.reason.as_deref(), Some("too-many-servers"));
        assert_eq!(failure.name.as_deref(), Some("fs"));
        assert_eq!(failure.names.as_ref().map(|names| names.len()), Some(2));
        assert_eq!(failure.breadth, Some(("folder".to_string(), "/work".to_string())));
        assert_eq!(failure.trust, Some((true, false)));
        assert!(failure.trust_kept);

        assert_eq!(mcp_json_answer(true, 200, None, Some(7)), Ok(7));
        assert!(mcp_json_answer::<u8>(true, 200, None, None).is_err());
        assert_eq!(
            mcp_json_answer::<u8>(false, 500, None, None).unwrap_err().error,
            "HTTP 500"
        );
    }

    #[test]
    fn write_blocks_and_switches() {
        let available = McpAvailability { available: true, ..Default::default() };
        let off = McpAvailability { available: false, reason: Some("operator-disabled".into()), ..Default::default() };
        let builtin_off = McpAvailability { available: false, reason: Some("builtin-disabled".into()), ..Default::default() };
        assert!(mcp_writes_off(&off));
        assert!(!mcp_writes_off(&builtin_off));
        assert_eq!(mcp_write_block(McpScope::Global, &off, None), Some(McpWriteBlock::McpOff));
        assert_eq!(mcp_write_block(McpScope::Global, &available, None), None);
        assert_eq!(mcp_write_block(McpScope::Project, &available, None), Some(McpWriteBlock::TrustUnreadable));
        let untrusted = McpProjectInfo { trust: Some(ProjectTrust::default()) };
        assert_eq!(
            mcp_write_block(McpScope::Project, &available, Some(&untrusted)),
            Some(McpWriteBlock::ProjectUntrusted)
        );
        assert_eq!(mcp_write_block(McpScope::Project, &available, Some(&trusted_project(true))), None);
        assert_eq!(McpWriteBlock::McpOff.read_only_key(), "mcp.readOnly.mcp-off");

        assert_eq!(
            mcp_test_block(McpScope::Global, Some("bad"), true, None, &available, None),
            Some(McpTestBlock::Invalid)
        );
        assert_eq!(
            mcp_test_block(McpScope::Global, None, false, None, &available, None),
            Some(McpTestBlock::Invalid)
        );
        assert_eq!(
            mcp_test_block(McpScope::Global, None, true, Some("token"), &available, None),
            Some(McpTestBlock::WebPassword)
        );
        assert_eq!(mcp_test_block(McpScope::Global, None, true, None, &available, None), None);
        assert_eq!(
            mcp_test_block(McpScope::Global, None, true, None, &off, None),
            Some(McpTestBlock::McpOff)
        );
        assert_eq!(McpTestBlock::WebPassword.message_key(), "mcp.test.blocked.web-password");
        assert_eq!(mcp_test_refusal_key("too-large"), Some("mcp.test.refused.too-large"));
        assert_eq!(mcp_test_refusal_key("nope"), None);

        let servers = vec![
            server(McpScope::Global, "on", true),
            server(McpScope::Global, "off", false),
            McpServerInfo { scope: Some(McpScope::Global), name: "pw".into(), enabled: false, validated: true, web_password_field: Some("x".into()), ..Default::default() },
            McpServerInfo { scope: Some(McpScope::Global), name: "raw".into(), enabled: false, validated: true, not_an_object: true, ..Default::default() },
        ];
        let on = mcp_group_switch_targets(&servers, true);
        assert_eq!(on.targets.iter().map(|server| server.name.as_str()).collect::<Vec<_>>(), ["off"]);
        assert_eq!(on.kept_off, 1);
        let off_switch = mcp_group_switch_targets(&servers, false);
        assert_eq!(off_switch.targets.iter().map(|server| server.name.as_str()).collect::<Vec<_>>(), ["on"]);
        assert_eq!(off_switch.kept_off, 0);

        assert!(!mcp_group_switch_checked(&servers));
        assert!(mcp_group_switch_checked(&[server(McpScope::Global, "a", true)]));
        assert!(!mcp_group_switch_checked(&[server(McpScope::Global, "a", false)]));
        // A PI_WEB_PASSWORD entry that is off never keeps the group partial.
        let with_password_off = vec![
            server(McpScope::Global, "a", true),
            McpServerInfo { scope: Some(McpScope::Global), name: "pw".into(), enabled: false, validated: true, web_password_field: Some("x".into()), ..Default::default() },
        ];
        assert!(mcp_group_switch_checked(&with_password_off));

        assert_eq!(
            post_mcp_action_body("enable", "fs", McpScope::Global, Some("/work")),
            "{\"action\":\"enable\",\"scope\":\"global\",\"name\":\"fs\",\"cwd\":\"/work\"}"
        );
        assert_eq!(
            post_mcp_action_body("enable", "fs", McpScope::Global, None),
            "{\"action\":\"enable\",\"scope\":\"global\",\"name\":\"fs\"}"
        );
    }

    #[test]
    fn in_project_view() {
        let trusted = trusted_project(true);
        let files = vec![McpConfigFileInfo { scope: Some(McpScope::Project), exists: true, ..Default::default() }];
        let global = server(McpScope::Global, "fs", true);
        assert_eq!(mcp_in_project_view(&global, &files, &[], Some(&trusted)), Some(McpInProjectView::Switch));
        assert_eq!(mcp_in_project_view(&global, &files, &[], Some(&trusted_project(false))), None);
        assert_eq!(mcp_in_project_view(&global, &files, &[], None), None);

        let mut project_entry = server(McpScope::Project, "fs", true);
        project_entry.override_keys = vec!["enabled".into()];
        let mut overridden = global.clone();
        overridden.overridden_by_project = true;
        let view = mcp_in_project_view(&overridden, &files, &[project_entry], Some(&trusted)).unwrap();
        match view {
            McpInProjectView::Override { keys, applies, .. } => {
                assert_eq!(keys, vec!["enabled".to_string()]);
                assert!(applies);
            }
            other => panic!("override expected, got {:?}", other),
        }
        // An entry of its own with no override keys: no row.
        let plain_entry = server(McpScope::Project, "fs", true);
        assert_eq!(mcp_in_project_view(&global, &files, &[plain_entry], Some(&trusted)), None);
        // A blocking problem in the project file leaves the row out.
        let broken = vec![McpConfigFileInfo {
            scope: Some(McpScope::Project),
            problems: vec![McpConfigFileProblem { reason: "unparsable".into() }],
            ..Default::default()
        }];
        assert_eq!(mcp_in_project_view(&global, &broken, &[], Some(&trusted)), None);
    }

    #[test]
    fn test_state_words_and_runs() {
        assert_eq!(
            mcp_test_state_view(McpTestState::Connected, true),
            McpTestStateView { key: "mcp.test.state.timedOut", tone: McpStateTone::Error }
        );
        assert_eq!(mcp_test_state_view(McpTestState::NeedsAuth, false).key, "mcp.test.state.needs-auth");
        assert_eq!(
            mcp_test_state_view(McpTestState::NeedsAuth, false).tone,
            McpStateTone::Warning
        );
        assert_eq!(mcp_test_summary_key(McpTestState::Connected, false, false), "mcp.test.summary.connected");
        assert_eq!(mcp_test_summary_key(McpTestState::Connected, false, true), "mcp.signIn.summary.connected");
        assert_eq!(mcp_test_summary_key(McpTestState::Failed, true, true), "mcp.signIn.summary.timedOut");
        assert_eq!(mcp_seconds(1_234.0), "1.2");
        assert_eq!(mcp_seconds(-5.0), "0.0");

        let response = McpTestResponse {
            config_key: "k1".into(),
            name: "fs".into(),
            scope: McpScope::Global,
            result: McpTestResult { state: McpTestState::Connected, tested_at: 10.0, queue_timed_out: false, tools: vec![] },
        };
        let run = mcp_test_run_after(None, Ok(&response), Some("k1"));
        assert!(!run.running);
        assert_eq!(run.response.as_ref().map(|response| response.config_key.as_str()), Some("k1"));

        let failure = McpActionFailure { error: "nope".into(), reason: Some("server-missing".into()), ..Default::default() };
        let failed = mcp_test_run_after(Some(&run), Err(&failure), None);
        assert_eq!(failed.error.as_ref().map(|error| error.error.as_str()), Some("nope"));
        assert!(failed.response.is_some());
        assert_eq!(failed.config_key, None);

        // A test sent before a Sign out that worked is dropped.
        let mut before = run.clone();
        before.started_at = Some(5.0);
        before.signed_out_at = Some(6.0);
        let dropped = mcp_test_run_after(Some(&before), Ok(&response), Some("k1"));
        assert!(dropped.response.is_none());

        // A queue timeout keeps the last answer and says so.
        let mut queued = response.clone();
        queued.result.queue_timed_out = true;
        let queued_run = mcp_test_run_after(Some(&run), Ok(&queued), None);
        assert!(queued_run.queue_timed_out);
        assert!(queued_run.response.is_some());
        assert_eq!(queued_run.config_key.as_deref(), Some("k1"));

        let signed_out = mcp_test_run_after_sign_out(Some(&run), 20.0).unwrap();
        assert_eq!(signed_out.signed_out_at, Some(20.0));
        assert!(signed_out.response.is_none());
        assert_eq!(mcp_test_run_after_sign_out(None, 20.0), None);

        let mut other_entry = run.clone();
        other_entry.config_key = Some("k2".into());
        let kept = mcp_test_run_for(Some(&other_entry), Some("k1")).unwrap();
        assert!(kept.response.is_some());
        assert_eq!(kept.config_key, None);
        assert!(mcp_test_run_for(Some(&run), Some("k1")).unwrap().config_key.is_none());
        assert_eq!(mcp_test_run_for(None, Some("k1")), None);

        assert!(!mcp_test_answer_outdates(Ok(&response), Some("k1")));
        assert!(mcp_test_answer_outdates(Ok(&response), Some("k2")));
        assert!(mcp_test_answer_outdates(Err(&failure), Some("k1")));
        let timed_out = McpActionFailure { error: "t".into(), reason: Some("x".into()), timed_out: true, ..Default::default() };
        assert!(!mcp_test_answer_outdates(Err(&timed_out), Some("k1")));
    }
}

// ---------------------------------------------------------------------------
// `mcpStatusTimeText` and `mcpWithTestResults`.

/// `mcpStatusTimeText`: a time today is just the clock; another day adds its
/// date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpStatusTimeKind {
    /// `toLocaleTimeString(locale, { hour: "2-digit", minute: "2-digit" })`.
    Time,
    /// `toLocaleString(locale, { dateStyle: "medium", timeStyle: "short" })`.
    DateTime,
}

/// TODO(untranslated): `new Date(time)`'s local year, month and day — the
/// standard library has no local-time calendar. The caller passes whether the
/// two times fall on the same local day.
pub fn mcp_status_time_kind(same_day: bool) -> McpStatusTimeKind {
    if same_day {
        McpStatusTimeKind::Time
    } else {
        McpStatusTimeKind::DateTime
    }
}

/// `mcpStatusTimeText` with the locale's formatting supplied by the caller
/// (`Intl.DateTimeFormat` has no counterpart here).
pub fn mcp_status_time_text(same_day: bool, format: impl Fn(McpStatusTimeKind) -> String) -> String {
    format(mcp_status_time_kind(same_day))
}

/// One server's last test, as the panel keeps it.
#[derive(Debug, Clone, PartialEq)]
pub struct McpTestResultInfo {
    /// The config key the test ran against, so a test of the entry that has
    /// since been replaced does not apply.
    pub config_key: Option<String>,
    pub tested_at: f64,
    pub state: McpTestState,
    pub tool_count: usize,
}

/// `mcpWithTestResults`: a test's result becomes the server's state unless the
/// entry changed since (`configKey`) or its own status is newer than the test.
/// Nothing changes → the same list, so the panel does not re-render.
pub fn mcp_with_test_results(
    servers: &[McpServerInfo],
    runs: &[(String, McpTestResultInfo)],
) -> (Vec<McpServerInfo>, bool) {
    let mut changed = false;
    let next: Vec<McpServerInfo> = servers
        .iter()
        .map(|server| {
            let key = mcp_server_key(server.scope.unwrap_or(McpScope::Global), &server.name);
            let Some((_, result)) = runs.iter().find(|(run_key, _)| *run_key == key) else {
                return server.clone();
            };
            if result.config_key != server.config_key {
                return server.clone();
            }
            if let Some(status) = &server.status {
                if mcp_status_time(status.0.clone()) >= result.tested_at {
                    return server.clone();
                }
            }
            changed = true;
            let mut updated = server.clone();
            updated.status = Some(McpServerStatusRow(McpServerStatus::Test {
                state: result.state,
                tested_at: result.tested_at,
            }));
            updated
        })
        .collect();
    (next, changed)
}

#[cfg(test)]
mod status_time_tests {
    use super::*;

    #[test]
    fn a_time_today_is_just_the_clock() {
        assert_eq!(mcp_status_time_kind(true), McpStatusTimeKind::Time);
        assert_eq!(mcp_status_time_kind(false), McpStatusTimeKind::DateTime);
        let text = mcp_status_time_text(true, |kind| match kind {
            McpStatusTimeKind::Time => "14:05".to_string(),
            McpStatusTimeKind::DateTime => "Mar 3, 14:05".to_string(),
        });
        assert_eq!(text, "14:05");
    }

    fn server(name: &str, config_key: &str, status: Option<McpServerStatus>) -> McpServerInfo {
        McpServerInfo {
            scope: Some(McpScope::Global),
            name: name.into(),
            enabled: true,
            config_key: Some(config_key.into()),
            status: status.map(McpServerStatusRow),
            ..McpServerInfo::default()
        }
    }

    #[test]
    fn a_test_result_becomes_the_state() {
        let servers = vec![server("a", "a-key", None), server("b", "b-key", None)];
        let runs = vec![(
            mcp_server_key(McpScope::Global, "a"),
            McpTestResultInfo { config_key: Some("a-key".into()), tested_at: 100.0, state: McpTestState::Connected, tool_count: 3 },
        )];
        let (next, changed) = mcp_with_test_results(&servers, &runs);
        assert!(changed);
        assert!(matches!(next[0].status, Some(McpServerStatusRow(McpServerStatus::Test { tested_at, .. })) if tested_at == 100.0));
        // The server without a test keeps its own state.
        assert!(next[1].status.is_none());

        // A test of another entry's key does not apply.
        let stale = vec![(
            mcp_server_key(McpScope::Global, "a"),
            McpTestResultInfo { config_key: Some("other".into()), tested_at: 100.0, state: McpTestState::Connected, tool_count: 0 },
        )];
        assert!(!mcp_with_test_results(&servers, &stale).1);

        // A newer status of its own wins.
        let newer = vec![server("a", "a-key", Some(McpServerStatus::Test { state: McpTestState::Failed, tested_at: 200.0 }))];
        assert!(!mcp_with_test_results(&newer, &runs).1);

        // An older one is replaced.
        let older = vec![server("a", "a-key", Some(McpServerStatus::Test { state: McpTestState::Failed, tested_at: 50.0 }))];
        assert!(mcp_with_test_results(&older, &runs).1);

        // No runs at all: nothing changes.
        assert!(!mcp_with_test_results(&servers, &[]).1);
    }
}

#[cfg(test)]
mod mcp_config_helpers_depth_tests {
    use super::*;

    #[test]
    fn keys_timeouts_and_exposure_labels_match_the_source() {
        assert_eq!(MCP_OVERVIEW_TIMEOUT_MS, 15_000);
        assert_eq!(MCP_ACTION_TIMEOUT_MS, 15_000);
        assert_eq!(MCP_CODEMODE_SAVE_TIMEOUT_MS, 15_000);
        assert_eq!(MCP_TEST_TIMEOUT_MS, 60_000);
        assert_eq!(mcp_server_key(McpScope::Global, "docs"), "global\0docs");
        assert_eq!(mcp_server_key(McpScope::Project, "docs"), "project\0docs");
        for exposure in MCP_EXPOSURE_OPTIONS {
            assert!(mcp_exposure_key(exposure).starts_with("mcp.exposure."));
            assert!(mcp_exposure_short_key(exposure).starts_with("mcp.exposureShort."));
        }
        assert_eq!(mcp_exposure_key(McpExposure::Direct), "mcp.exposure.direct");
        assert_eq!(mcp_exposure_short_key(McpExposure::Hidden), "mcp.exposureShort.hidden");
    }

    #[test]
    fn grouping_empty_states_and_selection() {
        assert_eq!(mcp_group_counts(&[]), (0, 0));
        let groups = mcp_server_groups(&[], &[], false);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].scope, McpScope::Global);
        assert_eq!(mcp_group_empty_key(&groups[0]), Some("mcp.group.notListed"));
        assert_eq!(mcp_empty_detail_key(0, &[]), "mcp.empty");
        assert_eq!(mcp_empty_detail_key(1, &[]), "mcp.selectItem");
        assert_eq!(pick_mcp_selection(&groups, None), None);
        assert_eq!(
            pick_mcp_selection(&groups, Some(MCP_CODEMODE_SELECTION)),
            Some(MCP_CODEMODE_SELECTION.to_string())
        );
        assert_eq!(pick_mcp_selection(&groups, Some("gone")), None);
        assert_eq!(mcp_project_servers_load(None), false);
        assert_eq!(mcp_row_context(true, None).project_servers_load, false);
        assert_eq!(mcp_row_context(false, None).mcp_available, false);
    }

    #[test]
    fn status_dots_and_row_label_lookup() {
        assert_eq!(mcp_status_dot(McpStateTone::On), McpStatusDot::Active);
        assert_eq!(mcp_status_dot(McpStateTone::Off), McpStatusDot::Inactive);
        assert_eq!(mcp_status_dot(McpStateTone::Error), McpStatusDot::Color("var(--danger)"));
        assert_eq!(mcp_row_state_tone(McpServerRowState::Connected), McpStateTone::On);
        assert_eq!(mcp_row_state_tone(McpServerRowState::Failed), McpStateTone::Error);
        assert_eq!(mcp_row_state_tone(McpServerRowState::NeedsAuth), McpStateTone::Warning);
        assert_eq!(mcp_row_state_label_key_for(McpServerRowState::On), "mcp.state.on");
        assert_eq!(mcp_row_state_label_key_for(McpServerRowState::McpOff), "mcp.state.mcp-off");
        assert_eq!(mcp_row_state_detail_key(McpServerRowState::On), None);
    }
}

/// `loadMcpOverview`'s composition (`loadWithin`): the first answer stands
/// unless the project folder was refused, in which case the global file is
/// read again and a good answer carries the refusal as `projectError`.
/// `request` is `requestMcpOverview(cwd)`; the deadline wrapper is the
/// caller's, with `mcp_overview_timeout` as its answer.
pub fn load_mcp_overview(
    cwd: Option<&str>,
    request: &dyn Fn(Option<&str>) -> McpLoadResult,
) -> McpLoadResult {
    let first = request(cwd);
    if mcp_load_retry(cwd, &first) == McpLoadRetry::Stand {
        return first;
    }
    let McpLoadResult::Failed(project_error) = first else {
        return first;
    };
    match request(None) {
        McpLoadResult::Ok { .. } => McpLoadResult::Ok {
            project_error: Some(project_error),
        },
        failed => failed,
    }
}

/// The deadline answer of `loadMcpOverview`.
pub fn mcp_overview_timeout(timeout_ms: u64) -> McpLoadFailure {
    McpLoadFailure {
        error: format!("GET /api/mcp did not answer within {} ms", timeout_ms),
        reason: None,
        timed_out: true,
    }
}

/// The deadline answer of the codemode saves.
pub fn mcp_codemode_save_timeout(timeout_ms: u64) -> McpLoadFailure {
    McpLoadFailure {
        error: format!(
            "PUT /api/tools/settings did not answer within {} ms",
            timeout_ms
        ),
        reason: None,
        timed_out: true,
    }
}

/// `McpCodemodeSaveResult`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpCodemodeSaveResult {
    Ok(McpCodemodePreference),
    Failed(McpLoadFailure),
}

/// `saveMcpCodemodePreference`: one change, answered with the value the
/// route read back. `request` sends `{ codemode: preference }` and picks
/// the stored preference from the answer (`isCodemodePreferenceValue`).
pub fn save_mcp_codemode_preference(
    preference: McpCodemodePreference,
    request: &dyn Fn(McpCodemodePreference) -> Result<McpCodemodePreference, McpLoadFailure>,
) -> McpCodemodeSaveResult {
    match request(preference) {
        Ok(stored) => McpCodemodeSaveResult::Ok(stored),
        Err(failure) => McpCodemodeSaveResult::Failed(failure),
    }
}

/// `McpCodemodeModeSaveResult`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpCodemodeModeSaveResult {
    Ok(CodemodeModeSetting),
    Failed(McpLoadFailure),
}

/// `saveMcpCodemodeMode`: sends `{ codemodeMode: mode }`, answered with the
/// stored setting.
pub fn save_mcp_codemode_mode(
    mode: CodemodeMode,
    request: &dyn Fn(CodemodeMode) -> Result<CodemodeModeSetting, McpLoadFailure>,
) -> McpCodemodeModeSaveResult {
    match request(mode) {
        Ok(stored) => McpCodemodeModeSaveResult::Ok(stored),
        Err(failure) => McpCodemodeModeSaveResult::Failed(failure),
    }
}

/// `McpCodemodeInlineBudgetSaveResult`.
#[derive(Debug, Clone, PartialEq)]
pub enum McpCodemodeInlineBudgetSaveResult {
    Ok(CodemodeInlineBudgetSetting),
    Failed(McpLoadFailure),
}

/// `saveMcpCodemodeInlineBudget`: sends `{ codemodeInlineBudget: budget }`
/// (null removes it), answered with the stored setting.
pub fn save_mcp_codemode_inline_budget(
    budget: Option<f64>,
    request: &dyn Fn(Option<f64>) -> Result<CodemodeInlineBudgetSetting, McpLoadFailure>,
) -> McpCodemodeInlineBudgetSaveResult {
    match request(budget) {
        Ok(stored) => McpCodemodeInlineBudgetSaveResult::Ok(stored),
        Err(failure) => McpCodemodeInlineBudgetSaveResult::Failed(failure),
    }
}

#[cfg(test)]
mod mcp_config_helpers_depth2_tests {
    use super::*;

    fn failure(reason: &str) -> McpLoadResult {
        McpLoadResult::Failed(McpLoadFailure {
            error: "no".to_string(),
            reason: Some(reason.to_string()),
            timed_out: false,
        })
    }

    #[test]
    fn overview_falls_back_to_global_on_cwd_refusal() {
        // Refused folder: global answer carries the project error.
        let result = load_mcp_overview(Some("/gone"), &|cwd| match cwd {
            Some(_) => failure("cwd-invalid"),
            None => McpLoadResult::Ok { project_error: None },
        });
        match result {
            McpLoadResult::Ok { project_error } => {
                assert_eq!(project_error.unwrap().reason.as_deref(), Some("cwd-invalid"));
            }
            other => panic!("{:?}", other),
        }
        // Other failures stand; no second request.
        let result = load_mcp_overview(Some("/x"), &|cwd| {
            assert!(cwd.is_some());
            failure("mcp-off")
        });
        assert!(matches!(result, McpLoadResult::Failed(_)));
        // Global failure replaces the project refusal.
        let result = load_mcp_overview(Some("/gone"), &|cwd| match cwd {
            Some(_) => failure("cwd-denied"),
            None => failure("mcp-off"),
        });
        match result {
            McpLoadResult::Failed(f) => assert_eq!(f.reason.as_deref(), Some("mcp-off")),
            other => panic!("{:?}", other),
        }
        assert_eq!(
            mcp_overview_timeout(15_000).error,
            "GET /api/mcp did not answer within 15000 ms"
        );
        assert_eq!(
            mcp_codemode_save_timeout(15_000).error,
            "PUT /api/tools/settings did not answer within 15000 ms"
        );
    }

    #[test]
    fn codemode_saves_answer_with_the_stored_value() {
        let saved = save_mcp_codemode_preference(McpCodemodePreference::Always, &|_| {
            Ok(McpCodemodePreference::Automatic)
        });
        assert_eq!(saved, McpCodemodeSaveResult::Ok(McpCodemodePreference::Automatic));
        let saved = save_mcp_codemode_mode(CodemodeMode::Only, &|mode| {
            Ok(CodemodeModeSetting { value: mode, invalid: None })
        });
        assert!(matches!(saved, McpCodemodeModeSaveResult::Ok(_)));
        let saved = save_mcp_codemode_inline_budget(None, &|budget| {
            Ok(CodemodeInlineBudgetSetting { value: budget, invalid: None })
        });
        match saved {
            McpCodemodeInlineBudgetSaveResult::Ok(setting) => assert_eq!(setting.value, None),
            other => panic!("{:?}", other),
        }
    }
}
