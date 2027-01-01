//! Translated from pi-web components/AppShell.tsx, function by function: the
//! top-bar constants (`TOP_BAR_ICON_BUTTON_SIZE`, `AGENT_PANEL_WIDTH`,
//! `READ_ONLY_TOOL_NAMES`, `TOOL_END_REFRESH_MS`), `SessionCopyField` and
//! `AutoNameStatus`, the agents button's label and badge, the auto-name
//! button's four states, `handleToolEnd`'s read-only skip and its one-a-second
//! refresh, `sidebarOpenAtBreakpoint`/`toggleSidebarOpen`/`sidebarSearchQuery`
//! wiring, the sidebar's settle timer, the top panel's position (the Agents
//! switcher takes the strip's place), the session-stats button's colours and
//! texts (context percent, tooltip parts, cache hit rate), the session-info
//! rows, the panel tab list (file, terminal, agent, long-lived UI tabs in the
//! saved order), the kept file tabs, `handleCloseFileTab`'s three kinds, the
//! long-lived UI tab opens and closes, the right panel's replacement tab, the
//! window title, `showsProjectPlaceholder` inputs, and the top bar itself.
//!
//! `useSyncExternalStore`, `next/dynamic`, `useRouter`/`useSearchParams`, the
//! `style` objects and `<svg>` bodies), the `fetch` calls (`/api/cwd/validate`,
//! `/api/sessions`, `/api/project-trust`, `/api/sessions/{id}/auto-name`,
//! `/api/sessions/{id}/export`), `sessionStorage`/`localStorage`,
//! `ResizeObserver`, `MutationObserver`, `Notification`/Web Push, `requestAnimationFrame`,
//! `window.confirm` and `window.open`. Their decisions are the functions below;
//! the effects they feed are state the integrator wires.
//!
//! `lib/session-family.ts` (`getSessionFamily`, `getAgentStripMembers`) and
//! `lib/sidebar-open.ts` (`sidebarSearchQuery`) live in other lines' files;
//! the parts this file reads are translated here with a `NOTE(integration)`,
//! as are `lib/panel-layout.ts`'s `getLastSettingsSection` input and
//! `lib/initial-navigation.ts`'s `withTabOpen`.

use cpui::Ui;

use crate::app::Shell;
use crate::lib::agent_strip_lock::AGENT_STRIP_LOCK_STORAGE_KEY;
use crate::lib::file_paths::get_file_name;
use crate::lib::panel_layout::layout;
use crate::lib::panel_tab_order::panel_tab_after_closing;
use crate::lib::session_stats_format::{format_compact_count, format_cost_short};
use crate::lib::settings_navigation::settings_section_requires_project;
use crate::lib::sidebar_open::{sidebar_open_at_breakpoint, toggle_sidebar_open, SidebarOpenState};
use crate::lib::tool_presets::PRESET_READ_ONLY;
use crate::lib::top_panel_dismiss::TopPanel;
use crate::theme::{self, c};

pub const MODULE: &str = "components/AppShell.tsx";

/// `app/globals.css`: 36px, 44px on a phone or touch screen.
pub const TOP_BAR_ICON_BUTTON_SIZE: &str = "var(--top-bar-height)";
pub const AGENT_PANEL_WIDTH: f64 = 420.0;
/// pi's built-in tools that never change a file; any other tool may (#1144).
pub const READ_ONLY_TOOL_NAMES: [&str; 4] = PRESET_READ_ONLY;
pub const TOOL_END_REFRESH_MS: u64 = 1000;
/// The "Copied" flash on a session-info row.
pub const SESSION_COPY_RESET_MS: u64 = 1400;
/// The auto-name button's success and failure flashes.
pub const AUTO_NAME_SUCCESS_RESET_MS: u64 = 1800;
pub const AUTO_NAME_ERROR_RESET_MS: u64 = 5000;
/// The first fresh composer's draft id (`useState("initial")`).
pub const INITIAL_NEW_SESSION_DRAFT_ID: &str = "initial";

// ── Shapes ──

/// `type SessionCopyField`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionCopyField {
    File,
    Id,
    ProjectDir,
    GitBranch,
    GitWorktree,
}

impl SessionCopyField {
    /// `copyTitleKey`: the tooltip while the value is not copied yet.
    pub fn copy_title_key(self) -> &'static str {
        match self {
            Self::File => "session.copyFile",
            Self::Id => "session.copyId",
            Self::ProjectDir => "session.copyProjectDir",
            Self::GitBranch => "session.copyGitBranch",
            Self::GitWorktree => "session.copyGitWorktree",
        }
    }
}

/// `type AutoNameStatus`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AutoNameStatus {
    Idle,
    Naming,
    Success,
    Error(String),
}

pub type Translate<'a> = &'a dyn Fn(&str, &[(&str, &str)]) -> String;

// ── Top bar buttons ──

/// `agentsButtonLabel`: while any subagent runs, how many; else the plain title.
pub fn agents_button_label(badge: Option<(usize, bool)>, t: Translate) -> String {
    match badge {
        Some((count, true)) => t(
            "agentSwitcher.titleRunning",
            &[("count", &count.to_string())],
        ),
        _ => t("agentSwitcher.title", &[]),
    }
}

/// `moreControlsLabel`: the phone's More button says Close while its menu is open.
pub fn more_controls_label(more_open: bool, t: Translate) -> String {
    if more_open {
        t("chat.close", &[])
    } else {
        t("chat.moreControls", &[])
    }
}

/// `handleToolEnd`'s guard: the read-only tools never refresh the tree, and a
/// pending refresh absorbs the next tool.
pub fn should_refresh_after_tool(tool_name: &str, refresh_pending: bool) -> bool {
    !READ_ONLY_TOOL_NAMES.contains(&tool_name) && !refresh_pending
}

// ── Auto-name button ──

/// `hasMessages` for the auto-name button: the stats' user messages, or the
/// session file's own count once a compaction dropped the user turns.
pub fn has_messages_for_auto_name(user_messages: u64, session_message_count: u64) -> bool {
    user_messages > 0 || session_message_count > 0
}

/// The button's `disabled`: no session, a transient one, nothing to name, or
/// a request already in flight.
pub fn auto_name_disabled(
    has_session: bool,
    transient: bool,
    has_messages: bool,
    naming: bool,
) -> bool {
    !has_session || transient || !has_messages || naming
}

/// The button's `label` (its visible text and `aria-label`).
pub fn auto_name_label(status: &AutoNameStatus, t: Translate) -> String {
    match status {
        AutoNameStatus::Naming => t("title.generating", &[]),
        AutoNameStatus::Success => t("title.updated", &[]),
        AutoNameStatus::Error(_) => t("title.failed", &[]),
        AutoNameStatus::Idle => t("title.generate", &[]),
    }
}

/// The button's `title`: why it cannot run, or what it will do.
pub fn auto_name_title(
    has_session: bool,
    transient: bool,
    has_messages: bool,
    status: &AutoNameStatus,
    t: Translate,
) -> String {
    if !has_session || transient {
        t("title.unsaved", &[])
    } else if !has_messages {
        t("title.noMessages", &[])
    } else if let AutoNameStatus::Error(message) = status {
        message.clone()
    } else {
        t("title.generateSession", &[])
    }
}

/// The button's colour: the failure reason, the success flash, the disabled
/// dim, or the resting muted text.
pub fn auto_name_text_color(status: &AutoNameStatus, disabled: bool) -> u32 {
    match status {
        AutoNameStatus::Error(_) => theme::DANGER(),
        AutoNameStatus::Success => theme::ACCENT(),
        _ if disabled => theme::DIM(),
        _ => theme::MUTED(),
    }
}

/// The button's `opacity`: a disabled button dims, unless it is the spinner of
/// a request already running.
pub fn auto_name_opacity(disabled: bool, naming: bool) -> f32 {
    if disabled && !naming {
        0.45
    } else {
        1.0
    }
}

// ── Sidebar ──

/// `sidebarSearchQuery`: the query that says whether this tab's sidebar is
/// closed, or `None` when the query already says it.
///
/// NOTE(integration): belongs in `src/lib/sidebar_open.rs` (another line's
/// file). `URLSearchParams` keeps the other parameters in order and appends a
/// new one; `sidebar=open` and any other value read as open, so only
/// `collapsed` counts here too.
pub fn sidebar_search_query(search: &str, open: bool) -> Option<String> {
    let params: Vec<&str> = search
        .trim_start_matches('?')
        .split('&')
        .filter(|part| !part.is_empty())
        .collect();
    let stored = params.iter().find_map(|part| {
        let mut split = part.splitn(2, '=');
        let key = split.next().unwrap_or("");
        let value = split.next().unwrap_or("");
        (key == "sidebar").then_some(value)
    });
    let query_says_open = stored != Some("collapsed");
    if open == query_says_open {
        return None;
    }
    let kept: Vec<&str> = params
        .iter()
        .copied()
        .filter(|part| {
            let key = part.split('=').next().unwrap_or("");
            key != "sidebar"
        })
        .collect();
    if open {
        Some(kept.join("&"))
    } else {
        Some(
            kept.into_iter()
                .chain(["sidebar=collapsed"])
                .collect::<Vec<&str>>()
                .join("&"),
        )
    }
}

/// `sidebarSettled`: a closing sidebar keeps drawing until its slide is over
/// (`SIDEBAR_SETTLE_MS`), then CSS stops rendering its contents. Opening it
/// clears the flag in the same commit, so the panel never paints empty.
pub fn sidebar_settle_action(open: bool) -> SidebarSettle {
    if open {
        SidebarSettle::Clear
    } else {
        SidebarSettle::After(crate::lib::sidebar_open::SIDEBAR_SETTLE_MS)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarSettle {
    Clear,
    After(u64),
}

/// `handleSidebarToggle`: the button flips the shown state and remembers the
/// desktop choice; a phone's drawer never writes it back.
pub fn sidebar_toggle_state(open: bool, desktop_open: bool, is_mobile: bool) -> SidebarOpenState {
    toggle_sidebar_open(SidebarOpenState { open, desktop_open }, is_mobile)
}

/// The state after the breakpoint resolves: a phone's drawer starts closed, a
/// desktop gets the remembered preference back.
pub fn sidebar_open_for_breakpoint(is_mobile: bool, desktop_open: bool) -> bool {
    sidebar_open_at_breakpoint(is_mobile, desktop_open)
}

/// The agent strip's lock after its padlock: the new value, written back as
/// the storage pair it saves. Unlocking on the main agent takes the strip and
/// its padlock off the page, and the Agents button takes focus back.
pub fn toggle_agent_strip_lock(locked: bool) -> (bool, (&'static str, bool)) {
    let next = !locked;
    (next, (AGENT_STRIP_LOCK_STORAGE_KEY, next))
}

/// The lock as stored: a browser that stored nothing shows the strip unlocked.
pub fn agent_strip_locked_from(stored: Option<bool>) -> bool {
    stored.unwrap_or(false)
}

// ── Top panels ──

/// The rectangle the bar reports (`getBoundingClientRect`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BarRect {
    pub top: f64,
    pub left: f64,
    pub width: f64,
    pub height: f64,
}

impl BarRect {
    pub fn bottom(self) -> f64 {
        self.top + self.height
    }
}

/// Where the open dropdown goes: the Agents switcher takes the place of the
/// strip, which keeps its room under it, so it starts at the strip's top (or
/// the bar's bottom when no strip shows) and is at most `AGENT_PANEL_WIDTH`
/// wide; every other panel drops from the bar's bottom edge, bar-wide.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TopPanelPos {
    pub top: f64,
    pub left: f64,
    pub width: f64,
}

pub fn top_panel_position(
    panel: TopPanel,
    bar: BarRect,
    agent_strip_top: Option<f64>,
) -> TopPanelPos {
    if panel == TopPanel::Agents {
        return TopPanelPos {
            top: agent_strip_top.unwrap_or_else(|| bar.bottom()),
            left: bar.left,
            width: AGENT_PANEL_WIDTH.min(bar.width),
        };
    }
    TopPanelPos {
        top: bar.bottom(),
        left: bar.left,
        width: bar.width,
    }
}

/// `toggleTopPanel`: the same panel again closes it; on a phone the drawer
/// steps aside, and a narrow phone's More menu reopens under the panel's own
/// button (`keepMobileToolbarOpen`).
pub fn toggle_top_panel(
    current: Option<TopPanel>,
    panel: TopPanel,
    is_mobile: bool,
    is_narrow_mobile: bool,
    keep_mobile_toolbar_open: bool,
) -> TopPanelToggle {
    TopPanelToggle {
        close_sidebar: is_mobile,
        panel: if current == Some(panel) {
            None
        } else {
            Some(panel)
        },
        open_mobile_more: is_mobile && is_narrow_mobile && keep_mobile_toolbar_open,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TopPanelToggle {
    pub close_sidebar: bool,
    pub panel: Option<TopPanel>,
    pub open_mobile_more: bool,
}

/// `handleSystemInfoToggle`: opening the System prompt or Tools panel loads
/// the chat's system information once; closing it loads nothing.
pub fn system_info_toggle_loads(current: Option<TopPanel>, panel: TopPanel) -> bool {
    current != Some(panel)
}

/// The panels the app closes when what they show goes away: Branches without a
/// branch tree, Agents without a family, and every panel when the file panel
/// takes the whole width. Debug stays: it follows whichever session is shown.
pub fn panel_closed_by(panel: Option<TopPanel>, gone: TopPanel) -> Option<TopPanel> {
    if panel == Some(gone) {
        None
    } else {
        panel
    }
}

/// The phone's full-screen minimap and the other phone panels never stack.
pub fn mobile_minimap_stays_open(
    sidebar_open: bool,
    right_panel_open: bool,
    active_top_panel: Option<TopPanel>,
    mobile_more_open: bool,
) -> bool {
    !(sidebar_open || right_panel_open || active_top_panel.is_some() || mobile_more_open)
}

/// A session switch (a new `sessionKey`) empties the toolbar in the same
/// render, before the old chat's unmount withdraws its feed.
pub fn toolbar_feed_for(entry_key: Option<usize>, session_key: usize) -> Option<usize> {
    entry_key.filter(|key| *key == session_key)
}

/// `rightPanelFullWidth`: open, expanded, and not on a phone.
pub fn right_panel_full_width(open: bool, expanded: bool, is_mobile: bool) -> bool {
    open && expanded && !is_mobile
}

/// Opening the right panel reclamps both resized panels; a closed one leaves
/// their widths alone.
pub fn reclamps_on_open(right_panel_open: bool) -> bool {
    right_panel_open
}

// ── Session stats button ──

/// `sessionStats.tokens` as the button reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct StatsTokens {
    pub input: u64,
    pub output: u64,
    pub cache_read: u64,
    pub cache_write: u64,
    pub total: u64,
}

/// `contextUsage`, from the toolbar feed or the session stats.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct ContextUsage {
    pub percent: Option<f64>,
    pub context_window: i64,
}

/// The part of `sessionStats` the info panel and the stats button read.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct SessionStatsView {
    pub tokens: StatsTokens,
    pub cost: f64,
    pub user_messages: u64,
    pub assistant_messages: u64,
    pub tool_calls: u64,
    pub tool_results: u64,
    pub total_messages: u64,
    pub total_active_ms: f64,
    pub session_id: String,
    pub session_file: Option<String>,
    pub session_name: Option<String>,
    pub context_usage: Option<ContextUsage>,
}

/// The context percentage's colour: over 90 % the window is nearly full, over
/// 70 % it is worth watching.
pub fn context_percent_color(percent: Option<f64>) -> u32 {
    match percent {
        Some(value) if value > 90.0 => theme::DANGER(),
        Some(value) if value > 70.0 => theme::AMBER(),
        _ => theme::MUTED(),
    }
}

/// The desktop's context text: `42% / 1.0M`, or `? / 1.0M` while the reader
/// has no percentage.
pub fn desktop_context_text(usage: &ContextUsage) -> String {
    let window = format_compact_count(usage.context_window as f64);
    match usage.percent {
        Some(percent) => format!("{:.0}% / {window}", percent),
        None => format!("? / {window}"),
    }
}

/// The phone's context text: the percentage alone, or nothing.
pub fn mobile_context_text(usage: &ContextUsage) -> Option<String> {
    usage.percent.map(|percent| format!("{percent:.0}%"))
}

/// `hasMobileValues`: whether the phone's stats button has anything to show.
pub fn stats_has_mobile_values(
    tokens: Option<&StatsTokens>,
    cost_text: Option<&str>,
    mobile_context: Option<&str>,
) -> bool {
    let tokens = tokens.filter(|tokens| tokens.input > 0 || tokens.output > 0);
    tokens.is_some() || cost_text.is_some() || mobile_context.is_some()
}

/// The stats button's tooltip: its parts joined by two spaces and a bar.
pub fn session_stats_tooltip(
    stats: &SessionStatsView,
    usage: Option<&ContextUsage>,
    t: Translate,
    format_number: &dyn Fn(u64) -> String,
) -> String {
    let mut parts: Vec<String> = Vec::new();
    let tokens = stats.tokens;
    if tokens.input > 0 || tokens.output > 0 || tokens.cache_read > 0 || tokens.cache_write > 0 {
        parts.push(format!(
            "{}: {}",
            t("session.input", &[]),
            format_number(tokens.input)
        ));
        parts.push(format!(
            "{}: {}",
            t("session.output", &[]),
            format_number(tokens.output)
        ));
        parts.push(format!(
            "{}: {}",
            t("session.cacheRead", &[]),
            format_number(tokens.cache_read)
        ));
        parts.push(format!(
            "{}: {}",
            t("session.cacheWrite", &[]),
            format_number(tokens.cache_write)
        ));
        if stats.cost > 0.0 {
            parts.push(format!("{}: ${:.4}", t("session.cost", &[]), stats.cost));
        }
    }
    if let Some(usage) = usage.filter(|usage| usage.context_window > 0) {
        let percent = match usage.percent {
            Some(percent) => format!("{percent:.1}%"),
            None => "?".to_string(),
        };
        parts.push(format!(
            "{}: {} / {}",
            t("session.context", &[]),
            percent,
            format_number(usage.context_window as u64)
        ));
    }
    parts.join("  |  ")
}

/// The stats button's own `title`: the tooltip, or the panel's name.
pub fn stats_button_title(tooltip: &str, t: Translate) -> String {
    if tooltip.is_empty() {
        t("session.title", &[])
    } else {
        tooltip.to_string()
    }
}

/// `renderSessionStatsButton`'s first line: a desktop bar shows nothing
/// without a chat, and nothing while neither stats nor a context window exist.
pub fn shows_session_stats_button(
    mobile: bool,
    show_chat: bool,
    has_stats: bool,
    has_context_usage: bool,
) -> bool {
    if !mobile && (!show_chat || (!has_stats && !has_context_usage)) {
        return false;
    }
    true
}

/// The phone's stats button hides under the More menu; the desktop never does.
pub fn stats_button_covered(mobile: bool, is_narrow_mobile: bool, more_open: bool) -> bool {
    mobile && is_narrow_mobile && more_open
}

// ── Session info panel ──

/// One row of the info panel: its label, its value, and the field a copy
/// button writes (`None` when the value cannot be copied).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InfoRow {
    pub label: String,
    pub value: String,
    pub copy_field: Option<SessionCopyField>,
    /// A fork's origin: its title opens that session.
    pub opens_session: bool,
}

fn row(label: String, value: String, copy_field: Option<SessionCopyField>) -> InfoRow {
    InfoRow {
        label,
        value,
        copy_field,
        opens_session: false,
    }
}

/// The Session Info rows: the name (when the stats carry one), the file (or
/// `session.inMemory`), the id, the active time (when any), and a fork's
/// origin while that session still exists.
pub fn session_info_rows(
    stats: &SessionStatsView,
    fork_parent: Option<&str>,
    active_time: Option<&str>,
    t: Translate,
) -> Vec<InfoRow> {
    let mut rows: Vec<InfoRow> = Vec::new();
    if let Some(name) = &stats.session_name {
        rows.push(row(t("session.name", &[]), name.clone(), None));
    }
    rows.push(row(
        t("session.file", &[]),
        match &stats.session_file {
            Some(file) => file.clone(),
            None => t("session.inMemory", &[]),
        },
        Some(SessionCopyField::File),
    ));
    rows.push(row(
        t("session.id", &[]),
        stats.session_id.clone(),
        Some(SessionCopyField::Id),
    ));
    if let Some(active_time) = active_time {
        rows.push(row(
            t("session.totalActive", &[]),
            active_time.to_string(),
            None,
        ));
    }
    if let Some(parent) = fork_parent {
        let mut parent_row = row(t("session.forkedFrom", &[]), parent.to_string(), None);
        parent_row.opens_session = true;
        rows.push(parent_row);
    }
    rows
}

/// The Project Info rows: the project directory (while a session is shown),
/// the branch and the worktree path, each only when the session has it.
pub fn project_info_rows(
    cwd: Option<&str>,
    project_root: Option<&str>,
    branch: Option<&str>,
    is_worktree: bool,
    t: Translate,
) -> Vec<InfoRow> {
    let mut rows: Vec<InfoRow> = Vec::new();
    if let Some(cwd) = cwd {
        rows.push(row(
            t("session.projectDir", &[]),
            project_root.unwrap_or(cwd).to_string(),
            Some(SessionCopyField::ProjectDir),
        ));
    }
    // Without a session (`ws` in the source) there is no project to describe.
    let Some(cwd) = cwd else {
        return rows;
    };
    if let Some(branch) = branch.filter(|branch| !branch.is_empty()) {
        rows.push(row(
            t("session.gitBranch", &[]),
            branch.to_string(),
            Some(SessionCopyField::GitBranch),
        ));
    }
    if is_worktree {
        rows.push(row(
            t("session.gitWorktree", &[]),
            cwd.to_string(),
            Some(SessionCopyField::GitWorktree),
        ));
    }
    rows
}

/// The Messages rows: user, assistant, tool calls, tool results, total.
pub fn message_rows(
    stats: &SessionStatsView,
    t: Translate,
    format_number: &dyn Fn(u64) -> String,
) -> Vec<(String, String)> {
    vec![
        (t("session.user", &[]), format_number(stats.user_messages)),
        (
            t("session.assistant", &[]),
            format_number(stats.assistant_messages),
        ),
        (t("session.toolCalls", &[]), format_number(stats.tool_calls)),
        (
            t("session.toolResults", &[]),
            format_number(stats.tool_results),
        ),
        (t("session.total", &[]), format_number(stats.total_messages)),
    ]
}

/// The cache hit rate: cache reads over every input-class token (input, cache
/// writes and cache reads), one decimal. `None` when nothing was cached or
/// nothing was read.
pub fn cache_hit_rate(tokens: &StatsTokens) -> Option<String> {
    let cached = tokens.cache_read + tokens.cache_write;
    let total = tokens.cache_read + tokens.cache_write + tokens.input;
    if cached == 0 || total == 0 {
        return None;
    }
    Some(format!(
        "{:.1}%",
        tokens.cache_read as f64 / total as f64 * 100.0
    ))
}

/// The Tokens rows: input, output, cache read and write (only when used), the
/// total; then the cost, the context window and the cache hit rate.
pub fn token_rows(
    stats: &SessionStatsView,
    usage: Option<&ContextUsage>,
    t: Translate,
    format_number: &dyn Fn(u64) -> String,
) -> Vec<(String, String)> {
    let tokens = stats.tokens;
    let mut rows = vec![
        (t("session.input", &[]), format_number(tokens.input)),
        (t("session.output", &[]), format_number(tokens.output)),
    ];
    if tokens.cache_read > 0 {
        rows.push((
            t("session.cacheRead", &[]),
            format_number(tokens.cache_read),
        ));
    }
    if tokens.cache_write > 0 {
        rows.push((
            t("session.cacheWrite", &[]),
            format_number(tokens.cache_write),
        ));
    }
    rows.push((t("session.total", &[]), format_number(tokens.total)));
    if stats.cost > 0.0 {
        rows.push((t("session.cost", &[]), format!("${:.4}", stats.cost)));
    }
    if let Some(usage) = usage.filter(|usage| usage.context_window > 0) {
        let percent = match usage.percent {
            Some(percent) => format!("{percent:.1}%"),
            None => "?".to_string(),
        };
        rows.push((
            t("session.context", &[]),
            format!(
                "{} / {}",
                percent,
                format_compact_count(usage.context_window as f64)
            ),
        ));
    }
    if let Some(rate) = cache_hit_rate(&tokens) {
        rows.push((t("session.cacheHitRate", &[]), rate));
    }
    rows
}

/// The context usage the info panel reads: the toolbar's, else the stats'.
pub fn info_panel_context_usage(
    toolbar: Option<ContextUsage>,
    stats: Option<ContextUsage>,
) -> Option<ContextUsage> {
    toolbar.or(stats)
}

/// The copy button's tooltip: `session.copied` for the field just copied.
pub fn copy_button_title(field: SessionCopyField, copied: bool, t: Translate) -> String {
    if copied {
        t("session.copied", &[])
    } else {
        t(field.copy_title_key(), &[])
    }
}

/// The cost text the stats button shows: nothing while nothing was billed.
pub fn stats_cost_text(cost: f64) -> Option<String> {
    format_cost_short(cost)
}

// ── Panel tabs ──

/// A terminal tab as the strip builds its label: its id, its cwd, and its
/// number in that folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminalTabView {
    pub id: String,
    pub cwd: String,
    pub n: u32,
    pub closing: bool,
}

/// An agent tab: a subagent's or a side chat's session, with its label.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentTabView {
    pub session_id: String,
    pub label: String,
    pub side: bool,
}

/// A long-lived extension UI's tab.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LongLivedTabView {
    pub id: String,
    pub label: String,
    pub request_id: String,
}

/// The tab ids the strip shows, before the saved order: file tabs, then one
/// per terminal, then one per agent tab (`agent:<id>`), then the extension
/// panels.
pub fn panel_tab_ids(
    file_tabs: &[crate::components::file_tab_state::Tab],
    terminal_tabs: &[TerminalTabView],
    agent_tabs: &[AgentTabView],
    long_lived_tabs: &[LongLivedTabView],
) -> Vec<String> {
    let mut ids: Vec<String> = file_tabs.iter().map(|tab| tab.id.clone()).collect();
    ids.extend(terminal_tabs.iter().map(|tab| tab.id.clone()));
    ids.extend(
        agent_tabs
            .iter()
            .map(|tab| format!("agent:{}", tab.session_id)),
    );
    ids.extend(long_lived_tabs.iter().map(|tab| tab.id.clone()));
    ids
}

/// A terminal tab's label: the folder's name (or the cwd when it has none),
/// numbered from the second shell in that folder.
pub fn terminal_tab_view_label(tab: &TerminalTabView) -> String {
    let name = get_file_name(&tab.cwd);
    let folder = if name.is_empty() {
        tab.cwd.clone()
    } else {
        name
    };
    crate::components::terminal_tab_state::terminal_tab_label(&folder, tab.n)
}

/// An agent tab's label: a side chat's name from its family, else the label
/// the tab was opened with. An extension panel without a label says so.
pub fn agent_tab_label(tab: &AgentTabView, side_title: Option<&str>) -> String {
    match side_title {
        Some(title) if tab.side => title.to_string(),
        _ => tab.label.clone(),
    }
}

pub const SIDE_TABS_KEY_PREFIX: &str = super::side_tab_state::SIDE_TABS_KEY_PREFIX;
pub const SESSION_CHAT_RETRY_MS: u64 = super::session_chat_panel::RETRY_MS;
pub const WEB_CARD_MODULE_CACHE_MS: u64 = super::web_card_frame::WEB_CARD_MODULE_CACHE_MS;
pub const CUSTOM_UI_PASTE: fn(&str) -> String = super::custom_ui_key_input::as_bracketed_paste;
pub const FILE_EDITOR_WRAP: fn(bool) -> &'static str = super::file_text_editor::editor_wrap;
pub const PLUGIN_TOOL_CARD_COMPONENT: &str = super::plugin_tool_card::PLUGIN_TOOL_CARD_COMPONENT;
pub const PLUGIN_UI_SHOWS: fn(&super::plugin_ui_card::PluginUiCardRequest, &[&str]) -> bool = super::plugin_ui_card::shows_plugin_ui_card;
pub const WEB_CARD_CONTEXT_DEFAULT: fn() -> Option<super::web_card_context::WebCardContextValue> = super::web_card_context::web_card_context_default;
pub fn long_lived_tab_label(tab: &LongLivedTabView, t: Translate) -> String {
    if tab.label.is_empty() {
        t("chat.extensionPanel", &[])
    } else {
        tab.label.clone()
    }
}

/// `effectiveKeptFileTabIds`: the active file tab, then the others that may
/// stay mounted. Audio and video unmount when left, as before: a hidden player
/// would keep playing with no control in sight.
pub fn effective_kept_file_tab_ids(
    kept: &[String],
    file_tabs: &[crate::components::file_tab_state::Tab],
    active_tab_id: Option<&str>,
) -> Vec<String> {
    use crate::components::file_viewer::{is_audio_path, is_video_path};
    let keepable: Vec<crate::components::file_tab_state::Tab> = file_tabs
        .iter()
        .filter(|tab| {
            Some(tab.id.as_str()) == active_tab_id
                || tab.file_path.is_empty()
                || (!is_audio_path(&tab.file_path) && !is_video_path(&tab.file_path))
        })
        .cloned()
        .collect();
    crate::components::file_tab_state::update_kept_file_tab_ids(
        kept,
        &keepable,
        active_tab_id,
        crate::components::file_tab_state::MAX_KEPT_FILE_TABS,
    )
}

/// `mountedFileTabs`: the tabs with a file path among the kept ids, in their
/// own order so toggling never reorders DOM nodes (which would reload an
/// embedded HTML/PDF iframe).
pub fn mounted_file_tab_ids(
    file_tabs: &[crate::components::file_tab_state::Tab],
    kept: &[String],
) -> Vec<String> {
    file_tabs
        .iter()
        .filter(|tab| !tab.file_path.is_empty() && kept.contains(&tab.id))
        .map(|tab| tab.id.clone())
        .collect()
}

/// The panel's strip order key: a file tab's id holds its path, and a path may
/// hold any character a separator could be, so the ids are JSON.
pub fn panel_tab_ids_key(ids: &[String]) -> String {
    let quoted: Vec<String> = ids
        .iter()
        .map(|id| format!("\"{}\"", id.replace('\\', "\\\\").replace('"', "\\\"")))
        .collect();
    format!("[{}]", quoted.join(","))
}

/// The saved order loses the ids that closed, so reopening a tab appends it
/// like any new tab. The same order when every saved id is still open.
pub fn prune_panel_tab_order(order: &[String], strip_ids: &[String]) -> Vec<String> {
    if order.iter().all(|id| strip_ids.contains(id)) {
        order.to_vec()
    } else {
        order
            .iter()
            .filter(|id| strip_ids.contains(id))
            .cloned()
            .collect()
    }
}

/// A tab's identity for the strip: `agent:<id>` opens an agent tab, `file:`
/// a file tab, and the extension prefix a long-lived UI.
pub fn tab_kind_of(tab_id: &str) -> TabIdKind {
    if tab_id.starts_with(crate::lib::long_lived_ui_feed::LONG_LIVED_UI_TAB_PREFIX) {
        TabIdKind::Extension
    } else if tab_id.starts_with("agent:") {
        TabIdKind::Agent
    } else if tab_id.starts_with("file:") {
        TabIdKind::File
    } else {
        TabIdKind::Other
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabIdKind {
    Extension,
    Agent,
    File,
    Other,
}

/// What `handleCloseFileTab` does with a tab.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CloseTabAction {
    /// A long-lived UI closes itself (its card cancelled, or Esc in its TUI);
    /// its tab goes once the UI is gone.
    CloseLongLivedUi(String),
    /// A terminal marks itself closing; its panel reports when it is gone.
    MarkTerminalClosing(String),
    /// A file with unsaved edits asks first, then the edit ends.
    ConfirmFileEdit {
        tab_id: String,
        file_path: String,
        label: String,
    },
    /// Nothing to ask: the tab closes.
    Close(String),
}

/// `handleCloseFileTab`'s decision, in the source's order: a long-lived UI, a
/// terminal, then a file (with its unsaved-edit question).
pub fn close_tab_action(
    tab_id: &str,
    terminal_ids: &[String],
    file_path: Option<&str>,
    file_label: &str,
    has_unsaved_edit: bool,
) -> CloseTabAction {
    if let Some(request_id) =
        tab_id.strip_prefix(crate::lib::long_lived_ui_feed::LONG_LIVED_UI_TAB_PREFIX)
    {
        return CloseTabAction::CloseLongLivedUi(request_id.to_string());
    }
    if terminal_ids.iter().any(|id| id == tab_id) {
        return CloseTabAction::MarkTerminalClosing(tab_id.to_string());
    }
    match file_path.filter(|path| !path.is_empty()) {
        Some(path) if has_unsaved_edit => CloseTabAction::ConfirmFileEdit {
            tab_id: tab_id.to_string(),
            file_path: path.to_string(),
            label: file_label.to_string(),
        },
        _ => CloseTabAction::Close(tab_id.to_string()),
    }
}

/// The tab the panel shows once the closing ones leave it: a restarted
/// terminal's replacement, else the last one left in the strip, else `None`
/// (and the panel closes with its last tab).
pub fn tab_after_closing(strip_ids: &[String], closing: &[String]) -> Option<String> {
    panel_tab_after_closing(strip_ids, closing, None)
}

/// A terminal's close: a restart replaces it in place, a plain close leaves
/// nothing.
pub fn terminal_close_replacement(closing: Option<&str>) -> bool {
    closing == Some("restart")
}

/// The long-lived UI tabs a new feed has that the page has not seen: the
/// newest one is shown at once (a phone swaps the chat for the panel, as
/// opening a file does); one the page saw before, replayed when the chat comes
/// back to its session, only returns as a tab.
pub fn long_lived_opened(ids: &[String], seen: &[String]) -> Vec<String> {
    ids.iter()
        .filter(|id| !seen.contains(id))
        .cloned()
        .collect()
}

/// The long-lived UI tabs that closed since the last list.
pub fn long_lived_closed(previous: &[String], ids: &[String]) -> Vec<String> {
    previous
        .iter()
        .filter(|id| !ids.contains(id))
        .cloned()
        .collect()
}

/// The tab a new long-lived UI takes over (`opened.at(-1)`).
pub fn newest_long_lived_tab(opened: &[String]) -> Option<String> {
    opened.last().cloned()
}

/// The chat is shown when a session is selected or there is a cwd to start a
/// new one in.
pub fn show_chat(has_session: bool, effective_new_session_cwd: Option<&str>) -> bool {
    has_session || effective_new_session_cwd.is_some()
}

/// `effectiveNewSessionCwd`: the fresh composer's cwd, or the active folder
/// while no session is selected.
pub fn effective_new_session_cwd(
    new_session_cwd: Option<&str>,
    has_session: bool,
    active_cwd: Option<&str>,
) -> Option<String> {
    if let Some(cwd) = new_session_cwd {
        return Some(cwd.to_string());
    }
    if !has_session {
        return active_cwd.map(|cwd| cwd.to_string());
    }
    None
}

/// `newSessionDraftKey`: a fresh composer's draft key, `new:<id>:<cwd>`.
pub fn new_session_draft_key(
    has_session: bool,
    effective_cwd: Option<&str>,
    draft_id: &str,
) -> Option<String> {
    match (has_session, effective_cwd) {
        (false, Some(cwd)) => Some(format!("new:{draft_id}:{cwd}")),
        _ => None,
    }
}

/// The window title: the active folder's name, then Pi Web.
pub fn window_title(active_cwd_name: Option<&str>) -> String {
    match active_cwd_name.filter(|name| !name.is_empty()) {
        Some(name) => format!("{name} - Pi Web"),
        None => "Pi Web".to_string(),
    }
}

/// `activeCwdName`: the folder's name, or the whole path when it has none.
pub fn active_cwd_name(active_cwd: Option<&str>) -> Option<String> {
    let cwd = active_cwd?;
    let name = get_file_name(cwd);
    Some(if name.is_empty() {
        cwd.to_string()
    } else {
        name
    })
}

/// `hasRecentProjects`: whether the sidebar's list knows a project.
pub fn has_recent_projects(project_roots: &[Option<&str>], cwds: &[&str]) -> bool {
    project_roots
        .iter()
        .zip(cwds.iter())
        .any(|(root, cwd)| root.is_some() || !cwd.is_empty())
}

/// The Settings footer's two section buttons: Models and Skills; Skills needs
/// a project to configure.
pub fn settings_footer_disabled(section: &str, project_cwd: Option<&str>) -> bool {
    settings_section_requires_project(section) && project_cwd.is_none()
}

/// The restricted-mode banner: shown with a chat only, while the project
/// requires trust and is not trusted yet.
pub fn shows_trust_warning(show_chat: bool, requires_trust: bool, trusted: bool) -> bool {
    show_chat && requires_trust && !trusted
}

/// `handleAgentEnd`'s notification guard: nothing for an aborted turn, one
/// still waiting on subagents, a hidden family member, or a visible page.
pub fn should_notify_agent_end(
    aborted: bool,
    subagents_active: bool,
    hidden_relation: bool,
    page_visible: bool,
) -> bool {
    !(aborted || subagents_active || hidden_relation || !page_visible)
}

/// The Debug button shows with a chat only: without one its panel would have
/// nothing to close it.
pub fn shows_debug_button(show_chat: bool) -> bool {
    show_chat
}

/// The top bar's session title: a desktop bar with the sidebar hidden, and a
/// session to name.
pub fn shows_top_bar_session_title(is_mobile: bool, sidebar_open: bool, has_session: bool) -> bool {
    !is_mobile && !sidebar_open && has_session
}

/// The phone's minimap toggle is unavailable without a chat or without turns.
pub fn minimap_toggle_unavailable(show_chat: bool, has_turns: bool) -> bool {
    !show_chat || !has_turns
}

// ── Top bar (CPUI view) ──

fn vsep(ui: &mut Ui<'_>) {
    ui.column().w(3).ml(-3).h(36).bg(c(theme::BORDER())).children(|_| {});
}

/// Same cell with a web-source SVG icon drawn on a canvas.
fn top_cell_web(
    ui: &mut Ui<'_>,
    label: &str,
    icon: crate::icons::WebIcon,
    disabled: bool,
    fixed_w: i32,
    icon_size: f32,
) -> bool {
    top_cell_web_h(ui, label, icon, disabled, fixed_w, icon_size, 36)
}

/// Cell height = --top-bar-height: 36 desktop, 44 mobile/coarse.
fn top_cell_web_h(
    ui: &mut Ui<'_>,
    label: &str,
    icon: crate::icons::WebIcon,
    disabled: bool,
    fixed_w: i32,
    icon_size: f32,
    cell_h: i32,
) -> bool {
    let color = if disabled { theme::DIM() } else { theme::MUTED() };
    // sidebar.css cell borders: new left+right, debug left, others right.
    let row = ui.row().h(cell_h).gap(6).items_center().justify_center();
    let row = match icon {
        crate::icons::WebIcon::Plus => row.border_l(1, c(theme::BORDER())).border_r(1, c(theme::BORDER())),
        crate::icons::WebIcon::Debug => row.border_l(1, c(theme::BORDER())),
        // AppShell sidebar toggle: borderRight only (the sidebar container
        // draws the line beside it on desktop; at x=0 on a phone none).
        crate::icons::WebIcon::PanelLeft | crate::icons::WebIcon::Menu => {
            row.border_r(1, c(theme::BORDER()))
        }
        // renderMinimapToggle / renderMainFileToggle: borderLeft.
        crate::icons::WebIcon::PanelRight | crate::icons::WebIcon::MinimapList => {
            row.border_l(1, c(theme::BORDER()))
        }
        _ => row.border_r(1, c(theme::BORDER())),
    };
    let row = if disabled { row } else { row.hover(|s| s.bg(c(theme::HOVER()))) };
    let row = if fixed_w > 0 {
        row.w(fixed_w)
    } else if label.is_empty() {
        row.w(cell_h)
    } else {
        row.px(12)
    };
    let (_, resp) = row.children_with_response(|ui| {
        crate::icons::draw(ui, icon, icon_size, c(color));
        if !label.is_empty() {
            ui.text(label).text_size(12).truncate().text_color(c(color));
        }
    });
    if resp.hovered() { ui.set_cursor(if disabled { cpui::CursorIcon::NotAllowed } else { cpui::CursorIcon::Pointer }); }
    {
        let tip = if disabled && icon == crate::icons::WebIcon::Plus {
            "选择项目…"
        } else if !label.is_empty() { label } else { match icon {
            crate::icons::WebIcon::Search => "搜索所有对话",
            crate::icons::WebIcon::Clock => "按时间排序",
            crate::icons::WebIcon::Debug => "调试",
            crate::icons::WebIcon::PanelRight => "显示文件面板",
            crate::icons::WebIcon::PanelLeft => "隐藏侧栏",
            crate::icons::WebIcon::Menu => "显示侧栏",
            crate::icons::WebIcon::MoreDots => "更多控件",
            crate::icons::WebIcon::CloseX => "关闭",
            crate::icons::WebIcon::MinimapList => "打开目录",
            crate::icons::WebIcon::Plus if disabled => "选择项目…",
            _ => "",
        } };
        if !tip.is_empty() { crate::ui::tooltip(ui, &resp, tip); }
    }
    !disabled && resp.clicked()
}



/// sidebar-search-toggle.is-active: accent 2px top line, bg-selected,
/// text color (sidebar.css). Inactive: muted, hover bg-hover.
fn top_cell_web_active(
    ui: &mut Ui<'_>,
    label: &str,
    icon: crate::icons::WebIcon,
    active: bool,
    fixed_w: i32,
    icon_size: f32,
) -> bool {
    top_cell_web_state(ui, label, icon, false, active, fixed_w, icon_size)
}

fn top_cell_web_state(
    ui: &mut Ui<'_>,
    label: &str,
    icon: crate::icons::WebIcon,
    disabled: bool,
    active: bool,
    fixed_w: i32,
    icon_size: f32,
) -> bool {
    top_cell_web_state_h(ui, label, icon, disabled, active, fixed_w, icon_size, 36)
}

fn top_cell_web_state_h(
    ui: &mut Ui<'_>,
    label: &str,
    icon: crate::icons::WebIcon,
    disabled: bool,
    active: bool,
    fixed_w: i32,
    icon_size: f32,
    cell_h: i32,
) -> bool {
    let color = if disabled {
        theme::DIM()
    } else if active {
        theme::TEXT()
    } else {
        theme::MUTED()
    };
    let cell = ui.column().w(fixed_w).h(cell_h);
    let cell = match icon {
        crate::icons::WebIcon::Search => cell,
        crate::icons::WebIcon::Clock => cell.border_l(1, c(theme::BORDER())),
        crate::icons::WebIcon::MinimapList | crate::icons::WebIcon::PanelRight => {
            cell.border_l(1, c(theme::BORDER()))
        }
        _ => cell.border_r(1, c(theme::BORDER())),
    };
    let cell = if disabled && !active { cell.opacity(0.45) } else { cell };
    let (_, resp) = cell
        .bg(c(if active { theme::SELECTED() } else { theme::PANEL() }))
        .hover(|s| {
            if disabled {
                s
            } else {
                s.bg(c(theme::HOVER()))
            }
        })
        .children_with_response(|ui| {
            ui.column()
                .w_fill()
                .h(2)
                .bg(c(if active { theme::ACCENT() } else { theme::PANEL() }))
                .children(|_| {});
            ui.row()
                .w_fill()
                .h(cell_h - 2)
                .gap(6)
                .items_center()
                .justify_center()
                .children(|ui| {
                    crate::icons::draw(ui, icon, icon_size, c(color));
                    if !label.is_empty() {
                        ui.text(label).text_size(12).truncate().text_color(c(color));
                    }
                });
        });
    {
        let tip = if !label.is_empty() { label } else { match icon {
            crate::icons::WebIcon::Search => "搜索所有对话",
            crate::icons::WebIcon::Clock => "按时间排序",
            _ => "",
        } };
        if !tip.is_empty() { crate::ui::tooltip(ui, &resp, tip); }
    }
    if resp.hovered() {
        ui.set_cursor(if disabled {
            cpui::CursorIcon::NotAllowed
        } else {
            cpui::CursorIcon::Pointer
        });
    }
    !disabled && resp.clicked()
}

/// The selected session's title as the bar names it, walking the seeded list
/// the way the sidebar numbers its rows.
fn selected_session_title(selected: usize) -> Option<&'static str> {
    let mut index = 0usize;
    for group in crate::model::GROUPS {
        for session in group.sessions {
            if index == selected {
                return Some(session.title);
            }
            index += 1;
        }
    }
    None
}

thread_local! {
    /// The open dropdown, as `activeTopPanel` holds it. The CPUI shell has no
    /// field for it (`src/app.rs` is another line's file), so it lives here.
    static ACTIVE_TOP_PANEL: std::cell::Cell<Option<TopPanel>> = const { std::cell::Cell::new(None) };
}

pub fn active_top_panel() -> Option<TopPanel> {
    ACTIVE_TOP_PANEL.with(|panel| panel.get())
}

pub fn set_active_top_panel(panel: Option<TopPanel>) {
    ACTIVE_TOP_PANEL.with(|held| held.set(panel));
}

/// `handleSidebarToggle` in the CPUI shell: the desktop preference is written
/// back, a phone's drawer never is.
fn toggle_sidebar(shell: &mut Shell, is_mobile: bool) {
    if is_mobile {
        shell.sidebar_open_mobile = !shell.sidebar_open_mobile;
        return;
    }
    let next = sidebar_toggle_state(shell.sidebar_open, shell.sidebar_open, is_mobile);
    shell.sidebar_open = next.open;
}

/// The top bar: the sidebar toggle, the chat's actions (full history, generate
/// title, agents, branches, system prompt, tools), the session title, the
/// debug button, the session stats, and the file panel toggle.
///
/// Done(interaction-depth): the top panel dropdowns themselves (Agents switcher,
/// System prompt, Tools, Session info, Debug) are other components' views; the
/// bar only decides which button is pressed and where its panel would open
/// (`top_panel_position`).
/// The right panel (AppShell right-panel-container): tab bar (TabBar +
/// expand + hide buttons, height = --top-bar-height, bg-panel, bottom
/// border) over the active FileViewer; empty state is files.noneOpen
/// centred, 12px text-dim. Width: dragged width or
/// getDefaultRightPanelWidth, clamped 300..getRightPanelMaxWidth;
/// expanded takes everything right of the sidebar.
/// Desktop flex-sibling right panel metrics for the root split: overlay
/// (expanded / <960px) takes no layout width; otherwise the clamped width.
pub fn right_panel_desktop_metrics(shell: &Shell, ui: &Ui<'_>) -> (bool, i32) {
    let lay = layout(ui, shell);
    let vw = lay.width as f64;
    let overlay = shell.right_panel_expanded;
    if overlay { return (true, 0); }
    let max_w = crate::lib::panel_layout::get_right_panel_max_width(
        vw, shell.sidebar_open, lay.sidebar_w as f64);
    let want = shell.right_panel_width.unwrap_or_else(|| {
        crate::lib::panel_layout::get_default_right_panel_width(vw)
    });
    (false, want.clamp(300.0, max_w.max(300.0)) as i32)
}

/// `panel-resize-handle::after` background: transparent -> color-mix(
/// text-muted 70%, border), interpolated by the 0.12s hover/resize fade.
pub fn panel_handle_color(anim: f32) -> cpui::Color {
    let t = anim.clamp(0.0, 1.0);
    let (muted, border) = if crate::theme::is_dark() {
        ((0xb7, 0xb7, 0xb7), (0x45, 0x45, 0x45))
    } else {
        ((0x51, 0x5c, 0x6b), (0xe0, 0xe0, 0xe0))
    };
    let mix = |a: u8, b: u8| -> u8 {
        let target = a as f32 * 0.7 + b as f32 * 0.3;
        (b as f32 + (target - b as f32) * t).round() as u8
    };
    cpui::Color::hex(
        ((mix(muted.0, border.0) as u32) << 16)
            | ((mix(muted.1, border.1) as u32) << 8)
            | mix(muted.2, border.2) as u32,
    )
}

pub fn right_panel(shell: &mut Shell, ui: &mut Ui<'_>) {
    let lay = layout(ui, shell);
    let vw = lay.width as i32;
    // globals.css: expanded = fixed inset 0 (full window, covers the
    // sidebar); <=640 fixed full width; 641..959 fixed overlay
    // min(560px, 100vw - 48px); >=960 flex sibling at saved width.
    let width = if shell.right_panel_expanded {
        vw
    } else if vw < 960 {
        560.min((vw - 320).max(240))
    } else {
        let max_w = crate::lib::panel_layout::get_right_panel_max_width(
            lay.width as f64,
            shell.sidebar_open,
            lay.sidebar_w as f64,
        );
        let want = shell.right_panel_width.unwrap_or_else(|| {
            crate::lib::panel_layout::get_default_right_panel_width(lay.width as f64)
        });
        want.clamp(300.0, max_w.max(300.0)) as i32
    };
    let tabs = shell.file_tabs.clone();
    let active = shell.active_file_tab.clone();
    let mut select: Option<String> = None;
    let mut close: Option<String> = None;
    let mut toggle_expand = false;
    let mut hide = false;
    // Desktop >=960 flex sibling animates width 0->width while the inner
    // content keeps the full width (globals.css right-panel-container > *).
    // Overlay modes animate translateX in app.rs instead.
    let display_w = if !shell.right_panel_expanded {
        ((width as f32) * shell.right_panel_anim.clamp(0.0, 1.0)).round() as i32
    } else {
        width
    };
    if display_w <= 0 { return; }
    let handle_anim = shell.right_handle_anim;
    ui.row().w(display_w).h_fill().children(|ui| {
        ui.column().w(1).h_fill().bg(c(theme::BORDER())).children(|_| {});
        ui.column().w(width - 1).h_fill().bg(c(theme::BG())).children(|ui| {
            // Tab bar.
            ui.row().w_fill().h(theme::TOP_BAR_H).bg(c(theme::PANEL()))
                .border_b(1, c(theme::BORDER()))
                .items_center().children(|ui| {
                for tab in &tabs {
                    let is_active = active.as_deref() == Some(tab.as_str());
                    let name = if tab.starts_with("term:") {
                        "终端".to_string()
                    } else if let Some(agent_path) = tab.strip_prefix("agent:") {
                        let (_, title) = crate::lib::pi_rpc_events::session_active_ms_and_title(agent_path);
                        if title.is_empty() { "Side chat".to_string() } else { title }
                    } else {
                        get_file_name(tab)
                    };
                    let (_, resp) = ui.row().h(theme::TOP_BAR_H).pl(super::tab_bar::TAB_PADDING_LEFT as i32).pr(super::tab_bar::TAB_PADDING_RIGHT as i32).gap(super::tab_bar::TAB_GAP as i32)
                        .items_center()
                        .bg(c(if is_active { theme::BG() } else { theme::PANEL() }))
                        .hover(|s| s.bg(c(theme::HOVER())))
                        .children_with_response(|ui| {
                            if tab.starts_with("term:") {
                                crate::icons::draw(ui, crate::icons::WebIcon::Terminal, 14.0,
                                    c(if is_active { theme::TEXT() } else { theme::DIM() }));
                            } else if tab.starts_with("agent:") {
                                crate::icons::draw(ui, crate::icons::WebIcon::AgentSide, 14.0,
                                    c(if is_active { theme::TEXT() } else { theme::DIM() }));
                            } else {
                                crate::components::file_icons::draw_file_icon(ui, &name, super::tab_bar::TAB_ICON_SIZE);
                            }
                            ui.text(&name).text_size(super::tab_bar::TAB_FONT_SIZE as i32).truncate()
                                .text_color(c(if is_active { theme::TEXT() } else { theme::MUTED() }));
                        });
                    crate::ui::ptr(ui, &resp);
                    crate::ui::tooltip(ui, &resp, tab.clone());
                    if resp.middle_clicked() {
                        close = Some(tab.clone());
                    }
                    // Tab drag reorder: press + move past neighbour centre swaps.
                    if resp.pressed() {
                        match &shell.tab_drag {
                            None => {
                                if let Some((px, _)) = ui.pointer() {
                                    shell.tab_drag = Some((tab.clone(), px));
                                }
                            }
                            Some((drag_tab, start_x)) if drag_tab == tab => {
                                if let Some((px, _)) = ui.pointer() {
                                    let r = resp.rect();
                                    if px > r.x + r.w + 20.0 || px < r.x - 20.0 {
                                        if let Some(i) = shell.file_tabs.iter().position(|t| t == tab) {
                                            let j = if px > *start_x { (i + 1).min(shell.file_tabs.len() - 1) } else { i.saturating_sub(1) };
                                            if i != j {
                                                shell.file_tabs.swap(i, j);
                                                shell.tab_drag = Some((tab.clone(), px));
                                            }
                                        }
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                    if resp.clicked() {
                        select = Some(tab.clone());
                    }
                    let (_, xresp) = ui.row().w(super::tab_bar::TAB_CLOSE_SIZE as i32).h(theme::TOP_BAR_H)
                        .items_center().justify_center()
                        .bg(c(if is_active { theme::BG() } else { theme::PANEL() }))
                        .hover(|s| s.bg(c(theme::HOVER())))
                        .children_with_response(|ui| {
                            ui.text("×").text_size(13)
                                .text_color(c(theme::MUTED()));
                        });
                    crate::ui::ptr(ui, &xresp);
                    if xresp.clicked() {
                        close = Some(tab.clone());
                    }
                    ui.column().w(1).h(theme::TOP_BAR_H).bg(c(theme::BORDER())).children(|_| {});
                }
                ui.spacer();
                // .right-panel-header-button: top-bar-height square,
                // bg-selected, border-left, icon 16, hover/pressed accent.
                ui.column().w(1).h(theme::TOP_BAR_H).bg(c(theme::BORDER())).children(|_| {});
                let (_, eresp) = ui.row().w(theme::TOP_BAR_H).h(theme::TOP_BAR_H)
                    .items_center().justify_center()
                    .bg(c(theme::SELECTED()))
                    .children_with_response(|ui| {
                        crate::icons::draw_sw(ui,
                            if shell.right_panel_expanded {
                                crate::icons::WebIcon::RestorePanel
                            } else {
                                crate::icons::WebIcon::ExpandPanel
                            },
                            16.0, c(if shell.right_panel_expanded {
                                theme::ACCENT()
                            } else {
                                theme::TEXT()
                            }), 1.7);
                    });
                crate::ui::ptr(ui, &eresp);
                if eresp.clicked() {
                    toggle_expand = true;
                }
                ui.column().w(1).h(theme::TOP_BAR_H).bg(c(theme::BORDER())).children(|_| {});
                let (_, hresp) = ui.row().w(theme::TOP_BAR_H).h(theme::TOP_BAR_H)
                    .items_center().justify_center()
                    .bg(c(theme::SELECTED()))
                    .children_with_response(|ui| {
                        crate::icons::draw(ui, crate::icons::WebIcon::PanelRight, 16.0,
                            c(theme::TEXT()));
                    });
                crate::ui::ptr(ui, &hresp);
                if hresp.clicked() {
                    hide = true;
                }
            });
            match &active {
                None => {
                    ui.column().w_fill().h_fill().items_center().justify_center()
                        .children(|ui| {
                            ui.text("没有打开的文件").text_size(12)
                                .text_color(c(theme::DIM()));
                        });
                }
                Some(path) if path.starts_with("term:") => {
                    terminal_view(shell, ui, path, width)
                }
                Some(path) if path.starts_with("agent:") => {
                    agent_tab_view(shell, ui, &path["agent:".len()..], width)
                }
                Some(path) => file_viewer(shell, ui, path, width),
            }
        });
        if handle_anim > 0.001 && !shell.right_panel_expanded && vw >= 960 {
            // panel-resize-handle::after centered on the panel's left edge.
            ui.column().absolute().left(-1).top(0).w(2).h_fill()
                .bg(panel_handle_color(handle_anim)).children(|_| {});
        }
    });
    if select.is_some() || close.is_some() { shell.tab_drag = None; }
    if let Some(path) = select {
        if shell.active_file_tab.as_deref() != Some(path.as_str()) {
            shell.file_editing = false;
            if !path.starts_with("agent:") && !path.starts_with("term:") {
                shell.file_view_mode = default_file_view_mode(&path);
            }
        }
        shell.active_file_tab = Some(path);
    }
    if let Some(path) = close {
        shell.close_file_tab(&path);
    }
    if toggle_expand {
        shell.right_panel_expanded = !shell.right_panel_expanded;
    }
    if hide {
        shell.right_panel_open = false;
        shell.right_panel_expanded = false;
    }
}

thread_local! {
    /// (path, mtime+len key, text, binary) — the viewer re-reads only
    /// when the file changes on disk (FileViewer watchEnabled).
    static FILE_CACHE: std::cell::RefCell<(String, u64, String, bool)> =
        const { std::cell::RefCell::new((String::new(), 0, String::new(), false)) };
}

fn file_cache_load(path: &str) -> (usize, bool, String) {
    let meta = std::fs::metadata(path).ok();
    let key = meta.as_ref().map(|m| {
        let mtime = m.modified().ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs()).unwrap_or(0);
        mtime.wrapping_mul(1_000_003) ^ m.len()
    }).unwrap_or(0);
    FILE_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if cache.0 != path || cache.1 != key {
            let bytes = std::fs::read(path).unwrap_or_default();
            let binary = bytes.iter().take(8192).any(|b| *b == 0);
            let text = if binary { String::new() } else {
                String::from_utf8_lossy(&bytes).into_owned()
            };
            *cache = (path.to_string(), key, text, binary);
        }
        // sourceLines(content): content.split("\n") — a trailing newline
        // is an empty final line (web counts README.md as 48 lines).
        let lines = if cache.3 { 0 } else { cache.2.split('\n').count() };
        (lines, cache.3, String::new())
    })
}

fn file_language(path: &str) -> &'static str {
    match path.rsplit('.').next().unwrap_or("") {
        "rs" => "rust", "ts" | "tsx" => "typescript", "js" | "jsx" => "javascript",
        "py" => "python", "go" => "go", "md" => "markdown", "json" => "json",
        "toml" => "toml", "sh" => "bash", "css" => "css", "html" => "html",
        "c" | "h" => "c", "cpp" | "cc" | "hpp" => "cpp", "java" => "java",
        _ => "text",
    }
}

/// FileViewer: toolbar (padding 5px 12px, gap 8, 11px text-dim, mono
/// relative path, "{lang} · {n} lines" meta, live dot, edit/@/wrap/
/// download icon buttons) over the source with a line-number gutter.
/// An agent tab's body: the member session's transcript (tail), with a
/// way into the main chat. Sending happens in the main chat for now.
fn agent_tab_view(shell: &mut Shell, ui: &mut Ui<'_>, path: &str, panel_w: i32) {
    // Live tab = SessionChatPanel: same message() cards as the main chat
    // (markdown, thinking box, tool cards with expand), own composer.
    let Some(tab_index) = shell.tab_agents.iter().position(|t| t.path == path) else {
        ui.column().w_fill().h_fill().items_center().justify_center().children(|ui| {
            ui.text("Agent 进程未启动").text_size(12).text_color(c(theme::DIM()));
        });
        return;
    };
    let running = shell.tab_agents[tab_index].conversation.agent_running;
    let messages = crate::app::rows_to_messages(&shell.tab_agents[tab_index].conversation.rows);
    let content_w = (panel_w - 32).max(200);
    thread_local! {
        static EXPANDED: std::cell::RefCell<std::collections::HashSet<String>> =
            std::cell::RefCell::new(std::collections::HashSet::new());
        static VISIBLE: std::cell::RefCell<std::collections::HashMap<String, usize>> =
            std::cell::RefCell::new(std::collections::HashMap::new());
    }
    let visible = VISIBLE.with(|v| *v.borrow().get(path).unwrap_or(&50));
    let mut send = false;
    let mut stop = false;
    let mut toggled: Vec<usize> = Vec::new();
    let mut fold_toggled: Vec<usize> = Vec::new();
    let mut load_earlier = false;
    ui.column().w_fill().h_fill().children(|ui| {
        ui.column().w_fill().px(16).py(8).gap(4).children(|ui| {
            let start = messages.len().saturating_sub(visible);
            if start > 0 {
                let (_, resp) = ui.row().w_fill().items_center().justify_center().py(6)
                    .children_with_response(|ui| {
                        ui.text(&format!("加载更早的 {} 条", start.min(50)))
                            .text_size(11).text_color(c(theme::DIM()));
                    });
                crate::ui::ptr(ui, &resp);
                if resp.clicked() { load_earlier = true; }
            }
            // Process folding, same rule as the main chat: a settled turn
            // collapses everything before its final assistant message.
            let mut hidden: std::collections::HashSet<usize> = Default::default();
            let mut folds: std::collections::HashMap<usize, String> = Default::default();
            {
                let mut i = start;
                while i > 0 && messages[i].role != crate::model::Role::User { i -= 1; }
                while i < messages.len() {
                    if messages[i].role != crate::model::Role::User { i += 1; continue; }
                    let user_idx = i;
                    let mut end = i + 1;
                    while end < messages.len() && messages[end].role != crate::model::Role::User { end += 1; }
                    let final_idx = (user_idx + 1..end).rev().find(|j| {
                        messages[*j].role == crate::model::Role::Assistant && !messages[*j].text.trim().is_empty()
                    });
                    let live = end == messages.len() && running;
                    if let Some(f) = final_idx {
                        if !live && f > user_idx + 1 {
                            let turn = &messages[user_idx + 1..f];
                            let msg_count = turn.iter().filter(|m| m.role != crate::model::Role::User).count();
                            let tool_count = turn.iter().filter(|m| m.role == crate::model::Role::Tool).count();
                            let mut parts = vec![format!("{msg_count} 条消息")];
                            if tool_count > 0 { parts.push(format!("{tool_count} 次工具调用")); }
                            let (user_ts, final_ts) = (messages[user_idx].timestamp_ms, messages[f].timestamp_ms);
                            if user_ts > 0 && final_ts >= user_ts {
                                let secs = (final_ts - user_ts) / 1000;
                                parts.push(if secs >= 60 { format!("耗时 {}m{}s", secs / 60, secs % 60) } else { format!("耗时 {secs}s") });
                            }
                            folds.insert(user_idx, parts.join(" · "));
                            let open = EXPANDED.with(|e| e.borrow().contains(&format!("{path}#fold{user_idx}")));
                            if !open {
                                for j in user_idx + 1..f { hidden.insert(j); }
                            }
                        }
                    }
                    i = end;
                }
            }
            for (offset, msg) in messages[start..].iter().enumerate() {
                let index = start + offset;
                if hidden.contains(&index) { continue; }
                if let Some(label) = folds.get(&(index.saturating_sub(1))) {
                    let _ = label;
                }
                let key = format!("{path}#{index}");
                let expanded = EXPANDED.with(|e| e.borrow().contains(&key));
                let header = &msg.model;
                if crate::components::message_view::message(
                    ui, msg.role, &msg.text, expanded, header,
                    msg.input_tokens, msg.output_tokens, msg.cache_read,
                    msg.timestamp_ms, &msg.tool_output, &msg.thinking, "",
                    content_w, &msg.image, &[], &msg.args_text, &msg.diff_text, msg.tokens_before, &msg.body_text, msg.duration_ms, &msg.details_text, &msg.cost_text, &msg.stop_reason, &msg.error_message, &msg.notices,
                ).0 {
                    toggled.push(index);
                }
                if let Some(label) = folds.get(&index) {
                    let open = EXPANDED.with(|e| e.borrow().contains(&format!("{path}#fold{index}")));
                    let (_, resp) = ui.row().gap(8).items_center().py(2)
                        .children_with_response(|ui| {
                            crate::icons::draw(ui, if open { crate::icons::WebIcon::ChevronDown } else { crate::icons::WebIcon::ChevronRight }, 12.0, c(theme::MUTED()));

                            ui.text(label).text_size(12).text_color(c(theme::MUTED()));
                        });
                    crate::ui::ptr(ui, &resp);
                    if resp.clicked() { fold_toggled.push(index); }
                }
            }
            if running {
                ui.row().gap(8).items_center().children(|ui| {
                    crate::icons::spinner(ui, 12.0, c(theme::ACCENT()));
                    ui.text("正在运行…").text_size(12).text_color(c(theme::DIM()));
                });
            }
        });
        ui.spacer();
        ui.row().w_fill().px(8).py(8).gap(6).items_center()
            .border_t(1, c(theme::BORDER()))
            .children(|ui| {
                let submitted = ui.text_input(&mut shell.tab_agents[tab_index].input)
                    .w_fill().placeholder("在这个会话里发消息…").submitted();
                if submitted { send = true; }
                let (_, resp) = ui.row().px(10).py(5).rounded(6)
                    .bg(c(theme::SELECTED()))
                    .children_with_response(|ui| {
                        ui.text(if running { "停止" } else { "发送" }).text_size(11)
                            .text_color(c(theme::TEXT()));
                    });
                crate::ui::ptr(ui, &resp);
                if resp.clicked() {
                    if running { stop = true; } else { send = true; }
                }
            });
    });
    if load_earlier {
        VISIBLE.with(|v| { *v.borrow_mut().entry(path.to_string()).or_insert(50) += 50; });
    }
    for index in fold_toggled {
        let key = format!("{path}#fold{index}");
        EXPANDED.with(|e| {
            let mut set = e.borrow_mut();
            if !set.remove(&key) { set.insert(key); }
        });
    }
    for index in toggled {
        let key = format!("{path}#{index}");
        EXPANDED.with(|e| {
            let mut set = e.borrow_mut();
            if !set.remove(&key) { set.insert(key); }
        });
    }
    if send { shell.tab_agent_send(&path.to_string()); }
    if stop { shell.tab_agent_stop(&path.to_string()); }
}

pub fn default_file_view_mode(path: &str) -> String {
    use crate::components::file_viewer::{viewer_kind, ViewerKind};
    if viewer_kind(path) == ViewerKind::Image { return "preview".to_string(); }
    let ext = path.rsplit('.').next().unwrap_or("").to_lowercase();
    if matches!(ext.as_str(), "md" | "markdown" | "mdx") { "preview".to_string() }
    else { "source".to_string() }
}

fn git_output(root: &str, args: &[&str]) -> Option<String> {
    let out = std::process::Command::new("git").arg("-C").arg(root).args(args).output().ok()?;
    if !out.status.success() { return None; }
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// `getGitFileDiff` (git-changes.ts): one file's working-tree diff against
/// HEAD, or an added-file patch for an untracked file; None when unsupported
/// or no hunk (unchanged / binary / outside a repository).
fn compute_file_git_diff(cwd: &str, path: &str) -> Option<String> {
    let root = git_output(cwd, &["rev-parse", "--show-toplevel"])?;
    let root = root.trim().to_string();
    if root.is_empty() { return None; }
    let real_root = std::fs::canonicalize(&root)
        .map(|p| p.to_string_lossy().to_string()).unwrap_or_else(|_| root.clone());
    let real_path = std::fs::canonicalize(path)
        .map(|p| p.to_string_lossy().to_string()).unwrap_or_else(|_| path.replace('\\', "/"));
    let prefix = format!("{real_root}/");
    let normalized = path.replace('\\', "/");
    let rel = real_path.strip_prefix(&prefix)
        .or_else(|| normalized.strip_prefix(&prefix))?
        .to_string();
    if rel.is_empty() { return None; }
    if let Some(patch) = git_output(&real_root, &["diff", "--no-color", "HEAD", "--", &rel]) {
        if patch.contains("\n@@ ") { return Some(patch); }
    }
    // Untracked file: an added-file patch from the current bytes.
    let status = git_output(&real_root, &["status", "--porcelain", "--", &rel])?;
    if !status.starts_with("??") { return None; }
    let text = std::fs::read_to_string(path).ok()?;
    if text.contains('\0') { return None; }
    let lines: Vec<&str> = text.lines().collect();
    let body: String = lines.iter().map(|line| format!("+{line}\n")).collect();
    Some(format!(
        "diff --git a/{rel} b/{rel}\nnew file mode 100644\n--- /dev/null\n+++ b/{rel}\n@@ -0,0 +1,{} @@\n{body}",
        lines.len()
    ))
}

/// mtime+len key for the diff and image caches, shared with the file watch.
fn file_meta_key(path: &str) -> u64 {
    let meta = std::fs::metadata(path).ok();
    let mtime = meta.as_ref().and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs()).unwrap_or(0);
    let len = meta.as_ref().map(|m| m.len()).unwrap_or(0);
    mtime.wrapping_mul(1_000_003) ^ len
}

fn file_diff_cached(cwd: &str, path: &str) -> Option<String> {
    thread_local! {
        static CACHE: std::cell::RefCell<(String, u64, Option<String>)> =
            const { std::cell::RefCell::new((String::new(), 0, None)) };
    }
    let key = format!("{cwd}\0{path}");
    let meta_key = file_meta_key(path);
    if let Some(hit) = CACHE.with(|c| {
        let c = c.borrow();
        if c.0 == key && c.1 == meta_key { Some(c.2.clone()) } else { None }
    }) {
        return hit;
    }
    let value = compute_file_git_diff(cwd, path);
    CACHE.with(|c| *c.borrow_mut() = (key, meta_key, value.clone()));
    value
}

fn file_image_cached(path: &str) -> Option<&'static cpui::Bitmap> {
    thread_local! {
        static CACHE: std::cell::RefCell<(String, u64, Option<&'static cpui::Bitmap>)> =
            const { std::cell::RefCell::new((String::new(), 0, None)) };
    }
    let meta_key = file_meta_key(path);
    if let Some(hit) = CACHE.with(|c| {
        let c = c.borrow();
        if c.0 == path && c.1 == meta_key { Some(c.2) } else { None }
    }) {
        return hit;
    }
    let bytes = std::fs::read(path).ok();
    let decoded = bytes.and_then(|bytes| {
        cpui::Bitmap::from_jpeg(&bytes).or_else(|_| cpui::Bitmap::from_png(&bytes)).ok()
    }).map(|bmp| -> &'static cpui::Bitmap { Box::leak(Box::new(bmp)) });
    CACHE.with(|c| *c.borrow_mut() = (path.to_string(), meta_key, decoded));
    decoded
}

fn file_viewer(shell: &mut Shell, ui: &mut Ui<'_>, path: &str, panel_w: i32) {
    use crate::components::file_viewer::{display_mode_label, format_size, viewer_kind, ViewerKind};
    let (line_count, binary, text) = {
        let (lines, binary, _) = file_cache_load(path);
        let text = FILE_CACHE.with(|cache| cache.borrow().2.clone());
        (lines, binary, text)
    };
    let size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let cwd = shell.files_cwd();
    let rel = path.strip_prefix(&format!("{}/", cwd.trim_end_matches('/')))
        .unwrap_or(path).to_string();
    let language = file_language(path);
    let kind = viewer_kind(path);
    let is_image = kind == ViewerKind::Image;
    let is_delimited = !binary && (path.ends_with(".csv") || path.ends_with(".tsv"));
    let has_preview = is_image || (!binary && language == "markdown") || is_delimited;
    let diff_patch = if binary { None } else { file_diff_cached(&cwd, path) };
    let mut modes: Vec<&str> = vec!["source"];
    if has_preview { modes.push("preview"); }
    if diff_patch.is_some() { modes.push("diff"); }
    let mut mode = shell.file_view_mode.clone();
    if !modes.contains(&mode.as_str()) { mode = "source".to_string(); }
    if shell.file_editing { mode = "source".to_string(); }
    let mut act = "";
    let mut new_mode: Option<&str> = None;
    let meta = format!("{language} · {line_count} lines · {}", format_size(size));
    let editing = shell.file_editing;
    let n_actions: i32 = if editing { 0 } else {
        (if !binary && !is_image { 2 } else { 0 })
            + if !is_image && (mode == "source" || mode == "diff") { 1 } else { 0 }
            + if !is_image { 1 } else { 0 }
    };
    let actions_w = if n_actions > 0 { n_actions * 24 + (n_actions - 1) * 4 } else { 0 };
    let mode_w: i32 = if editing {
        98
    } else if modes.len() > 1 {
        let sum: i32 = modes.iter().map(|m| {
            display_mode_label(m).unwrap_or(m).chars().count() as i32 * 6 + 16
        }).sum();
        sum + (modes.len() as i32 - 1) + 2
    } else { 0 };
    let controls_w = actions_w + if actions_w > 0 && mode_w > 0 { 6 } else { 0 } + mode_w;
    let meta_w = (meta.chars().count() as i32 * 5 + 14).clamp(40, 240);
    let path_w = (panel_w - 1 - 24 - 8 * 3 - meta_w - 7 - controls_w).max(48);
    let icon_btn = |ui: &mut Ui<'_>, icon: crate::icons::WebIcon, title: &str, sw: f32, active: bool| -> bool {
        let row = ui.row().w(24).h(24).rounded(5)
            .border(1, c(theme::BORDER()))
            .bg(c(if active { theme::SELECTED() } else { theme::BG() }))
            .items_center().justify_center()
            .hover(|s| s.bg(c(theme::HOVER())));
        let (_, resp) = row.children_with_response(|ui| {
            crate::icons::draw_sw(ui, icon, 14.0,
                c(if active { theme::TEXT() } else { theme::MUTED() }), sw);
        });
        crate::ui::tooltip(ui, &resp, title);
        crate::ui::ptr(ui, &resp);
        resp.clicked()
    };
    ui.row().w(panel_w - 1).h(35).px(12).gap(8).items_center()
        .border_b(1, c(theme::BORDER())).children(|ui| {
        ui.text(rel.clone()).w(path_w).text_size(11).mono().truncate()
            .text_color(c(theme::DIM()));
        ui.text(meta.as_str()).w(meta_w).text_size(11).truncate().text_color(c(theme::DIM()));
        let (_, dot) = ui.column().w(7).h(7).rounded(4).bg(c(theme::SUCCESS())).children_with_response(|_| {});
        crate::ui::tooltip(ui, &dot, "实时同步已启用");
        ui.row().gap(6).items_center().children(|ui| {
            if editing {
                let dirty = shell.file_draft != text;
                let (_, _toggle) = ui.row().h(24).rounded(5).border(1, c(theme::BORDER()))
                    .children_with_response(|ui| {
                        let (_, cbtn) = ui.row().h(22).px(8).items_center().justify_center()
                            .children_with_response(|ui| {
                                ui.text("取消").text_size(11).font_medium().text_color(c(theme::MUTED()));
                            });
                        crate::ui::ptr(ui, &cbtn);
                        if cbtn.clicked() { act = "cancel"; }
                        let (_, sbtn) = ui.row().h(22).px(8).items_center().justify_center()
                            .bg(c(if dirty { theme::ACCENT() } else { theme::BG() }))
                            .children_with_response(|ui| {
                                ui.text("保存").text_size(11).font_medium()
                                    .text_color(c(if dirty { 0x182234 } else { theme::MUTED() }));
                            });
                        crate::ui::ptr(ui, &sbtn);
                        if sbtn.clicked() { act = "save"; }
                    });
            } else {
                ui.row().gap(4).items_center().children(|ui| {
                    if !binary && !is_image {
                        if icon_btn(ui, crate::icons::WebIcon::FileEdit, "编辑", 2.0, false) {
                            act = "edit";
                        }
                    }
                    if !binary && !is_image {
                        if icon_btn(ui, crate::icons::WebIcon::Mention, "将路径插入聊天", 2.2, false) {
                            act = "mention";
                        }
                    }
                    if !is_image && (mode == "source" || mode == "diff") {
                        if icon_btn(ui, crate::icons::WebIcon::Wrap,
                            if shell.file_wrap { "禁用自动换行" } else { "启用自动换行" },
                            2.0, shell.file_wrap) {
                            act = "wrap";
                        }
                    }
                    if !is_image {
                        if icon_btn(ui, crate::icons::WebIcon::Download, "下载文件", 2.2, false) {
                            act = "download";
                        }
                    }
                });
                if modes.len() > 1 {
                    let (_, _switch) = ui.row().h(24).rounded(5).border(1, c(theme::BORDER()))
                        .children_with_response(|ui| {
                            for (index, m) in modes.iter().enumerate() {
                                let active = mode == *m;
                                let row = ui.row().h(22).px(8).items_center().justify_center();
                                let row = if index > 0 { row.border_l(1, c(theme::BORDER())) } else { row };
                                let (_, bresp) = row
                                    .bg(c(if active { theme::SELECTED() } else { theme::BG() }))
                                    .children_with_response(|ui| {
                                        ui.text(display_mode_label(m).unwrap_or(m)).text_size(11)
                                            .font_medium()
                                            .text_color(c(if active { theme::TEXT() } else { theme::MUTED() }));
                                    });
                                crate::ui::ptr(ui, &bresp);
                                if *m == "diff" {
                                    crate::ui::tooltip(ui, &bresp, "比较工作区与 HEAD");
                                }
                                if bresp.clicked() { new_mode = Some(*m); }
                            }
                        });
                }
            }
        });
    });
    if let Some(m) = new_mode {
        shell.file_view_mode = m.to_string();
        act = "";
        mode = m.to_string();
    }
    match act {
        "edit" => {
            shell.file_draft = text.clone();
            shell.file_editing = true;
        }
        "cancel" => shell.file_editing = false,
        "save" => {
            if std::fs::write(path, &shell.file_draft).is_ok() {
                shell.file_editing = false;
            }
        }
        "mention" => {
            if !shell.input.is_empty() && !shell.input.ends_with(' ') {
                shell.input.push(' ');
            }
            shell.input.push_str(&format!("@{rel} "));
        }
        "wrap" => shell.file_wrap = !shell.file_wrap,
        "download" => {
            if let Ok(home) = std::env::var("HOME") {
                let dir = format!("{home}/Downloads");
                let _ = std::fs::create_dir_all(&dir);
                let dest = format!("{dir}/{}", get_file_name(path));
                if std::fs::copy(path, &dest).is_ok() {
                    shell.file_notice = format!("已下载到 {dest}");
                }
            }
        }
        _ => {}
    }
    if binary && !is_image {
        ui.column().w_fill().h_fill().items_center().justify_center().children(|ui| {
            ui.text("二进制文件，无法预览").text_size(12)
                .text_color(c(theme::DIM()));
        });
        return;
    }
    if shell.file_editing {
        ui.column().w_fill().h_fill().p(8).children(|ui| {
            ui.textarea(&mut shell.file_draft).unframed().mono();
        });
        return;
    }
    if mode == "diff" {
        if let Some(patch) = diff_patch.as_deref() {
            let root = path; // diff rows carry their own line numbers
            let parsed = crate::lib::patch::parse_unified_patch(patch).unwrap_or_default();
            let mut rows: Vec<crate::lib::patch::UnifiedDiffRow> = Vec::new();
            for file in &parsed {
                rows.extend(crate::lib::patch::unified_diff_lines(file));
            }
            let wrap = shell.file_wrap;
            let is_dark = theme::is_dark();
            let added_bg = if is_dark { 0x1b2e22 } else { 0xe4f8ec };
            let removed_bg = if is_dark { 0x372525 } else { 0xfeecec };
            ui.scroll().w(panel_w - 1).h_fill().children(|ui| {
                ui.column().w(panel_w - 1).children(|ui| {
                    if rows.iter().all(|r| matches!(r,
                        crate::lib::patch::UnifiedDiffRow::Line(l) if l.kind == "context")) {
                        ui.row().px(16).py(12).children(|ui| {
                            ui.text("没有更改").text_size(12).mono().text_color(c(theme::DIM()));
                        });
                    }
                    for row in &rows {
                        match row {
                            crate::lib::patch::UnifiedDiffRow::Gap { count } => {
                                let label = match count {
                                    Some(count) => crate::lib::patch::diff_gap_label(*count, |key, count| {
                                        let template = crate::lib::lib_i18n_messages_zh_cn::message(key).unwrap_or(key);
                                        match count {
                                            Some(n) => crate::lib::lib_i18n_format::interpolate_message(template, &[("count", &n.to_string())]),
                                            None => template.to_string(),
                                        }
                                    }),
                                    None => "⋯".to_string(),
                                };
                                let text = if count.is_none() { "⋯".to_string() } else { format!("⋯ {label}") };
                                ui.row().w(panel_w - 1).px(16).py(2)
                                    .bg(c(theme::PANEL())).border_t(1, c(theme::BORDER()))
                                    .border_b(1, c(theme::BORDER())).children(|ui| {
                                        ui.text(text).text_size(11).text_color(c(theme::DIM()));
                                    });
                            }
                            crate::lib::patch::UnifiedDiffRow::Line(line) => {
                                let bg = match line.kind {
                                    "added" => added_bg,
                                    "removed" => removed_bg,
                                    _ => theme::BG(),
                                };
                                let border = match line.kind {
                                    "added" => theme::SUCCESS(),
                                    "removed" => theme::DANGER(),
                                    _ => theme::BG(),
                                };
                                let prefix = match line.kind {
                                    "added" => "+",
                                    "removed" => "-",
                                    _ => " ",
                                };
                                let prefix_color = match line.kind {
                                    "added" => theme::SUCCESS(),
                                    "removed" => theme::DANGER(),
                                    _ => theme::DIM(),
                                };
                                let number = match line.kind {
                                    "removed" => line.old_line_no.map(|n| n.to_string()).unwrap_or_default(),
                                    _ => line.new_line_no.map(|n| n.to_string()).unwrap_or_default(),
                                };
                                ui.row().w(panel_w - 1).min_h(21).items_center()
                                    .bg(c(bg))
                                    .border_l(3, c(border))
                                    .children(|ui| {
                                        ui.row().w(48).h(21).items_center().justify_end().pr(8)
                                            .bg(c(theme::PANEL())).border_r(1, c(theme::BORDER()))
                                            .children(|ui| {
                                                ui.text(number).text_size(11).mono()
                                                    .text_color(c(theme::DIM()));
                                            });
                                        ui.row().w(24).h(21).items_center().justify_center().children(|ui| {
                                            ui.text(prefix).text_size(13).mono().font_bold()
                                                .text_color(c(prefix_color));
                                        });
                                        let content_w = (panel_w - 1 - 3 - 48 - 24 - 8).max(20);
                                        let body = if line.text.is_empty() { " ".to_string() } else { line.text.clone() };
                                        let t = ui.text(body).w(content_w).text_size(super::long_lived_ui_tab::FONT_PX as i32).mono()
                                            .line_height(20.8).text_color(c(theme::TEXT()));
                                        if !wrap { t.truncate(); }
                                    });
                            }
                        }
                    }
                });
            });
            let _ = root;
        }
        return;
    }
    if mode == "preview" && has_preview {
        if is_image {
            if let Some(bmp) = file_image_cached(path) {
                let (bw, bh) = (bmp.size().0 as i32, bmp.size().1 as i32);
                let avail_w = (panel_w - 1 - 48).max(40);
                let w = bw.min(avail_w);
                let h = if bw > 0 { bh * w / bw } else { 0 };
                ui.scroll().w(panel_w - 1).h_fill().children(|ui| {
                    ui.column().w(panel_w - 1).p(24).items_center().children(|ui| {
                        ui.image(bmp).size(w, h).response();
                    });
                });
            } else {
                ui.column().w_fill().h_fill().items_center().justify_center().children(|ui| {
                    ui.text("图片无法预览").text_size(12).text_color(c(theme::DIM()));
                });
            }
        } else if is_delimited {
            // DelimitedTable preview (delimited_table_comp translation).
            use crate::components::delimited_table_comp as dt;
            let data = dt::parse_delimited_table(&text, path, true);
            let widths = dt::measure_column_widths(&data.columns, &data.rows);
            ui.scroll().w(panel_w - 1).h_fill().children(|ui| {
                ui.column().w(panel_w - 1).children(|ui| {
                    let render_row = |ui: &mut Ui<'_>, cells: &[String], line: usize, header: bool| {
                        ui.row().h(dt::ROW_HEIGHT as i32).items_center()
                            .border_b(1, c(theme::BORDER()))
                            .bg(c(if header { theme::PANEL() } else { theme::BG() }))
                            .children(|ui| {
                                ui.row().w(dt::GUTTER_WIDTH as i32).justify_end().pr(8)
                                    .children(|ui| {
                                        ui.text(dt::gutter_text(line)).text_size(11).mono()
                                            .text_color(c(theme::DIM()));
                                    });
                                for (i, cell) in cells.iter().enumerate() {
                                    let w = widths.get(i).copied().unwrap_or(dt::MIN_COLUMN_WIDTH) as i32;
                                    ui.row().w(w).px(8).children(|ui| {
                                        let tx = ui.text(cell.clone()).text_size(12).truncate()
                                            .text_color(c(theme::TEXT()));
                                        if header { tx.font_semibold(); }
                                    });
                                }
                            });
                    };
                    render_row(ui, &data.columns, data.header_line, true);
                    for (i, row) in data.rows.iter().take(500).enumerate() {
                        render_row(ui, row, data.row_lines.get(i).copied().unwrap_or(i + 2), false);
                    }
                });
            });
        } else {
            // FrontmatterCard (frontmatter_card translation) + body.
            use crate::components::frontmatter_card as fc;
            use crate::lib::codemode_settings::SettingsValue as SV;
            use crate::lib::frontmatter::FrontmatterValue as FV;
            fn conv(v: &SV) -> FV {
                match v {
                    SV::Null | SV::Undefined => FV::Null,
                    SV::Bool(b) => FV::Bool(*b),
                    SV::Number(n) => FV::Number(*n),
                    SV::String(s) => FV::Text(s.clone()),
                    SV::Array(a) => FV::Array(a.iter().map(conv).collect()),
                    SV::Object(_) => FV::Json(format!("{v:?}")),
                }
            }
            let split = crate::lib::frontmatter::split_metadata(&text);
            let entries: Option<fc::FrontmatterEntries> = match &split.data {
                Some(SV::Object(map)) => Some(map.iter().map(|(k, v)| (k.clone(), conv(v))).collect()),
                _ => None,
            };
            let spec = fc::frontmatter_card_spec(entries.as_ref());
            let body = split.body.clone();
            ui.scroll().w(panel_w - 1).h_fill().children(|ui| {
                ui.column().w(panel_w - 1).px(32).py(24).gap(12).children(|ui| {
                    if spec.visible {
                        ui.column().w_fill().border(1, c(theme::BORDER())).rounded(8)
                            .bg(c(theme::PANEL())).px(16).py(12).gap(6).children(|ui| {
                            if let Some(title) = &spec.title {
                                ui.text(title.clone()).text_size(16).font_bold()
                                    .text_color(c(theme::TEXT()));
                            }
                            if !spec.tags.is_empty() {
                                ui.row().gap(6).children(|ui| {
                                    for tag in &spec.tags {
                                        crate::ui::chip(ui, tag, crate::ui::Tone::Muted, false);
                                    }
                                });
                            }
                            for (k, cell) in &spec.rows {
                                let val = match cell {
                                    fc::FrontmatterCell::Empty => String::new(),
                                    fc::FrontmatterCell::Text(s) => s.clone(),
                                    fc::FrontmatterCell::Link { text, .. } => text.clone(),
                                };
                                ui.row().w_fill().gap(12).children(|ui| {
                                    ui.text(k.clone()).w(140).text_size(12).mono()
                                        .text_color(c(theme::MUTED()));
                                    ui.text(val).text_size(12).text_color(c(theme::TEXT()));
                                });
                            }
                        });
                    }
                    crate::markdown::render(ui, &body);
                });
            });
        }
        return;
    }
    // Source view: 13px mono, 20.8 line box, 48px pinned gutter (panel bg,
    // right border, right-aligned 11px number), 16px right padding.
    let wrap = shell.file_wrap;
    ui.scroll().w(panel_w - 1).h_fill().children(|ui| {
        ui.column().w(panel_w - 1).children(|ui| {
            for (index, line) in crate::components::file_viewer::source_lines(&text).iter().take(2000).enumerate() {
                let trimmed = line.trim_start();
                let comment = trimmed.starts_with("//") || trimmed.starts_with('#')
                    || trimmed.starts_with("/*") || trimmed.starts_with('*');
                let content_w = (panel_w - 1 - 48 - 16).max(20);
                let target = shell.file_target_lines
                    .is_some_and(|(a, b)| index + 1 >= a && index + 1 <= b);
                let row = ui.row().w(panel_w - 1).min_h(21).items_start();
                let row = if target { row.bg(c(theme::SELECTED())) } else { row };
                row.children(|ui| {
                    ui.row().w(48).h(21).items_center().justify_end().pr(8)
                        .bg(c(theme::PANEL())).border_r(1, c(theme::BORDER()))
                        .children(|ui| {
                            ui.text(format!("{}", index + 1)).text_size(11).mono()
                                .line_height(20.8).text_color(c(theme::DIM()));
                        });
                    ui.row().w(panel_w - 1 - 48).pl(14).pr(2).items_start().children(|ui| {
                        let body = if wrap { line.to_string() } else { format!("{line}\u{00a0}") };
                        let t = ui.text(body).w(content_w).text_size(13).mono()
                            .line_height(20.8)
                            .text_color(c(if comment { 0x6a9955 } else { theme::TEXT() }));
                        if !wrap { t.truncate(); }
                    });
                });
            }
            if line_count > 2000 {
                ui.row().px(12).py(8).children(|ui| {
                    ui.text(format!("… 共 {line_count} 行，仅显示前 2000 行"))
                        .text_size(11).text_color(c(theme::DIM()));
                });
            }
        });
    });
}

/// Sidebar header zone (sidebar.css .sidebar-header), shared by the
/// desktop top bar and the mobile drawer (AppShell sidebarContent).
pub fn sidebar_header(shell: &mut Shell, ui: &mut Ui<'_>, w: i32, bar_h: i32) {
    ui.row().w(w.max(0)).h(bar_h).items_center().bg(c(theme::PANEL()))
        .border_r(1, c(theme::BORDER()))
        .border_b(1, c(theme::BORDER())).children(|ui| {
        ui.row().ml(7).px(4).layout_priority(5.0).items_center().children(|ui| {
            // .sidebar-brand: mono 15/700, letter-spacing -0.01em (-0.15px).
            ui.text("Pi Web").truncate().text_size(15).font_bold().mono().letter_spacing(-0.15);
        });
        ui.spacer();
        let cell = if bar_h > 36 { 44 } else { 36 };
        // Web: x120 w68 (border-box) at 1280.
        let (new_label, new_w) = if w < 208 { ("", cell) } else { ("新建", 68) };
        // No project: the New button is disabled, tooltip "选择项目…"
        // (sidebar.title={newSessionCwd ? … : t("sidebar.selectProject")}).
        if shell.no_project {
            let _ = top_cell_web_h(ui, new_label, crate::icons::WebIcon::Plus, true, new_w, 12.0, bar_h);
        } else if top_cell_web_h(ui, new_label, crate::icons::WebIcon::Plus, false, new_w, 12.0, bar_h) {
            shell.new_session();
            shell.sidebar_open_mobile = false;
        }
        if top_cell_web_state_h(ui, "", crate::icons::WebIcon::Search, false, shell.search_open, cell, 16.0, bar_h) {
            shell.search_open = !shell.search_open;
            if !shell.search_open {
                shell.search_query.clear();
            }
        }
        if top_cell_web_state_h(ui, "", crate::icons::WebIcon::Clock, false, shell.list_recent, cell, 15.0, bar_h) {
            shell.list_recent = !shell.list_recent;
        }
    });
}

pub fn top_bar(shell: &mut Shell, ui: &mut Ui<'_>) {
    let _fps = shell.fps;
    let lay = layout(ui, shell);
    let is_mobile = lay.mobile;
    // hooks/useIsMobile: narrow = max-width 480px (More collapse).
    let narrow = is_mobile && lay.width <= 480.0;
    let bar_h = if is_mobile { 44 } else { theme::TOP_BAR_H };
    let cell_outer = bar_h;
    let icon_size = if is_mobile { 16 } else { 13 };
    let title_owned;
    let title = if shell.groups.is_empty() {
        selected_session_title(shell.selected).unwrap_or("Pi Web")
    } else {
        title_owned = shell
            .groups
            .iter()
            .flat_map(|(_, rows)| rows.iter())
            .nth(shell.selected)
            .map(|row| row.title.clone())
            .unwrap_or_else(|| "Pi Web".to_string());
        &title_owned
    };

    let (_, topbar_resp) = ui.row()
        .w_fill()
        .h(bar_h)
        .px(0)
        .gap(0)
        .items_center()
        .bg(c(theme::PANEL()))
        .border_b(1, c(theme::BORDER()))
        .children_with_response(|ui| {
            // Sidebar header zone (sidebar.css .sidebar-header): brand
            // (mono 15/700, margin-left 7, padding 2 4), spacer, then
            // New/search/sort cells divided by 1px lines.
            // Collapsed sidebar: header zone must not render at all,
            // a w(0) row still paints its children over the cells.
            if lay.sidebar_w > 0 && !is_mobile {
                sidebar_header(shell, ui, lay.sidebar_w, bar_h);
            }
            // The panel toggle: 36 outer incl its 1px right border; open shows
            // the panel-left svg 16, closed the 18px hamburger (AppShell:2774).
            let sidebar_shown = if is_mobile { shell.sidebar_open_mobile } else { shell.sidebar_open };
            let sidebar_toggle_icon = if sidebar_shown {
                crate::icons::WebIcon::PanelLeft
            } else {
                crate::icons::WebIcon::Menu
            };
            let sidebar_toggle_size = if sidebar_shown { 16.0 } else { 18.0 };
            if top_cell_web_h(ui, "", sidebar_toggle_icon, false, cell_outer, sidebar_toggle_size, bar_h) {
                toggle_sidebar(shell, is_mobile);
            }
            // globals.css .top-bar-actions is a size container: at
            // max-width 879px the action labels drop, icons only.
            // The container is the centre column minus the sidebar
            // toggle and the file toggle; the centre column is what
            // the right panel leaves, so an open panel counts here.
            // (Judging by window-minus-sidebar alone kept the labels
            // with the panel open and the fixed cells pushed the
            // panel's own buttons off the window's right edge.)
            let right_display_w = ((lay.right_w as f32)
                * shell.right_panel_anim.clamp(0.0, 1.0)).round() as i32;
            let left_w = lay.width as i32 - right_display_w;
            let bar_sidebar_w = if is_mobile { 0 } else { lay.sidebar_w.max(0) };
            let actions_container_w = left_w - bar_sidebar_w - 72;
            let compact_cells = is_mobile || actions_container_w <= 879;
            // AppShell: renderChatToolbarActions(false) returns null while
            // !showChat (no session, no cwd), and debug needs show_chat too:
            // the no-project bar carries no chat actions at all.
            let show_chat = !shell.no_project;
            // AppShell: on a phone the toolbar stays (renderChatToolbarActions
            // only returns null for desktop when !showChat); narrow keeps
            // Agents (disabled without a session) and More.
            if show_chat || is_mobile {
                // Mobile toolbar (AppShell mobileToolbar): narrow keeps
                // Agents + More, the rest move into the More strip;
                // 481..640 shows the whole icon row. Desktop as before.
                // The chat's actions, then the panels they open. A compact bar
                // keeps the icons and drops the words.
                let actions: [(&str, crate::icons::WebIcon, Option<TopPanel>); 6] = [
                    ("完整历史", crate::icons::WebIcon::History, None),
                    (match shell.auto_name_status.as_str() { "naming" => "生成中…", "success" => "已更新", x if x.starts_with("error") => "生成失败", _ => "生成标题" }, crate::icons::WebIcon::Edit, None),
                    ("Agents", crate::icons::WebIcon::Agents, Some(TopPanel::Agents)),
                    ("分支", crate::icons::WebIcon::Changes, Some(TopPanel::Branches)),
                    ("系统", crate::icons::WebIcon::System, Some(TopPanel::System)),
                    ("工具", crate::icons::WebIcon::Tools, Some(TopPanel::Tools)),
                ];
                // Narrow bar: cells keep icons, drop words (the
                // 879px container query computed above).
                for (label, icon, panel) in actions {
                    if narrow && label != "Agents" {
                        continue;
                    }
                    // getAgentsBadge: member count on the Agents cell.
                    let agents_label;
                    let shown = if compact_cells { "" } else if label == "Agents" {
                        let root = crate::lib::pi_rpc_events::family_root_path(&shell.selected_path);
                        let n = crate::lib::pi_rpc_events::family_members(&root).len();
                        if n > 0 { agents_label = format!("Agents {n}"); &agents_label } else { label }
                    } else { label };
                    // AppShell:2266 sessionHasBranches gates the cell.

                    // Web cell widths are border-box incl their 1px right
                    // border: content = outer - 1, then vsep.
                    let cell_w = if is_mobile { cell_outer } else if compact_cells { 36 } else { match label {
                        "完整历史" => 86,
                        "生成标题" => 87,
                        "Agents" => 77,
                        _ => 64,
                    } };
                    let cell_active = panel.is_some() && active_top_panel() == panel;
                    let cell_icon = match label {
                        "完整历史" => crate::icons::WebIcon::History,
                        "生成标题" => crate::icons::WebIcon::Edit,
                        "分支" => crate::icons::WebIcon::Changes,
                        "Agents" => crate::icons::WebIcon::Agents,
                        "系统" => crate::icons::WebIcon::System,
                        _ => crate::icons::WebIcon::Tools,
                    };
                    let cell_icon_size = if is_mobile { 16.0 } else { match label {
                        "完整历史" | "系统" | "工具" => 12.0,
                        _ => 13.0,
                    } };
                    let clicked = top_cell_web_state_h(
                        ui,
                        shown,
                        cell_icon,
                        shell.messages.is_empty(),
                        cell_active,
                        cell_w,
                        cell_icon_size,
                        bar_h,
                    );
                    if clicked {
                        match label {
                            "完整历史" => shell.reload_history(),
                            "生成标题" => shell.generate_title(),
                            _ => {}
                        }
                        if let Some(panel) = panel {
                            let toggle = toggle_top_panel(
                                active_top_panel(),
                                panel,
                                is_mobile,
                                narrow,
                                false,
                            );
                            set_active_top_panel(toggle.panel);
                        }
                    }
                }
                if narrow {
                    let more_icon = if shell.mobile_more_open {
                        crate::icons::WebIcon::CloseX
                    } else {
                        crate::icons::WebIcon::MoreDots
                    };
                    let more_size = if shell.mobile_more_open { 15.0 } else { 17.0 };
                    if top_cell_web_state_h(ui, "", more_icon, false, shell.mobile_more_open, cell_outer, more_size, bar_h) {
                        shell.mobile_more_open = !shell.mobile_more_open;
                    }
                }
            }
            ui.spacer();
            // The session title takes the bar's free space while the sidebar is
            // hidden: its row is off screen then, so this names the chat.
            if shows_top_bar_session_title(is_mobile, shell.sidebar_open, !shell.no_project) {
                ui.text(title)
                    .text_size(12)
                    .truncate()
                    .text_color(c(theme::TEXT()));
                ui.spacer();
            }
            if shows_debug_button(show_chat) && !narrow {
                if top_cell_web_h(ui, "", crate::icons::WebIcon::Debug, false, cell_outer, if is_mobile { 16.0 } else { 13.0 }, bar_h) {
                    let toggle =
                        toggle_top_panel(active_top_panel(), TopPanel::Debug, is_mobile, false, false);
                    set_active_top_panel(toggle.panel);
                }
            }
            // The session stats: the context percent, then the compact counts.
            let usage = match shell.stats {
                Some((percent, window, _, _, _, _)) => ContextUsage {
                    percent: Some(percent),
                    context_window: window as i64,
                },
                None => ContextUsage {
                    percent: None,
                    context_window: 0,
                },
            };
            let context_text = if is_mobile {
                mobile_context_text(&usage).unwrap_or_default()
            } else {
                desktop_context_text(&usage)
            };
            // The stats/context button flexes to the space before the
            // right toggle (web: width 159.3 at 1280, 48.8 at 800, 24 at
            // 641 when squeezed), padding 0 12 gap 10, min-width 0.
            // Explicit width from the bar arithmetic so the row shrinks
            // like web instead of overflowing: window - sidebar - toggle
            // - actions(383) - debug(36) - right toggle(36), clamped
            // [24, 159].
            // renderSessionStatsButton: null without sessionStats/contextUsage
            // (new-session page) → debug's auto margin takes the whole gap,
            // landing right next to the file toggle (web 1280: x1208).
            let has_context = !context_text.is_empty() && !shell.messages.is_empty();
            // The stats button only exists with an open session showing data
            // (new-session page: renderSessionStatsButton returns null).
            let show_stats = !shell.messages.is_empty()
                && (shell.stats.is_some() || has_context);
            // Six action cells: 36 each icon-only, else their fixed
            // label widths 86+87+77+64+64+64.
            let actions_w = if is_mobile || !show_chat { 0 } else if compact_cells { 216 } else { 442 };
            let debug_w = if shows_debug_button(show_chat) { 36 } else { 0 };
            // Web: stats is content-width; spacer absorbs slack. Cap only
            // guards true overflow (was .max(24) alone: at scaled widths
            // the row squeezed and context text truncated to 13%/1…).
            // The cap is against the left column the right panel
            // leaves (left_w), not the whole window.
            let stats_w = (left_w - bar_sidebar_w - 36 - actions_w - debug_w - 36)
                .clamp(0, 340);
            if show_stats {
            let stats_active = active_top_panel() == Some(TopPanel::Session);
            let mut stats_row = ui.row().max_w(stats_w.max(0)).h_fill().px(12).gap(10).items_center();
            if stats_active {
                stats_row = stats_row.bg(c(theme::SELECTED())).border_t(2, c(theme::ACCENT()));
            }
            let (_, stats_resp) = stats_row.children_with_response(|ui| {
            if !is_mobile {
                // pi-web renderSessionStatsButton desktop order:
                // input, output, cacheRead, cost, context; 11px muted.
                let (input, output, cache, cost) = match shell.stats {
                    Some((_, _, input, output, cache, cost)) => (input, output, cache, cost),
                    None => (0, 0, 0, 0.0),
                };
                // AppShell:2465 desktop order: input (up svg), output (down
                // svg), cacheRead (rotate svg), cost; each span svg 12 +
                // gap 4; stats button gap 10.
                let mut parts: Vec<(Option<crate::icons::WebIcon>, String)> = Vec::new();
                if input > 0 {
                    parts.push((
                        Some(crate::icons::WebIcon::ArrowUp10),
                        format_compact_count(input as f64),
                    ));
                }
                if output > 0 {
                    parts.push((
                        Some(crate::icons::WebIcon::ArrowDown10),
                        format_compact_count(output as f64),
                    ));
                }
                if cache > 0 {
                    parts.push((
                        Some(crate::icons::WebIcon::Cache10),
                        format_compact_count(cache as f64),
                    ));
                }
                if cost > 0.0 {
                    parts.push((
                        None,
                        if cost >= 0.01 {
                            format!("${cost:.2}")
                        } else {
                            "<$0.01".to_string()
                        },
                    ));
                }
                if !parts.is_empty() {
                    for (icon, part) in &parts {
                        ui.row().gap(4).items_center().children(|ui| {
                            if let Some(icon) = icon {
                                crate::icons::draw(ui, *icon, 12.0, c(theme::MUTED()));
                            }
                            ui.text(part.clone()).truncate()
                                .text_size(11)
                                .text_color(c(theme::MUTED()));
                        });
                    }
                }
            }
            // renderSessionStatsButton: null while no stats/context;
            // an empty new session shows no battery/percent either.
            if !context_text.is_empty() && !shell.messages.is_empty() {
                // AppShell:2530: context svg 12 + gap 4 + "N% / window".
                ui.row().gap(4).items_center().children(|ui| {
                    let col = context_percent_color(usage.percent);
                    crate::icons::draw(ui, crate::icons::WebIcon::Context10, 12.0, c(col));
                    ui.text(context_text)
                        .text_size(11)
                        .truncate()
                        .text_color(c(col));
                });
            }
            });
            if stats_resp.clicked() {
                let toggle = toggle_top_panel(active_top_panel(), TopPanel::Session, is_mobile, false, false);
                set_active_top_panel(toggle.panel);
            }
            crate::ui::tooltip(ui, &stats_resp, "会话信息");
            }
            if is_mobile {
                // renderMinimapToggle: mobile only, disabled with no turns.
                let has_turns = shell.messages.iter().any(|m| m.role == crate::model::Role::User);
                if top_cell_web_state_h(ui, "", crate::icons::WebIcon::MinimapList, !has_turns, shell.mobile_minimap_open, cell_outer, 16.0, bar_h) {
                    shell.mobile_minimap_open = !shell.mobile_minimap_open;
                }
            }
            // Right panel toggle (AppShell renderMainFileToggle).
            if top_cell_web_h(ui, "", crate::icons::WebIcon::PanelRight, false, cell_outer, 16.0, bar_h) {
                shell.toggle_right_panel(is_mobile);
            }
            let _ = icon_size;
        });
    crate::geom::record("topbar", topbar_resp.rect());
    if narrow && shell.mobile_more_open {
        // #mobile-toolbar-actions: absolute strip right of toggle+
        // Agents+More (3*44), actions+debug, panel bg, shadow.
        let vw = lay.width as i32;
        ui.row().absolute().left(132).top(0).w((vw - 132).max(0)).h(44)
            .bg(c(theme::PANEL()))
            .children(|ui| {
                let strip: [(&str, crate::icons::WebIcon, Option<TopPanel>); 6] = [
                    ("完整历史", crate::icons::WebIcon::History, None),
                    (match shell.auto_name_status.as_str() { "naming" => "生成中…", "success" => "已更新", x if x.starts_with("error") => "生成失败", _ => "生成标题" }, crate::icons::WebIcon::Edit, None),
                    ("分支", crate::icons::WebIcon::Changes, Some(TopPanel::Branches)),
                    ("系统", crate::icons::WebIcon::System, Some(TopPanel::System)),
                    ("工具", crate::icons::WebIcon::Tools, Some(TopPanel::Tools)),
                    ("调试", crate::icons::WebIcon::Debug, Some(TopPanel::Debug)),
                ];
                for (label, icon, panel) in strip {
                    let active = panel.is_some() && active_top_panel() == panel;
                    if top_cell_web_state_h(ui, "", icon, shell.messages.is_empty(), active, 44, 16.0, 44) {
                        match label {
                            "完整历史" => shell.reload_history(),
                            "生成标题" => shell.generate_title(),
                            _ => {}
                        }
                        if let Some(panel) = panel {
                            let toggle = toggle_top_panel(active_top_panel(), panel, true, true, false);
                            set_active_top_panel(toggle.panel);
                        }
                        shell.mobile_more_open = false;
                    }
                }
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lib::lib_i18n_format::interpolate_message;
    use crate::lib::lib_i18n_messages_en::message as en_message;

    fn en(key: &str, params: &[(&str, &str)]) -> String {
        let message = en_message(key).unwrap_or_else(|| panic!("missing i18n key {key}"));
        interpolate_message(message, params)
    }

    fn t(key: &str, params: &[(&str, &str)]) -> String {
        en(key, params)
    }

    fn numbers(value: u64) -> String {
        value.to_string()
    }

    fn rect(top: f64, left: f64, width: f64, height: f64) -> BarRect {
        BarRect {
            top,
            left,
            width,
            height,
        }
    }

    // ── constants ──

    #[test]
    fn the_top_bar_constants_match_the_source() {
        assert_eq!(TOP_BAR_ICON_BUTTON_SIZE, "var(--top-bar-height)");
        assert_eq!(AGENT_PANEL_WIDTH, 420.0);
        assert_eq!(READ_ONLY_TOOL_NAMES, ["read", "grep", "find", "ls"]);
        assert_eq!(TOOL_END_REFRESH_MS, 1000);
        assert_eq!(SESSION_COPY_RESET_MS, 1400);
        assert_eq!(AUTO_NAME_SUCCESS_RESET_MS, 1800);
        assert_eq!(AUTO_NAME_ERROR_RESET_MS, 5000);
        assert_eq!(INITIAL_NEW_SESSION_DRAFT_ID, "initial");
    }

    // ── buttons ──

    #[test]
    fn the_agents_button_counts_running_subagents() {
        let label = agents_button_label(Some((3, true)), &|key, params| t(key, params));
        assert_eq!(label, "Agents: 3 running");
        // Settled subagents keep the plain title.
        assert_eq!(
            agents_button_label(Some((3, false)), &|key, params| t(key, params)),
            "Agents"
        );
        assert_eq!(
            agents_button_label(None, &|key, params| t(key, params)),
            "Agents"
        );
    }

    #[test]
    fn the_more_button_says_close_while_open() {
        assert_eq!(
            more_controls_label(true, &|key, params| t(key, params)),
            "Close"
        );
        assert_eq!(
            more_controls_label(false, &|key, params| t(key, params)),
            "More controls"
        );
    }

    #[test]
    fn only_write_tools_refresh_the_tree() {
        assert!(!should_refresh_after_tool("read", false));
        assert!(!should_refresh_after_tool("grep", false));
        assert!(!should_refresh_after_tool("find", false));
        assert!(!should_refresh_after_tool("ls", false));
        assert!(should_refresh_after_tool("write", false));
        assert!(should_refresh_after_tool("bash", false));
        // A pending refresh absorbs the next tool.
        assert!(!should_refresh_after_tool("write", true));
    }

    // ── auto-name ──

    #[test]
    fn the_auto_name_button_reads_its_four_states() {
        let t: Translate = &en;
        assert_eq!(auto_name_label(&AutoNameStatus::Idle, t), "Generate title");
        assert_eq!(auto_name_label(&AutoNameStatus::Naming, t), "Generating...");
        assert_eq!(
            auto_name_label(&AutoNameStatus::Success, t),
            "Title updated"
        );
        assert_eq!(
            auto_name_label(&AutoNameStatus::Error("boom".into()), t),
            "Generation failed"
        );
    }

    #[test]
    fn the_auto_name_button_says_why_it_cannot_run() {
        let t: Translate = &en;
        assert_eq!(
            auto_name_title(false, false, false, &AutoNameStatus::Idle, t),
            "Title generation is available after the session is saved"
        );
        assert_eq!(
            auto_name_title(true, true, true, &AutoNameStatus::Idle, t),
            "Title generation is available after the session is saved"
        );
        assert_eq!(
            auto_name_title(true, false, false, &AutoNameStatus::Idle, t),
            "Send a message before naming this session"
        );
        assert_eq!(
            auto_name_title(true, false, true, &AutoNameStatus::Error("boom".into()), t),
            "boom"
        );
        assert_eq!(
            auto_name_title(true, false, true, &AutoNameStatus::Idle, t),
            "Generate a session title"
        );
    }

    #[test]
    fn the_auto_name_button_is_disabled_without_a_named_session() {
        assert!(auto_name_disabled(false, false, true, false));
        assert!(auto_name_disabled(true, true, true, false));
        assert!(auto_name_disabled(true, false, false, false));
        assert!(auto_name_disabled(true, false, true, true));
        assert!(!auto_name_disabled(true, false, true, false));
        assert!(has_messages_for_auto_name(1, 0));
        assert!(has_messages_for_auto_name(0, 7));
        assert!(!has_messages_for_auto_name(0, 0));
    }

    #[test]
    fn the_auto_name_button_colors_and_dims_by_state() {
        assert_eq!(
            auto_name_text_color(&AutoNameStatus::Error("x".into()), false),
            theme::DANGER()
        );
        assert_eq!(
            auto_name_text_color(&AutoNameStatus::Success, false),
            theme::ACCENT()
        );
        assert_eq!(
            auto_name_text_color(&AutoNameStatus::Idle, true),
            theme::DIM()
        );
        assert_eq!(
            auto_name_text_color(&AutoNameStatus::Idle, false),
            theme::MUTED()
        );
        assert_eq!(auto_name_opacity(true, false), 0.45);
        // A naming request stays fully visible even while disabled.
        assert_eq!(auto_name_opacity(true, true), 1.0);
        assert_eq!(auto_name_opacity(false, false), 1.0);
    }

    // ── sidebar ──

    #[test]
    fn the_sidebar_query_carries_the_collapsed_choice() {
        assert_eq!(
            sidebar_search_query("", false).as_deref(),
            Some("sidebar=collapsed")
        );
        assert_eq!(sidebar_search_query("", true), None);
        assert_eq!(sidebar_search_query("sidebar=collapsed", false), None);
        assert_eq!(
            sidebar_search_query("sidebar=collapsed", true).as_deref(),
            Some("")
        );
        assert_eq!(
            sidebar_search_query("theme=dark&sidebar=collapsed", true).as_deref(),
            Some("theme=dark")
        );
        assert_eq!(
            sidebar_search_query("theme=dark", false).as_deref(),
            Some("theme=dark&sidebar=collapsed")
        );
        // `sidebar=open` reads as open, so opening changes nothing.
        assert_eq!(sidebar_search_query("sidebar=open", true), None);
    }

    #[test]
    fn the_sidebar_settles_after_its_slide() {
        assert_eq!(sidebar_settle_action(true), SidebarSettle::Clear);
        assert_eq!(sidebar_settle_action(false), SidebarSettle::After(280));
        assert_eq!(sidebar_open_for_breakpoint(true, true), false);
        assert_eq!(sidebar_open_for_breakpoint(false, true), true);
        assert_eq!(sidebar_open_for_breakpoint(false, false), false);
    }

    #[test]
    fn the_sidebar_toggle_remembers_only_the_desktop_choice() {
        let desktop = sidebar_toggle_state(true, true, false);
        assert!(!desktop.open);
        assert!(!desktop.desktop_open);
        // A phone's drawer flips the shown state but keeps the desktop preference.
        let mobile = sidebar_toggle_state(false, true, true);
        assert!(mobile.open);
        assert!(mobile.desktop_open);
    }

    #[test]
    fn the_agent_strip_lock_toggles_and_persists() {
        let (locked, saved) = toggle_agent_strip_lock(false);
        assert!(locked);
        assert_eq!(saved, ("pi-web:agent-strip-locked", true));
        let (unlocked, saved) = toggle_agent_strip_lock(true);
        assert!(!unlocked);
        assert_eq!(saved, ("pi-web:agent-strip-locked", false));
        assert!(!agent_strip_locked_from(None));
        assert!(agent_strip_locked_from(Some(true)));
    }

    // ── top panels ──

    #[test]
    fn the_agents_panel_takes_the_strip_place() {
        let bar = rect(0.0, 0.0, 900.0, 36.0);
        let pos = top_panel_position(TopPanel::Agents, bar, Some(72.0));
        assert_eq!(pos.top, 72.0);
        assert_eq!(pos.left, 0.0);
        assert_eq!(pos.width, 420.0);
        // Without a strip it drops from the bar's bottom, still capped.
        let pos = top_panel_position(TopPanel::Agents, bar, None);
        assert_eq!(pos.top, 36.0);
        // A narrow bar narrows the panel with it.
        let narrow = rect(0.0, 10.0, 320.0, 36.0);
        assert_eq!(
            top_panel_position(TopPanel::Agents, narrow, None).width,
            320.0
        );
        assert_eq!(
            top_panel_position(TopPanel::Agents, narrow, None).left,
            10.0
        );
    }

    #[test]
    fn every_other_panel_drops_from_the_bars_bottom() {
        let bar = rect(4.0, 8.0, 640.0, 36.0);
        for panel in [
            TopPanel::Branches,
            TopPanel::System,
            TopPanel::Tools,
            TopPanel::Session,
            TopPanel::Debug,
        ] {
            let pos = top_panel_position(panel, bar, Some(72.0));
            assert_eq!(pos.top, 40.0);
            assert_eq!(pos.left, 8.0);
            assert_eq!(pos.width, 640.0);
        }
    }

    #[test]
    fn the_panel_toggle_swaps_and_closes() {
        let first = toggle_top_panel(None, TopPanel::Agents, false, false, false);
        assert_eq!(first.panel, Some(TopPanel::Agents));
        assert!(!first.close_sidebar);
        let again = toggle_top_panel(
            Some(TopPanel::Agents),
            TopPanel::Agents,
            false,
            false,
            false,
        );
        assert_eq!(again.panel, None);
        // Another panel takes its place.
        let other = toggle_top_panel(
            Some(TopPanel::Agents),
            TopPanel::Branches,
            false,
            false,
            false,
        );
        assert_eq!(other.panel, Some(TopPanel::Branches));
        // A phone closes the drawer; a narrow phone keeps its More menu open.
        let mobile = toggle_top_panel(None, TopPanel::System, true, true, true);
        assert!(mobile.close_sidebar);
        assert!(mobile.open_mobile_more);
        let wide_phone = toggle_top_panel(None, TopPanel::System, true, false, true);
        assert!(!wide_phone.open_mobile_more);
    }

    #[test]
    fn the_system_panels_load_their_info_when_opening() {
        assert!(system_info_toggle_loads(None, TopPanel::System));
        assert!(!system_info_toggle_loads(
            Some(TopPanel::System),
            TopPanel::System
        ));
        assert!(system_info_toggle_loads(
            Some(TopPanel::Tools),
            TopPanel::System
        ));
    }

    #[test]
    fn only_what_it_shows_closes_a_panel() {
        assert_eq!(
            panel_closed_by(Some(TopPanel::Branches), TopPanel::Branches),
            None
        );
        assert_eq!(
            panel_closed_by(Some(TopPanel::Agents), TopPanel::Branches),
            Some(TopPanel::Agents)
        );
        assert_eq!(panel_closed_by(None, TopPanel::Branches), None);
    }

    #[test]
    fn the_phone_minimap_never_stacks_with_another_panel() {
        assert!(mobile_minimap_stays_open(false, false, None, false));
        assert!(!mobile_minimap_stays_open(true, false, None, false));
        assert!(!mobile_minimap_stays_open(false, true, None, false));
        assert!(!mobile_minimap_stays_open(
            false,
            false,
            Some(TopPanel::Debug),
            false
        ));
        assert!(!mobile_minimap_stays_open(false, false, None, true));
    }

    #[test]
    fn the_toolbar_belongs_to_the_session_it_was_read_from() {
        assert_eq!(toolbar_feed_for(Some(4), 4), Some(4));
        assert_eq!(toolbar_feed_for(Some(4), 5), None);
        assert_eq!(toolbar_feed_for(None, 5), None);
    }

    #[test]
    fn the_file_panel_is_full_width_only_when_expanded_on_a_desktop() {
        assert!(right_panel_full_width(true, true, false));
        assert!(!right_panel_full_width(true, true, true));
        assert!(!right_panel_full_width(false, true, false));
        assert!(!right_panel_full_width(true, false, false));
        assert!(reclamps_on_open(true));
        assert!(!reclamps_on_open(false));
    }

    // ── session stats ──

    fn stats() -> SessionStatsView {
        SessionStatsView {
            tokens: StatsTokens {
                input: 45_800_000,
                output: 304_000,
                cache_read: 735_500_000,
                cache_write: 1000,
                total: 781_604_000,
            },
            cost: 12.3456,
            user_messages: 3,
            assistant_messages: 4,
            tool_calls: 5,
            tool_results: 5,
            total_messages: 12,
            total_active_ms: 65_000.0,
            session_id: "a1b2c3d4".to_string(),
            session_file: Some("/sessions/a.jsonl".to_string()),
            session_name: Some("Refactor".to_string()),
            context_usage: None,
        }
    }

    #[test]
    fn the_context_color_warns_past_seventy_and_ninety() {
        assert_eq!(context_percent_color(None), theme::MUTED());
        assert_eq!(context_percent_color(Some(70.0)), theme::MUTED());
        assert_eq!(context_percent_color(Some(70.1)), theme::AMBER());
        assert_eq!(context_percent_color(Some(90.0)), theme::AMBER());
        assert_eq!(context_percent_color(Some(90.1)), theme::DANGER());
    }

    #[test]
    fn the_context_text_rounds_its_percentage() {
        let usage = ContextUsage {
            percent: Some(7.4),
            context_window: 1_000_000,
        };
        assert_eq!(desktop_context_text(&usage), "7% / 1.0M");
        assert_eq!(mobile_context_text(&usage).as_deref(), Some("7%"));
        let unknown = ContextUsage {
            percent: None,
            context_window: 200_000,
        };
        assert_eq!(desktop_context_text(&unknown), "? / 200k");
        assert_eq!(mobile_context_text(&unknown), None);
    }

    #[test]
    fn the_stats_button_title_is_the_panel_name_without_numbers() {
        let stats = SessionStatsView::default();
        let tooltip = session_stats_tooltip(&stats, None, &en, &numbers);
        assert_eq!(tooltip, "");
        assert_eq!(stats_button_title(&tooltip, &en), "Session info");
        assert_eq!(stats_button_title("a | b", &en), "a | b");
    }

    #[test]
    fn the_stats_tooltip_lists_tokens_cost_and_context() {
        let stats = stats();
        let usage = ContextUsage {
            percent: Some(52.25),
            context_window: 1_000_000,
        };
        let tooltip = session_stats_tooltip(&stats, Some(&usage), &en, &numbers);
        assert_eq!(
            tooltip,
            "Input: 45800000  |  Output: 304000  |  Cache Read: 735500000  |  Cache Write: 1000  |  Cost: $12.3456  |  Context: 52.2% / 1000000"
        );
        // No percentage reads as a question mark, one decimal as in the source.
        let unknown = ContextUsage {
            percent: None,
            context_window: 200_000,
        };
        let tooltip = session_stats_tooltip(&stats, Some(&unknown), &en, &numbers);
        assert!(tooltip.ends_with("Context: ? / 200000"), "{tooltip}");
    }

    #[test]
    fn the_stats_tooltip_skips_empty_parts() {
        let mut stats = stats();
        stats.tokens = StatsTokens::default();
        stats.cost = 0.0;
        assert_eq!(session_stats_tooltip(&stats, None, &en, &numbers), "");
        // Tokens without a cost list no cost line.
        stats.tokens.input = 10;
        let tooltip = session_stats_tooltip(&stats, None, &en, &numbers);
        assert!(!tooltip.contains("Cost"), "{tooltip}");
        assert!(tooltip.starts_with("Input: 10"), "{tooltip}");
    }

    #[test]
    fn the_stats_button_shows_only_with_something_to_show() {
        assert!(shows_session_stats_button(false, true, true, false));
        assert!(shows_session_stats_button(false, true, false, true));
        assert!(!shows_session_stats_button(false, false, true, true));
        assert!(!shows_session_stats_button(false, true, false, false));
        // A phone's bar always shows it: it is the only place the numbers are.
        assert!(shows_session_stats_button(true, false, false, false));
        assert!(stats_button_covered(true, true, true));
        assert!(!stats_button_covered(true, false, true));
        assert!(!stats_button_covered(false, true, true));
    }

    #[test]
    fn the_phone_stats_button_needs_one_positive_value() {
        let tokens = StatsTokens {
            input: 0,
            output: 0,
            cache_read: 100,
            cache_write: 0,
            total: 100,
        };
        // Cache-only usage shows nothing on a phone.
        assert!(!stats_has_mobile_values(Some(&tokens), None, None));
        assert!(stats_has_mobile_values(None, Some("$0.12"), None));
        assert!(stats_has_mobile_values(None, None, Some("7%")));
        let positive = StatsTokens {
            input: 5,
            ..StatsTokens::default()
        };
        assert!(stats_has_mobile_values(Some(&positive), None, None));
        assert!(!stats_has_mobile_values(None, None, None));
    }

    #[test]
    fn the_cost_text_comes_from_the_shared_formatter() {
        assert_eq!(stats_cost_text(0.0), None);
        assert_eq!(stats_cost_text(12.3456).as_deref(), Some("$12.35"));
        assert_eq!(stats_cost_text(0.001).as_deref(), Some("<$0.01"));
    }

    // ── session info ──

    #[test]
    fn the_session_info_rows_follow_the_stats() {
        let stats = stats();
        let rows = session_info_rows(&stats, Some("Forked session"), Some("1m 5s"), &en);
        assert_eq!(rows.len(), 5);
        assert_eq!(rows[0].label, "Name");
        assert_eq!(rows[0].value, "Refactor");
        assert_eq!(rows[0].copy_field, None);
        assert_eq!(rows[1].label, "Session File");
        assert_eq!(rows[1].value, "/sessions/a.jsonl");
        assert_eq!(rows[1].copy_field, Some(SessionCopyField::File));
        assert_eq!(rows[2].label, "ID");
        assert_eq!(rows[2].value, "a1b2c3d4");
        assert_eq!(rows[2].copy_field, Some(SessionCopyField::Id));
        assert_eq!(rows[3].label, "Active Time");
        assert_eq!(rows[3].value, "1m 5s");
        assert_eq!(rows[4].label, "Forked from");
        assert!(rows[4].opens_session);
    }

    #[test]
    fn a_session_without_a_file_says_it_is_in_memory() {
        let mut stats = stats();
        stats.session_file = None;
        stats.session_name = None;
        let rows = session_info_rows(&stats, None, None, &en);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].label, "Session File");
        assert_eq!(rows[0].value, "In-memory");
        assert!(!rows[0].opens_session);
    }

    #[test]
    fn the_project_rows_show_only_what_the_session_has() {
        let rows = project_info_rows(Some("/repo/wt"), Some("/repo"), Some("main"), true, &en);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].value, "/repo");
        assert_eq!(rows[0].copy_field, Some(SessionCopyField::ProjectDir));
        assert_eq!(rows[1].value, "main");
        assert_eq!(rows[1].copy_field, Some(SessionCopyField::GitBranch));
        assert_eq!(rows[2].value, "/repo/wt");
        assert_eq!(rows[2].copy_field, Some(SessionCopyField::GitWorktree));
        // A plain session in its project root: the cwd, and nothing else.
        let rows = project_info_rows(Some("/repo"), None, None, false, &en);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].value, "/repo");
        // No folder at all: no rows.
        assert!(project_info_rows(None, None, Some("main"), false, &en).is_empty());
    }

    #[test]
    fn the_message_rows_count_every_kind() {
        let stats = stats();
        let rows = message_rows(&stats, &en, &numbers);
        assert_eq!(rows.len(), 5);
        assert_eq!(rows[0], ("User".to_string(), "3".to_string()));
        assert_eq!(rows[1], ("Assistant".to_string(), "4".to_string()));
        assert_eq!(rows[2], ("Tool Calls".to_string(), "5".to_string()));
        assert_eq!(rows[3], ("Tool Results".to_string(), "5".to_string()));
        assert_eq!(rows[4], ("Total".to_string(), "12".to_string()));
    }

    #[test]
    fn the_cache_hit_rate_divides_by_every_input_token() {
        let tokens = StatsTokens {
            input: 500,
            cache_read: 500,
            cache_write: 0,
            ..StatsTokens::default()
        };
        assert_eq!(cache_hit_rate(&tokens).as_deref(), Some("50.0%"));
        let tokens = StatsTokens {
            input: 500,
            cache_read: 250,
            cache_write: 250,
            ..StatsTokens::default()
        };
        assert_eq!(cache_hit_rate(&tokens).as_deref(), Some("25.0%"));
        // Nothing cached, or nothing read at all.
        let none = StatsTokens {
            input: 100,
            ..StatsTokens::default()
        };
        assert_eq!(cache_hit_rate(&none), None);
        assert_eq!(cache_hit_rate(&StatsTokens::default()), None);
    }

    #[test]
    fn the_token_rows_grow_with_what_was_used() {
        let stats = stats();
        let usage = ContextUsage {
            percent: Some(52.25),
            context_window: 1_000_000,
        };
        let rows = token_rows(&stats, Some(&usage), &en, &numbers);
        let labels: Vec<&str> = rows.iter().map(|(label, _)| label.as_str()).collect();
        assert_eq!(
            labels,
            [
                "Input",
                "Output",
                "Cache Read",
                "Cache Write",
                "Total",
                "Cost",
                "Context",
                "Avg cache hit rate"
            ]
        );
        assert_eq!(rows[5].1, "$12.3456");
        assert_eq!(rows[6].1, "52.2% / 1.0M");
        assert_eq!(
            rows[7].1,
            format!("{:.1}%", 735_500_000.0 / 781_301_000.0 * 100.0)
        );
        // Nothing cached and no cost: three rows and the total only.
        let bare = SessionStatsView {
            tokens: StatsTokens {
                input: 10,
                output: 5,
                total: 15,
                ..StatsTokens::default()
            },
            ..SessionStatsView::default()
        };
        let rows = token_rows(&bare, None, &en, &numbers);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[2], ("Total".to_string(), "15".to_string()));
    }

    #[test]
    fn the_info_panel_prefers_the_toolbars_context_usage() {
        let toolbar = ContextUsage {
            percent: Some(50.0),
            context_window: 1000,
        };
        let stats_usage = ContextUsage {
            percent: Some(10.0),
            context_window: 2000,
        };
        assert_eq!(
            info_panel_context_usage(Some(toolbar), Some(stats_usage)),
            Some(toolbar)
        );
        assert_eq!(
            info_panel_context_usage(None, Some(stats_usage)),
            Some(stats_usage)
        );
        assert_eq!(info_panel_context_usage(None, None), None);
    }

    #[test]
    fn every_copy_field_has_its_own_tooltip() {
        let fields = [
            (SessionCopyField::File, "Copy file path"),
            (SessionCopyField::Id, "Copy session ID"),
            (SessionCopyField::ProjectDir, "Copy project directory"),
            (SessionCopyField::GitBranch, "Copy git branch"),
            (SessionCopyField::GitWorktree, "Copy worktree path"),
        ];
        for (field, expected) in fields {
            assert_eq!(copy_button_title(field, false, &en), expected);
            assert_eq!(copy_button_title(field, true, &en), "Copied");
        }
    }

    // ── panel tabs ──

    fn file_tab(id: &str, path: &str) -> crate::components::file_tab_state::Tab {
        crate::components::file_tab_state::Tab::file(id, id, path)
    }

    fn terminal(id: &str, cwd: &str, n: u32) -> TerminalTabView {
        TerminalTabView {
            id: id.to_string(),
            cwd: cwd.to_string(),
            n,
            closing: false,
        }
    }

    fn agent(session_id: &str, label: &str, side: bool) -> AgentTabView {
        AgentTabView {
            session_id: session_id.to_string(),
            label: label.to_string(),
            side,
        }
    }

    fn long_lived(id: &str, label: &str) -> LongLivedTabView {
        LongLivedTabView {
            id: id.to_string(),
            label: label.to_string(),
            request_id: "req".to_string(),
        }
    }

    #[test]
    fn the_panel_tabs_follow_their_four_kinds() {
        let files = vec![file_tab("file:/a.rs", "/a.rs")];
        let terminals = vec![terminal("term:1", "/repo", 1)];
        let agents = vec![agent("s1", "Sub-agent", false)];
        let long_lived_tabs = vec![long_lived("extension:req", "Panel")];
        let ids = panel_tab_ids(&files, &terminals, &agents, &long_lived_tabs);
        assert_eq!(ids, ["file:/a.rs", "term:1", "agent:s1", "extension:req"]);
        assert_eq!(panel_tab_ids(&[], &[], &[], &[]), Vec::<String>::new());
    }

    #[test]
    fn a_terminal_tab_names_its_folder_and_number() {
        assert_eq!(
            terminal_tab_view_label(&terminal("t", "/repo/app", 1)),
            "app"
        );
        assert_eq!(
            terminal_tab_view_label(&terminal("t", "/repo/app", 2)),
            "app (2)"
        );
        // A path without a name falls back to the whole path.
        assert_eq!(terminal_tab_view_label(&terminal("t", "/", 1)), "/");
    }

    #[test]
    fn an_agent_tab_shows_a_side_chats_own_name() {
        assert_eq!(
            agent_tab_label(&agent("s", "Sub-agent", false), Some("Side chat 1")),
            "Sub-agent"
        );
        assert_eq!(
            agent_tab_label(&agent("s", "Side chat", true), Some("Side chat 1")),
            "Side chat 1"
        );
        // Without a family title the opened label stays.
        assert_eq!(
            agent_tab_label(&agent("s", "Side chat", true), None),
            "Side chat"
        );
        assert_eq!(
            long_lived_tab_label(&long_lived("extension:r", ""), &en),
            "Extension panel"
        );
        assert_eq!(
            long_lived_tab_label(&long_lived("extension:r", "Terminal"), &en),
            "Terminal"
        );
    }

    #[test]
    fn the_kept_file_tabs_skip_audio_and_video() {
        let tabs = vec![
            file_tab("file:/a.rs", "/a.rs"),
            file_tab("file:/b.mp3", "/b.mp3"),
            file_tab("file:/c.mp4", "/c.mp4"),
            file_tab("file:/d.rs", "/d.rs"),
        ];
        // The active media tab stays mounted while it is the one shown.
        let kept = effective_kept_file_tab_ids(&[], &tabs, Some("file:/b.mp3"));
        assert_eq!(kept, ["file:/b.mp3"]);
        // The kept list keeps what it already held; a fresh list holds only
        // the active tab (the source only ever grows the previous list).
        let kept =
            effective_kept_file_tab_ids(&["file:/d.rs".to_string()], &tabs, Some("file:/a.rs"));
        assert_eq!(kept, ["file:/a.rs", "file:/d.rs"]);
        assert_eq!(crate::components::file_tab_state::MAX_KEPT_FILE_TABS, 3);
    }

    #[test]
    fn the_mounted_file_tabs_keep_their_own_order() {
        let tabs = vec![
            file_tab("file:/b.rs", "/b.rs"),
            file_tab("file:/a.rs", "/a.rs"),
            file_tab("file:/c.rs", ""),
        ];
        let kept = vec!["file:/a.rs".to_string(), "file:/b.rs".to_string()];
        assert_eq!(
            mounted_file_tab_ids(&tabs, &kept),
            ["file:/b.rs", "file:/a.rs"]
        );
    }

    #[test]
    fn the_panel_tab_order_key_is_json() {
        assert_eq!(panel_tab_ids_key(&[]), "[]");
        assert_eq!(
            panel_tab_ids_key(&["file:/a b.rs".to_string(), "agent:s".to_string()]),
            "[\"file:/a b.rs\",\"agent:s\"]"
        );
        assert_eq!(panel_tab_ids_key(&["a\"b".to_string()]), "[\"a\\\"b\"]");
    }

    #[test]
    fn the_saved_order_loses_only_the_closed_tabs() {
        let order = vec!["a".to_string(), "b".to_string()];
        let strip = vec!["a".to_string(), "b".to_string(), "c".to_string()];
        assert_eq!(prune_panel_tab_order(&order, &strip), order);
        let strip = vec!["b".to_string(), "c".to_string()];
        assert_eq!(prune_panel_tab_order(&order, &strip), vec!["b".to_string()]);
    }

    #[test]
    fn a_tab_id_says_which_kind_it_is() {
        assert_eq!(tab_kind_of("extension:req"), TabIdKind::Extension);
        assert_eq!(tab_kind_of("agent:s1"), TabIdKind::Agent);
        assert_eq!(tab_kind_of("file:/a.rs"), TabIdKind::File);
        assert_eq!(tab_kind_of("term:1"), TabIdKind::Other);
    }

    #[test]
    fn closing_a_tab_picks_the_asking_kind() {
        let terminals = vec!["term:1".to_string()];
        assert_eq!(
            close_tab_action("extension:req", &terminals, None, "", false),
            CloseTabAction::CloseLongLivedUi("req".to_string())
        );
        assert_eq!(
            close_tab_action("term:1", &terminals, None, "", false),
            CloseTabAction::MarkTerminalClosing("term:1".to_string())
        );
        assert_eq!(
            close_tab_action("file:/a.rs", &terminals, Some("/a.rs"), "a.rs", true),
            CloseTabAction::ConfirmFileEdit {
                tab_id: "file:/a.rs".to_string(),
                file_path: "/a.rs".to_string(),
                label: "a.rs".to_string(),
            }
        );
        assert_eq!(
            close_tab_action("file:/a.rs", &terminals, Some("/a.rs"), "a.rs", false),
            CloseTabAction::Close("file:/a.rs".to_string())
        );
        // A tab without a file path never asks.
        assert_eq!(
            close_tab_action("file:/a.rs", &terminals, None, "a.rs", true),
            CloseTabAction::Close("file:/a.rs".to_string())
        );
    }

    #[test]
    fn the_panel_falls_back_to_the_last_tab_left() {
        let strip = vec!["a".to_string(), "b".to_string(), "c".to_string()];
        assert_eq!(
            tab_after_closing(&strip, &["c".to_string()]).as_deref(),
            Some("b")
        );
        assert_eq!(
            tab_after_closing(&strip, &["c".to_string(), "b".to_string()]).as_deref(),
            Some("a")
        );
        assert_eq!(
            tab_after_closing(&strip, &["a".to_string(), "b".to_string(), "c".to_string()]),
            None
        );
        assert!(terminal_close_replacement(Some("restart")));
        assert!(!terminal_close_replacement(Some("close")));
        assert!(!terminal_close_replacement(None));
    }

    #[test]
    fn a_long_lived_tab_shows_once_unseen_and_closes_when_gone() {
        let ids = vec!["extension:a".to_string(), "extension:b".to_string()];
        let seen = vec!["extension:a".to_string()];
        assert_eq!(long_lived_opened(&ids, &seen), ["extension:b"]);
        assert_eq!(
            newest_long_lived_tab(&long_lived_opened(&ids, &seen)).as_deref(),
            Some("extension:b")
        );
        assert_eq!(newest_long_lived_tab(&[]), None);
        let previous = vec!["extension:a".to_string(), "extension:b".to_string()];
        let ids = vec!["extension:b".to_string()];
        assert_eq!(long_lived_closed(&previous, &ids), ["extension:a"]);
        assert!(long_lived_closed(&previous, &previous).is_empty());
    }

    // ── shell decisions ──

    #[test]
    fn the_chat_shows_with_a_session_or_a_folder() {
        assert!(show_chat(true, None));
        assert!(show_chat(false, Some("/repo")));
        assert!(!show_chat(false, None));
        assert_eq!(
            effective_new_session_cwd(Some("/a"), true, Some("/b")).as_deref(),
            Some("/a")
        );
        assert_eq!(
            effective_new_session_cwd(None, false, Some("/b")).as_deref(),
            Some("/b")
        );
        assert_eq!(effective_new_session_cwd(None, true, Some("/b")), None);
        assert_eq!(effective_new_session_cwd(None, false, None), None);
    }

    #[test]
    fn a_fresh_composer_has_its_draft_key() {
        assert_eq!(
            new_session_draft_key(false, Some("/repo"), "initial").as_deref(),
            Some("new:initial:/repo")
        );
        assert_eq!(new_session_draft_key(true, Some("/repo"), "x"), None);
        assert_eq!(new_session_draft_key(false, None, "x"), None);
    }

    #[test]
    fn the_window_title_names_the_active_folder() {
        assert_eq!(window_title(Some("pi-web")), "pi-web - Pi Web");
        assert_eq!(window_title(Some("")), "Pi Web");
        assert_eq!(window_title(None), "Pi Web");
        assert_eq!(active_cwd_name(Some("/repo/app")).as_deref(), Some("app"));
        assert_eq!(active_cwd_name(Some("/")).as_deref(), Some("/"));
        assert_eq!(active_cwd_name(None), None);
    }

    #[test]
    fn recent_projects_need_a_root_or_a_folder() {
        assert!(has_recent_projects(&[None], &["/repo"]));
        assert!(has_recent_projects(&[Some("/repo")], &["/repo/wt"]));
        assert!(!has_recent_projects(&[None], &[""]));
        assert!(!has_recent_projects(&[], &[]));
    }

    #[test]
    fn the_settings_footer_needs_a_project_for_skills() {
        assert!(settings_footer_disabled("skills", None));
        assert!(!settings_footer_disabled("skills", Some("/repo")));
        assert!(!settings_footer_disabled("models", None));
    }

    #[test]
    fn the_trust_banner_shows_only_for_an_untrusted_project() {
        assert!(shows_trust_warning(true, true, false));
        assert!(!shows_trust_warning(true, true, true));
        assert!(!shows_trust_warning(true, false, false));
        assert!(!shows_trust_warning(false, true, false));
    }

    #[test]
    fn an_agent_end_notifies_only_a_visible_page() {
        assert!(should_notify_agent_end(false, false, false, true));
        assert!(!should_notify_agent_end(true, false, false, true));
        assert!(!should_notify_agent_end(false, true, false, true));
        assert!(!should_notify_agent_end(false, false, true, true));
        assert!(!should_notify_agent_end(false, false, false, false));
    }

    #[test]
    fn the_debug_button_and_the_bar_title_need_a_chat() {
        assert!(shows_debug_button(true));
        assert!(!shows_debug_button(false));
        assert!(shows_top_bar_session_title(false, false, true));
        assert!(!shows_top_bar_session_title(false, true, true));
        assert!(!shows_top_bar_session_title(false, false, false));
        assert!(!shows_top_bar_session_title(true, false, true));
        assert!(minimap_toggle_unavailable(false, true));
        assert!(minimap_toggle_unavailable(true, false));
        assert!(!minimap_toggle_unavailable(true, true));
    }
}

#[cfg(test)]
mod app_shell_depth_tests {
    use super::*;

    #[test]
    fn agent_strip_and_top_panel_toggles() {
        assert_eq!(toggle_agent_strip_lock(false), (true, (AGENT_STRIP_LOCK_STORAGE_KEY, true)));
        assert_eq!(toggle_agent_strip_lock(true), (false, (AGENT_STRIP_LOCK_STORAGE_KEY, false)));
        assert!(agent_strip_locked_from(Some(true)));
        assert!(!agent_strip_locked_from(None));
        assert_eq!(system_info_toggle_loads(None, TopPanel::Tools), true);
        assert_eq!(system_info_toggle_loads(Some(TopPanel::Tools), TopPanel::Tools), false);
        assert_eq!(panel_closed_by(Some(TopPanel::Agents), TopPanel::Agents), None);
        assert_eq!(panel_closed_by(Some(TopPanel::Branches), TopPanel::Agents), Some(TopPanel::Branches));
    }

    #[test]
    fn top_panel_positions_and_phone_rules() {
        let bar = BarRect { top: 10.0, left: 0.0, width: 1400.0, height: 40.0 };
        assert_eq!(bar.bottom(), 50.0);
        let agents = top_panel_position(TopPanel::Agents, bar, Some(120.0));
        assert_eq!(agents, TopPanelPos { top: 120.0, left: 0.0, width: AGENT_PANEL_WIDTH });
        let no_strip = top_panel_position(TopPanel::Agents, bar, None);
        assert_eq!(no_strip.top, 50.0);
        let other = top_panel_position(TopPanel::Tools, bar, Some(120.0));
        assert_eq!(other, TopPanelPos { top: 50.0, left: 0.0, width: 1400.0 });
        let narrow = BarRect { top: 0.0, left: 0.0, width: 300.0, height: 40.0 };
        assert_eq!(top_panel_position(TopPanel::Agents, narrow, None).width, AGENT_PANEL_WIDTH.min(300.0));

        let toggle = toggle_top_panel(Some(TopPanel::Agents), TopPanel::Agents, true, true, true);
        assert_eq!(toggle.panel, None);
        assert!(toggle.close_sidebar);
        assert!(toggle.open_mobile_more);
        let open = toggle_top_panel(None, TopPanel::Tools, false, false, false);
        assert_eq!(open.panel, Some(TopPanel::Tools));
        assert!(!open.close_sidebar);
        assert!(!open.open_mobile_more);
        assert!(mobile_minimap_stays_open(false, false, None, false));
        assert!(!mobile_minimap_stays_open(true, false, None, false));
        assert!(!mobile_minimap_stays_open(false, false, Some(TopPanel::Debug), false));
        assert_eq!(toolbar_feed_for(Some(3), 3), Some(3));
        assert_eq!(toolbar_feed_for(Some(3), 4), None);
        assert_eq!(toolbar_feed_for(None, 4), None);
    }

    #[test]
    fn shell_visibility_decisions() {
        assert!(right_panel_full_width(true, true, false));
        assert!(!right_panel_full_width(true, true, true));
        assert!(!right_panel_full_width(true, false, false));
        assert!(reclamps_on_open(true));
        assert!(!reclamps_on_open(false));
        assert!(shows_session_stats_button(false, true, true, false));
        assert!(!shows_session_stats_button(false, false, true, true));
        assert!(shows_session_stats_button(true, false, false, false));
        assert!(stats_button_covered(true, true, true));
        assert!(!stats_button_covered(false, true, true));
        assert!(shows_trust_warning(true, true, false));
        assert!(!shows_trust_warning(true, true, true));
        assert!(should_notify_agent_end(false, false, false, true));
        assert!(!should_notify_agent_end(true, false, false, true));
        assert!(!should_notify_agent_end(false, true, false, true));
        assert!(!should_notify_agent_end(false, false, false, false));
        assert_eq!(shows_debug_button(true), true);
        assert_eq!(shows_debug_button(false), false);
        assert!(shows_top_bar_session_title(false, false, true));
        assert!(!shows_top_bar_session_title(true, false, true));
        assert!(!shows_top_bar_session_title(false, true, true));
        assert!(!shows_top_bar_session_title(false, false, false));
        assert!(minimap_toggle_unavailable(true, false));
        assert!(!minimap_toggle_unavailable(true, true));
    }

    #[test]
    fn titles_and_new_session_draft_keys() {
        assert_eq!(new_session_draft_key(false, Some("/work"), "d1"), Some("new:d1:/work".to_string()));
        assert_eq!(new_session_draft_key(true, Some("/work"), "d1"), None);
        assert_eq!(new_session_draft_key(false, None, "d1"), None);
        assert_eq!(window_title(Some("demo")), "demo - Pi Web");
        assert_eq!(window_title(Some("")), "Pi Web");
        assert_eq!(window_title(None), "Pi Web");
        assert_eq!(active_cwd_name(Some("/home/me/demo")), Some("demo".to_string()));
        assert_eq!(active_cwd_name(Some("/")), Some("/".to_string()));
        assert_eq!(active_cwd_name(None), None);
        assert!(has_recent_projects(&[None, Some("/p")], &["", "/x"]));
        assert!(has_recent_projects(&[None], &["/x"]));
        assert!(!has_recent_projects(&[None], &[""]));
        assert!(settings_footer_disabled("skills", None));
        assert!(!settings_footer_disabled("skills", Some("/work")));
        assert!(!settings_footer_disabled("models", None));
    }
}

fn terminal_view(shell: &mut Shell, ui: &mut Ui<'_>, id: &str, panel_w: i32) {
    // xterm-like: mono 12.5, cell ~7.5x15, dark bg, scrollback above grid.
    let cell_w = 7.5f32;
    let cell_h = 15i32;
    let cols = (((panel_w - 16) as f32) / cell_w).floor().max(20.0) as u16;
    let rows = 40u16;
    let Some(term) = shell.terminals.iter_mut().find(|t| t.id == id) else {
        ui.column().w_fill().h_fill().items_center().justify_center().children(|ui| {
            ui.text("终端已关闭").text_size(12).text_color(c(theme::DIM()));
        });
        return;
    };
    term.resize(cols, rows);
    term.pump();
    // Input capture: invisible field collects typed text; control keys via take_key.
    let mut send: Vec<u8> = Vec::new();
    if ui.take_key(cpui::Key::Enter) { send.extend_from_slice(b"\r"); }
    if ui.take_key(cpui::Key::Backspace) { send.push(0x7f); }
    if ui.take_key(cpui::Key::Tab) { send.push(b'\t'); }
    if ui.take_key(cpui::Key::Escape) { send.push(0x1b); }
    let app_cursor = shell.terminals.iter().find(|t| t.id == id).map(|t| t.app_cursor()).unwrap_or(false);
    let arrow = |last: u8| -> Vec<u8> { if app_cursor { vec![0x1b, b'O', last] } else { vec![0x1b, b'[', last] } };
    if ui.take_key(cpui::Key::Up) { send.extend(arrow(b'A')); }
    if ui.take_key(cpui::Key::Down) { send.extend(arrow(b'B')); }
    if ui.take_key(cpui::Key::Right) { send.extend(arrow(b'C')); }
    if ui.take_key(cpui::Key::Left) { send.extend(arrow(b'D')); }
    if !send.is_empty() {
        if let Some(term) = shell.terminals.iter_mut().find(|t| t.id == id) {
            term.write(&send);
        }
    }
    let term = shell.terminals.iter().find(|t| t.id == id).unwrap();
    let (lines, cursor_pos) = term.snapshot();
    let cursor_visible = term.cursor_visible();
    let total = lines.len();
    let show = total.min(60);
    let start = total - show;
    ui.column().w(panel_w - 1).h_fill().bg(c(theme::BG())).px(8).py(6).children(|ui| {
        ui.scroll().w_fill().h_fill().children(|ui| {
            ui.column().w_fill().children(|ui| {
                for (ri, row) in lines[start..].iter().enumerate() {
                    // group runs by fg/bold/italic/underline; wide spacer
                    // cells carry no glyph (the wide char covers 2 cells).
                    let grid_row = start + ri;
                    let cursor_here = cursor_visible && grid_row == cursor_pos.0;
                    let mut runs: Vec<(String, u32, bool, bool, bool)> = Vec::new();
                    for (ci, cell) in row.iter().enumerate() {
                        if cell.wide_spacer { continue; }
                        let in_sel = shell.term_sel.map(|(r0, c0, r1, c1)| {
                            let (a, b) = if (r0, c0) <= (r1, c1) { ((r0, c0), (r1, c1)) } else { ((r1, c1), (r0, c0)) };
                            (grid_row, ci) >= a && (grid_row, ci) <= b
                        }).unwrap_or(false);
                        let (ch, fg) = if in_sel {
                            (cell.ch, 0x1a1a1a)
                        } else if cursor_here && ci == cursor_pos.1 {
                            (if cell.ch == ' ' { '█' } else { cell.ch }, 0x1a1a1a)
                        } else {
                            (cell.ch, cell.fg)
                        };
                        let bg = if cursor_here && ci == cursor_pos.1 { 0xe8e8e8 } else { cell.bg };
                        let _ = bg;
                        match runs.last_mut() {
                            Some((text, f, b, i, u)) if *f == fg && *b == cell.bold && *i == cell.italic && *u == cell.underline => text.push(ch),
                            _ => runs.push((ch.to_string(), fg, cell.bold, cell.italic, cell.underline)),
                        }
                    }
                    let (_, row_resp) = ui.row().w_fill().h(cell_h).items_center().children_with_response(|ui| {
                        for (text, fg, bold, italic, _underline) in &runs {
                            let mut t = ui.text(text.trim_end_matches(' ')).text_size(12).mono().line_height(12.0 * crate::components::terminal_panel::TERMINAL_LINE_HEIGHT as f32).text_color(c(*fg));
                            if *bold { t = t.font_bold(); }
                            if *italic { t = t.italic(); }
                            let _ = t;
                        }
                    });
                    if row_resp.pressed() {
                        if let Some((px, _)) = ui.pointer() {
                            let r = row_resp.rect();
                            let col = (((px - r.x) / 7.5).floor().max(0.0)) as usize;
                            let mouse = shell.terminals.iter().find(|t| t.id == id).map(|t| t.mouse_report()).unwrap_or(false);
                            if mouse {
                                let history = lines.len().saturating_sub(40);
                                let srow = grid_row.saturating_sub(history) + 1;
                                let seq = format!("\x1b[<0;{};{}M", col + 1, srow);
                                if let Some(term) = shell.terminals.iter_mut().find(|t| t.id == id) {
                                    term.write(seq.as_bytes());
                                }
                            } else {
                                shell.term_sel = Some((grid_row, col, grid_row, col));
                            }
                        }
                    }
                    if row_resp.hovered() {
                        if let (Some(sel), Some((px, _))) = (shell.term_sel, ui.pointer()) {
                            let r = row_resp.rect();
                            let col = (((px - r.x) / 7.5).floor().max(0.0)) as usize;
                            if sel.2 != grid_row || sel.3 != col {
                                shell.term_sel = Some((sel.0, sel.1, grid_row, col));
                            }
                        }
                    }
                    if row_resp.released() {
                        let mouse = shell.terminals.iter().find(|t| t.id == id).map(|t| t.mouse_report()).unwrap_or(false);
                        if mouse {
                            if let Some((px, _)) = ui.pointer() {
                                let r = row_resp.rect();
                                let col = (((px - r.x) / 7.5).floor().max(0.0)) as usize;
                                let history = lines.len().saturating_sub(40);
                                let srow = grid_row.saturating_sub(history) + 1;
                                let seq = format!("\x1b[<0;{};{}m", col + 1, srow);
                                if let Some(term) = shell.terminals.iter_mut().find(|t| t.id == id) {
                                    term.write(seq.as_bytes());
                                }
                            }
                        }
                        if let Some((r0, c0, r1, c1)) = shell.term_sel {
                            if (r0, c0) != (r1, c1) {
                                let (a, b) = if (r0, c0) <= (r1, c1) { ((r0, c0), (r1, c1)) } else { ((r1, c1), (r0, c0)) };
                                let mut text = String::new();
                                for (ri2, row2) in lines.iter().enumerate() {
                                    if ri2 < a.0 || ri2 > b.0 { continue; }
                                    let from = if ri2 == a.0 { a.1 } else { 0 };
                                    let to = if ri2 == b.0 { b.1 } else { row2.len().saturating_sub(1) };
                                    let line: String = row2.iter().enumerate()
                                        .filter(|(ci2, cell)| *ci2 >= from && *ci2 <= to && !cell.wide_spacer)
                                        .map(|(_, cell)| cell.ch).collect();
                                    if !text.is_empty() { text.push('\n'); }
                                    text.push_str(line.trim_end());
                                }
                                if !text.is_empty() {
                                    crate::clipboard::copy_text(text.to_string());
                                }
                            }
                        }
                    }
                }
                // capture field at end: typing goes to the PTY
                ui.row().w_fill().h(18).children(|ui| {
                    ui.text_input(&mut shell.term_input).unframed().w_fill()
                        .placeholder("在此输入，Enter 发送到终端…");
                });
            });
        });
    });
    if !shell.term_input.is_empty() {
        let text = std::mem::take(&mut shell.term_input);
        // Ctrl+letter sends the control byte (Ctrl+C = 0x03, ...).
        if ui.command_held() && text.len() == 1 {
            let b = text.as_bytes()[0];
            if b.is_ascii_alphabetic() {
                if let Some(term) = shell.terminals.iter_mut().find(|t| t.id == id) {
                    term.write(&[b & 0x1f]);
                }
                return;
            }
        }
        if let Some(term) = shell.terminals.iter_mut().find(|t| t.id == id) {
            if text.len() > 1 && term.bracketed_paste() {
                let wrapped = format!("\x1b[200~{}\x1b[201~", text.replace("\x1b[201~", ""));
                term.write(wrapped.as_bytes());
            } else {
                term.write(text.as_bytes());
            }
        }
    }
}
