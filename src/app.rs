//! Shell state. With `PI_CPUI_AGENT=pi|pi-rust` the shell drives a real
//! pi subprocess over RPC and renders its event stream; without it, the
//! seed conversation and simulated streaming stay for UI comparison.

use std::time::Instant;

use cpui::{App, Ui};

use crate::lib::pi_rpc_client::{PiBinary, PiRpcClient, PiRpcOptions};
use crate::lib::pi_rpc_events::{ConversationRow, ConversationState};
use crate::model::{seed_messages, Message, Role};
use crate::theme;
use crate::view;

pub struct Stream {
    full: String,
    start: Instant,
}

/// One agent tab's own pi RPC subprocess + conversation (AppShell
/// SessionChatPanel over rpc-manager's per-session wrapper).
pub struct TabAgent {
    pub path: String,
    pub client: PiRpcClient,
    pub conversation: ConversationState,
    pub input: String,
    pub unread: bool,
}

pub const PWA_VERSION_FALLBACK: &str = crate::components::pwa_registration::PWA_APP_VERSION_FALLBACK;
// lib rule modules merged: constants referenced from production code.
pub const LIB_MARKDOWN_LIB: [&str; 3] = crate::lib::markdown_lib::MATH_CLASSES;
pub const LIB_MCP_CONFIG_FILE: &str = crate::lib::mcp_config_file::MODULE;
pub const LIB_SIDEBAR_MENUS: &str = crate::lib::sidebar_menus::MODULE;
pub const LIB_SHELL_WORDS: &str = crate::lib::shell_words::MODULE;
pub const LIB_SESSION_TITLE: f64 = crate::lib::session_title::TITLE_TIMEOUT_MS;
pub const LIB_MODELS_CONFIG_STORE: &str = crate::lib::models_config_store::MODULE;
pub const LIB_SIDEBAR_PREFS: &str = crate::lib::sidebar_prefs::MODULE;
pub const LIB_MODEL_SCOPE: &str = crate::lib::model_scope::MODULE;
pub const LIB_DRAFT_STORE: &str = crate::lib::draft_store::PARKED_NEW_SESSION_PREFIX;
pub const LIB_SESSION_SEARCH: usize = crate::lib::session_search::MAX_RESULTS;
pub const LIB_GIT_CHANGES: u64 = crate::lib::git_changes::GIT_TIMEOUT_MS;
pub const LIB_COMPOSER_KEYS: u64 = crate::lib::composer_keys::COMPOSITION_END_ENTER_GRACE_MS;
pub const LIB_SKILL_FRONTMATTER: &str = crate::lib::skill_frontmatter::KEY;
pub const LIB_PERF: &str = crate::lib::perf::MODULE;
pub const LIB_TEXT_EDITOR: &str = crate::lib::text_editor::MODULE;
pub const LIB_MCP_UNDO: &str = crate::lib::mcp_undo::MODULE;
pub const LIB_TERMINAL_INPUT: &str = crate::lib::terminal_input::MODULE;
pub const LIB_STARTER_PROJECT: &str = crate::lib::starter_project::MODULE;
pub const LIB_PROJECT_GROUPS: &str = crate::lib::project_groups::MODULE;
pub const LIB_PROVIDER_DEFAULT_MODEL: &str = crate::lib::provider_default_model::MODULE;
pub const LIB_PROJECT_IDENTITY: &str = crate::lib::project_identity::MODULE;
pub const LIB_REFRESHING_CACHE: &str = crate::lib::refreshing_cache::MODULE;
pub const LIB_ATOMIC_FILE: u32 = crate::lib::atomic_file::PRIVATE_FILE_MODE;
pub const LIB_TERMINAL_THEME: &str = crate::lib::terminal_theme::MODULE;
pub const LIB_THINKING_EXPANSION_PREFERENCE: &str = crate::lib::thinking_expansion_preference::MODULE;
pub const LIB_TOOL_CALL_EXPANSION: &str = crate::lib::tool_call_expansion::MODULE;
pub const LIB_QUOTED_SELECTION: &str = crate::lib::quoted_selection::MODULE;
pub const LIB_SESSION_ROW_CONTEXT_MENU: &str = crate::lib::session_row_context_menu::SESSION_ROW_CONTEXT_MENU_EVENT;
pub const LIB_THEME_OPTIONS: &str = crate::lib::theme_options::MODULE;
pub const LIB_MISSING_CWD: &str = crate::lib::missing_cwd::CWD_MISSING_REASON;
pub const LIB_MARKDOWN_LIST: fn(&str) -> Option<crate::lib::markdown_list_continuation::ListItemPrefix> = crate::lib::markdown_list_continuation::parse_list_item_prefix;
pub const LIB_COMPOSER_IMAGES: fn(Option<&str>, &str) -> Result<(String, String), String> = crate::lib::composer_images::image_data_from_data_url;
pub const LIB_COMPOSER_SEND: fn(&str, usize, &str) -> bool = crate::lib::composer_send::can_clear_builtin_command_input;
pub const LIB_SESSION_FUZZY: fn(&str) -> Option<crate::lib::session_fuzzy::HashQueryMatch> = crate::lib::session_fuzzy::extract_hash_query;
pub const LIB_COMPOSER_PASTE: fn(bool, usize, bool, bool) -> crate::lib::composer_paste::PasteAction = crate::lib::composer_paste::paste_action;
pub const LIB_NOTIFICATION_PREF: fn(&str) -> Option<&'static str> = crate::lib::notification_preferences::notification_preference_key;
pub const LIB_CANCELLABLE_DELAY: fn(u64) -> crate::lib::cancellable_delay::CancellableDelay = crate::lib::cancellable_delay::cancellable_delay;
pub const LIB_FILE_LANGUAGES: fn() -> std::collections::HashMap<&'static str, &'static str> = crate::lib::file_languages::ext_to_language;
pub const LIB_DIFF_LINES: fn(&str) -> crate::lib::diff_lines::DiffLineKind = crate::lib::diff_lines::classify_diff_line;
pub const LIB_ARG_COMPLETION: fn(&str, usize) -> Option<crate::lib::composer_argument_completion::ArgumentCompletionTarget> = crate::lib::composer_argument_completion::get_argument_completion_target;
pub const LIB_DEFAULT_PREFS: fn(&str) -> String = crate::lib::default_preferences::project_settings_path;
pub const LIB_ENTRY_LABELS: fn(&[crate::lib::entry_labels::AgentMessage], usize, &str) -> usize = crate::lib::entry_labels::tool_call_owner;
pub const LIB_NORMALIZE: fn(&crate::lib::codemode_settings::SettingsValue) -> crate::lib::codemode_settings::SettingsValue = crate::lib::normalize::normalize_tool_calls;
pub const LIB_CHAT_SCROLL: fn(&[crate::lib::chat_scroll_position::ChatScrollAnchorCandidate], f64) -> Option<crate::lib::chat_scroll_position::ChatScrollAnchor> = crate::lib::chat_scroll_position::find_chat_scroll_anchor;
pub const LIB_EXTENSION_UI_HOST: &str = crate::lib::extension_ui_host::MODULE;
pub const LIB_PROVIDER_USAGE: &str = crate::lib::provider_usage::MODULE;
pub const LIB_PLUGIN_UPDATES: &str = crate::lib::plugin_updates::MODULE;
pub const LIB_WEB_PLUGINS: &str = crate::lib::web_plugins::MODULE;
pub const LIB_SKILL_UPDATES: &str = crate::lib::skill_updates::MODULE;
pub const LIB_MCP_SIGN_IN: &str = crate::lib::mcp_sign_in::MODULE;
pub const LIB_MODEL_CATALOG: &str = crate::lib::model_catalog::MODULE;
pub const LIB_EXTENSION_UI_THEME: &str = crate::lib::extension_ui_theme::MODULE;
pub const LIB_SUBAGENT_RUNTIME: usize = crate::lib::subagent_runtime::SUBAGENT_CONTEXT_LIMIT;
pub const LIB_HTML_PREVIEW: u64 = crate::lib::html_preview::GRANT_IDLE_MS;
pub const LIB_EXTENSION_UI_QUEUE: fn(Option<&crate::lib::extension_ui_queue::WebCardOnRequest>) -> bool = crate::lib::extension_ui_queue::is_panel_web_card_request;
pub const LIB_CUSTOM_UI_TERMINAL: u32 = crate::lib::custom_ui_terminal::DEFAULT_CUSTOM_UI_COLUMNS;
pub struct Shell {
    pub selected: usize,
    pub input: String,
    /// draft-store: per-session composer draft (value + images),
    /// keyed by session path ("" = new-session composer).
    pub drafts: std::collections::HashMap<String, (String, Vec<(String, String)>)>,
    pub input_history: Vec<String>,
    pub history_open: bool,
    pub history_index: usize,
    pub messages: Vec<Message>,
    pub stream: Option<Stream>,
    pub queue: Vec<String>,
    pub fps: f32,
    pub sidebar_open: bool,
    pub sidebar_width: Option<f64>,
    // Right panel (AppShell rightPanelOpen/Expanded + file tabs):
    // the file viewer tabs, active tab path, dragged width, wrap.
    pub right_panel_open: bool,
    pub right_panel_expanded: bool,
    pub right_panel_width: Option<f64>,
    pub dragging_right_panel: bool,
    pub right_panel_anim: f32,
    pub right_handle_hover: bool,
    pub right_handle_anim: f32,
    pub file_watch_last: Instant,
    pub file_tabs: Vec<String>,
    pub file_workspace_key: Option<String>,
    pub parked_file_workspaces: Vec<(String, Vec<String>, Option<String>, bool)>,
    pub terminals: Vec<crate::terminal::Terminal>,
    pub term_input: String,
    pub term_seq: u32,
    pub term_sel: Option<(usize, usize, usize, usize)>,
    pub tab_agents: Vec<TabAgent>,
    pub active_file_tab: Option<String>,
    pub file_wrap: bool,
    pub file_view_mode: String,
    pub file_viewer_states: Vec<(String, String, bool)>,
    pub file_editing: bool,
    pub file_draft: String,
    pub file_close_confirm: Option<String>,
    pub dragging_sidebar: bool,
    pub dragging_files: bool, pub expanded_dirs: Vec<String>, pub show_ignored: bool, pub file_search: String,
    // Files section (SessionSidebar.tsx): fold, search field, changes
    // view, new-folder inline row, refresh check, upload notice.
    pub files_collapsed: bool, pub file_search_open: bool,
    pub sidebar_files_tab: bool,
    // Fold motion (useSidebarMotion SIDEBAR_MOTION_MS=180): shown
    // height, where the current fold started, and when.
    pub files_h_shown: f32, pub files_fold_from: f32,
    pub files_fold_start: Option<Instant>,
    pub changes_open: bool, pub changes_tree: bool,
    pub creating_folder: bool, pub new_folder_name: String,
    pub file_rename: Option<(String, String)>,
    pub file_delete_confirm: Option<String>,
    pub refresh_done_until: Option<Instant>, pub file_notice: String,
    pub files_share: Option<f32>,
    /// pi-web lib/sidebar-open.ts: mobile sheet state separate
    /// from desktop, defaults closed.
    pub sidebar_open_mobile: bool,
    pub mobile_more_open: bool,
    pub mobile_controls_open: bool,
    pub mobile_minimap_open: bool,
    pub expanded_tools: std::collections::HashSet<usize>, pub expanded_turns: std::collections::HashSet<usize>, pub collapsed_turns: std::collections::HashSet<usize>,
    last: Instant,
    /// The real agent, when `PI_CPUI_AGENT` names one.
    agent: Option<PiRpcClient>,
    pub groups: Vec<(String, Vec<crate::lib::session_list_scanner::SessionListRow>)>,
    /// pi-web AppShell `activeCwd == null && selectedSession == null`:
    /// no project has been picked and no session exists yet, so the chat
    /// area shows the "Get Started" project page (and the sidebar/files
    /// section show their no-project states). False once a project or
    /// session is opened. Existing sessions at startup keep the project
    /// view, so user data is never affected.
    pub no_project: bool,
    /// Whether the model list has answered (get_available_models), so the
    /// empty page can show the pending model step when none is available.
    pub models_listed: bool,
    pub pending_switch: bool,
    /// Last steering/followUp modes pushed to the running pi agent
    /// (settings.json values, rpc-manager applyQueueModes semantics).
    pub queue_modes_pushed: (String, String),
    pub model_label: String,
    pub model_provider: String,
    pub model_id: String,
    pub stats: Option<(f64, u64, u64, u64, u64, f64)>, // percent, window, input, output, cache_read, cost
    pub session_stats: Option<crate::components::app_shell::SessionStatsView>,
    pub thinking_level: String,
    pub tool_preset: String,
    pub thinking_menu_open: bool,
    pub thinking_menu_hover: String,
    pub tool_menu_open: bool,
    pub hero_project_menu_open: bool,
    pub hero_project_filter: String,
    pub hero_project_rect: (f32, f32),
    /// Sidebar 打开其他项目… popup (ProjectWorktreePicker classic project
    /// menu): opener rect (x, y, w, h) and its filter query.
    pub project_menu_anchor: (f32, f32, f32, f32),
    pub project_menu_filter: String,
    pub dir_picker_open: bool,
    pub dir_picker_current: String,
    pub dir_picker_parent: Option<String>,
    pub dir_picker_input: String,
    pub dir_picker_entries: Vec<(String, String)>,
    pub dir_picker_error: Option<String>,
    pub dir_picker_create_open: bool,
    pub dir_picker_new_name: String,
    pub dir_picker_create_error: Option<String>,
    pub dir_picker_last: String,
    pub hero_project_just_opened: bool,
    // Hero worktree switcher (ProjectWorktreePicker worktree button/menu).
    pub worktree_cwd: String,
    pub worktree_loaded: bool,
    pub worktree_branch: Option<String>,
    pub worktree_current_path: Option<String>,
    pub worktree_is_top_level: bool,
    pub worktrees: Vec<crate::lib::worktree::WorktreeInfo>,
    pub hero_worktree_menu_open: bool,
    pub hero_worktree_just_opened: bool,
    pub hero_worktree_rect: (f32, f32),
    pub hero_worktree_create_open: bool,
    pub hero_worktree_branch: String,
    pub hero_worktree_error: String,
    pub hero_worktree_busy: bool,
    pub thinking_menu_just_opened: bool,
    pub tool_menu_just_opened: bool,
    pub models: Vec<(String, String)>,
    /// Model.input modalities by (provider, id) from get_available_models.
    pub model_inputs: std::collections::HashMap<(String, String), Vec<String>>,
    /// get_available_models' error (`modelError`): shown as ModelErrorBanner.
    pub model_error: Option<String>,
    pub extension_ui: Vec<crate::lib::pi_rpc_events::ExtensionUiRequest>,
    pub model_menu_open: bool,
    pub model_filter: String,
    pub model_show_all: bool,
    pub archived_count: usize,
    pub selected_path: String,
    /// Active turn for the minimap (useTurnNavigation activeIndex): the turn
    /// containing the top of the transcript viewport.
    pub active_turn: Option<usize>,
    pub project_order: Vec<String>,
    pub project_pinned_at: std::collections::HashMap<String, f64>,
    pub row_menu_path: Option<String>,
    /// Session rename in the row menu (SessionSidebar rename): path + draft.
    pub session_rename: Option<(String, String)>,
    /// Row menu delete question (session family delete).
    pub session_delete_confirm: Option<String>,
    pub row_notice: String,
    pub group_hover: String,
    pub group_menu: Option<String>,
    pub archived_menu: Option<String>,
    /// Archive view (pi-web SessionSidebar archive view): the bar's ⋯ menu,
    /// a project header's ⋯ menu, and the pending delete question
    /// (scope key "all"/"old"/<project cwd>, count).
    pub archive_bar_menu: bool,
    pub archive_group_menu: Option<String>,
    pub archive_delete_confirm: Option<(String, usize)>,
    /// Anchor rects (x, y, w, h) of the archive ⋯ buttons for the floating
    /// SidebarMenu (pi-web portals its menu to document.body).
    pub archive_menu_anchor: (f32, f32, f32, f32),
    pub archive_group_menu_anchor: (f32, f32, f32, f32),
    pub archived_menu_anchor: (f32, f32, f32, f32),
    /// Anchor rects (x, y, w, h) of the normal (non-archive) sidebar menus'
    /// ⋯ buttons: project group header, session row, files upload key.
    pub group_menu_anchor: (f32, f32, f32, f32),
    pub row_menu_anchor: (f32, f32, f32, f32),
    pub upload_menu_anchor: (f32, f32, f32, f32),
    /// The files tab's row menu: the path, whether it is a directory, and
    /// its file name (buildFileMenuItems inputs), plus the ⋯ button's rect.
    pub file_menu: Option<(String, bool, String)>,
    pub file_menu_anchor: (f32, f32, f32, f32),
    pub upload_menu_open: bool,
    pub model_row_hover: String,
    pub group_rename: Option<(String, String)>,
    pub group_delete_confirm: Option<String>,
    pub project_names: std::collections::HashMap<String, String>,
    pub tab_drag: Option<(String, f32)>,
    pub drawer_anim: f32,
    pub sidebar_panel: Option<&'static str>,
    pub cfg: crate::components::settings_pages::CfgState,
    pub search_open: bool,
    pub list_recent: bool,
    pub search_query: String,
    pub sound_on: bool,
    pub gui_notice: Option<(String, std::time::Instant)>,
    /// File link target lines (file-links.ts FileLinkTarget.lines).
    pub file_target_lines: Option<(usize, usize)>,
    /// useAgentSession isCompacting/compactError/compactResult.
    pub is_compacting: bool,
    pub compact_error: Option<String>,
    pub compact_result: Option<(String, std::time::Instant)>,
    /// Generic send/agent error banner (web send-recovery restores draft).
    pub notice_error: Option<String>,
    /// Attached images (web attachedImages): (path, mime), max 10, 10MB each.
    pub attached_images: Vec<(String, String)>,
    /// Composer session references (ChatInput attachedReferences): chips
    /// that become `[title](#session:id)` tokens at the end of the message.
    pub attached_refs: Vec<crate::lib::session_reference_target::SessionReferenceTarget>,
    /// pendingMessageCount from the last get_state (queued prompts in pi).
    pub pending_queued: usize,
    /// MissingCwdBanner state: the session's cwd no longer exists
    /// (`cwdMissingBody`), shown in the composer with a fork offer.
    pub missing_cwd: Option<String>,
    /// Locally sent queued prompts (steer / follow-up texts), kept in step
    /// with pi's pendingMessageCount so the composer can list them
    /// (pi-web queuedMessages.steering / followUp; the RPC exposes no texts).
    pub local_steer: Vec<String>,
    pub local_followup: Vec<String>,
    pub commands: Vec<String>,
    /// get_commands entries (extension/prompt/skill) for the slash palette.
    pub agent_commands: Vec<crate::lib::composer_slash_commands::SlashCommandPaletteItem>,
    pub slash_requested: bool,
    pub slash_loading: bool,
    pub slash_active: usize,
    pub slash_last_query: String,
    pub slash_dismissed: bool,
    pub archived_ids: std::collections::HashMap<String, f64>,
    pub pinned_ids: std::collections::HashSet<String>,
    pub pinned_at: std::collections::HashMap<String, f64>,
    pub cwd: String,
    pub jump_row: Option<usize>,
    /// pi-web useTranscriptScroll: first paint of a session lands
    /// at the tail (latest rows), not the oldest.
    pub scroll_tail: bool,
    pub visible_count: usize,
    pub loaded_tail: usize,
    pub has_earlier: bool,
    pub more_shown: std::collections::HashMap<String, usize>,
    pub group_expansion: std::collections::HashMap<String, bool>,
    last_scan: Instant,
    scan_rx: Option<std::sync::mpsc::Receiver<Vec<(String, Vec<crate::lib::session_list_scanner::SessionListRow>)>>>,
    /// Background metadata for a freshly selected session: (path, receiver of
    /// (tool pin, usage totals)). A cold 100MB index build used to run on the
    /// UI thread inside select_session (~0.8s+ hitch); the transcript tail is
    /// shown immediately and the pin/stats land when this thread finishes.
    session_meta_rx: Option<(String, std::sync::mpsc::Receiver<(Option<Vec<String>>, Option<(u64, u64, u64, f64)>)>)>,
    /// Background transcript-notices build for the selected session (when
    /// notices are enabled and the cache misses): (path, mtime, len, receiver).
    session_notices_rx: Option<(String, Option<std::time::SystemTime>, u64, std::sync::mpsc::Receiver<Option<std::collections::HashMap<String, Vec<crate::lib::transcript_notices::TranscriptNotice>>>>)>,
    /// autoNameStatus: idle/naming/success/error + when it settles.
    pub auto_name_status: String,
    auto_name_rx: Option<std::sync::mpsc::Receiver<Result<String, String>>>,
    auto_name_until: Option<std::time::Instant>,
    conversation: ConversationState,
}

thread_local! {
    /// Selected session's transcript notices by (path, mtime, len), computed
    /// off the UI thread when notices are enabled.
    static NOTICES_CACHE: std::cell::RefCell<Option<((String, Option<std::time::SystemTime>, u64), std::collections::HashMap<String, Vec<crate::lib::transcript_notices::TranscriptNotice>>)>> =
        const { std::cell::RefCell::new(None) };
}

fn apply_notices(
    messages: &mut Vec<Message>,
    map: &std::collections::HashMap<String, Vec<crate::lib::transcript_notices::TranscriptNotice>>,
) {
    for message in messages.iter_mut() {
        if let Some(list) = map.get(&message.entry_id) {
            message.notices = list.clone();
        }
    }
}

impl Default for Shell {
    fn default() -> Self {
        // Real agent by default; PI_CPUI_AGENT=off keeps the seed demo.
        let __st = std::time::Instant::now();
        let (agent, messages) = match std::env::var("PI_CPUI_AGENT").as_deref() {
            Ok("off") => (None, seed_messages()),
            Ok("pi-rust") => (spawn_agent(PiBinary::PiRust), Vec::new()),
            _ => (spawn_agent(PiBinary::Pi), Vec::new()),
        };
        crate::frame_log::startup("spawn_agent", __st.elapsed());
        let __st = std::time::Instant::now();
        let groups = if agent.is_some() {
            let agent = crate::agent_dir();
            let dir = std::env::var("PI_CPUI_SESSIONS_DIR")
                .unwrap_or_else(|_| format!("{agent}/sessions"));
            crate::lib::session_list_scanner::group_session_rows(
                crate::lib::session_list_scanner::scan_session_list_std(&dir),
            )
        } else {
            Vec::new()
        };
        crate::frame_log::startup("scan_sessions", __st.elapsed());
        // pi-web keeps a bounded server-side session cache; prewarm the
        // newest few sessions in the background only (the unified index is a
        // full parse now; scanning every session at startup would burn CPU for
        // hundreds of MB). Older rows are warmed on hover/press, and a click
        // on a cold one loads its metadata asynchronously (never blocks UI).
        {
            let mut rows: Vec<(i64, String)> = groups.iter()
                .flat_map(|(_, rows)| rows.iter().map(|r| (r.modified_ms as i64, r.path.clone())))
                .collect();
            rows.sort_by_key(|(modified, _)| *modified);
            let paths: Vec<String> = rows.into_iter().map(|(_, p)| p).collect();
            std::thread::spawn(move || {
                for path in paths.iter().rev().take(8).rev() {
                    crate::lib::session_index::prewarm(path);
                }
            });
        }
        let __st = std::time::Instant::now();
        crate::config_watch::start();
        let cfg = crate::components::settings_pages::CfgState::load();
        // Apply the persisted interface language (settings › 语言).
        crate::lib::i18n::apply_language(cfg.selected.get("语言").copied().unwrap_or(1));
        crate::frame_log::startup("cfg_load", __st.elapsed());
        let sidebar_width = cfg.values.get("sidebar-width").map(|v| *v as f64);
        let files_share = cfg.values.get("files-share").copied();
        let sound_on = cfg.values.get("sound-enabled").map(|v| *v > 0.5).unwrap_or(true);
        // Pure-empty page: a real agent with no sessions and no requested
        // cwd (PI_CPUI_CWD, like web's ?cwd=). Existing sessions or an
        // explicit cwd keep the normal project view.
        let requested_cwd = std::env::var("PI_CPUI_CWD").ok().filter(|s| !s.is_empty());
        let no_project = agent.is_some() && groups.is_empty() && requested_cwd.is_none();
        Self {
            selected: 2, // muse1, as in the target screenshot
            input: String::new(), drafts: std::collections::HashMap::new(),
            input_history: Vec::new(),
            history_open: false,
            history_index: 0,
            messages,
            stream: None,
            queue: Vec::new(),
            fps: 60.0,
            sidebar_open: true,
            sidebar_width,
            right_panel_open: false,
            right_panel_expanded: false,
            right_panel_width: cfg.values.get("right-panel-width").map(|v| *v as f64),
            dragging_right_panel: false,
            right_panel_anim: 0.0,
            right_handle_hover: false,
            right_handle_anim: 0.0,
            file_watch_last: Instant::now(),
            file_tabs: Vec::new(),
            file_workspace_key: None,
            parked_file_workspaces: Vec::new(),
            terminals: Vec::new(),
            term_input: String::new(),
            term_seq: 0,
            term_sel: None,
            tab_agents: Vec::new(),
            active_file_tab: None,
            file_wrap: false,
            file_view_mode: "source".to_string(), file_viewer_states: Vec::new(),
            file_editing: false,
            file_draft: String::new(), file_close_confirm: None,
            dragging_sidebar: false,
            dragging_files: false, expanded_dirs: Vec::new(),
            show_ignored: cfg.values.get("show-ignored").map(|v| *v > 0.5).unwrap_or(false),
            file_search: String::new(),
            files_collapsed: cfg.values.get("files-collapsed").map(|v| *v > 0.5).unwrap_or(false),
            sidebar_files_tab: false,
            file_search_open: false,
            files_h_shown: 0.0, files_fold_from: 0.0, files_fold_start: None,
            changes_open: false, changes_tree: false,
            creating_folder: false, new_folder_name: String::new(),
            file_rename: None, file_delete_confirm: None,
            refresh_done_until: None, file_notice: String::new(),
            files_share,
            sidebar_open_mobile: false,
            mobile_more_open: false,
            mobile_controls_open: false,
            mobile_minimap_open: false,
            expanded_tools: std::collections::HashSet::new(), expanded_turns: std::collections::HashSet::new(), collapsed_turns: std::collections::HashSet::new(),
            last: Instant::now(),
            agent,
            groups,
            no_project,
            models_listed: false,
            pending_switch: false,
            queue_modes_pushed: (String::new(), String::new()),
            model_label: String::new(),
            model_provider: String::new(),
            model_id: String::new(),
            stats: None,
            session_stats: None,
            thinking_level: String::new(),
            tool_preset: "configured".to_string(),
            thinking_menu_open: false,
            thinking_menu_hover: String::new(),
            tool_menu_open: false,
            hero_project_menu_open: false,
            hero_project_filter: String::new(),
            hero_project_rect: (0.0, 0.0),
            project_menu_anchor: (0.0, 0.0, 0.0, 0.0),
            project_menu_filter: String::new(),
            dir_picker_open: false,
            dir_picker_current: String::new(),
            dir_picker_parent: None,
            dir_picker_input: String::new(),
            dir_picker_entries: Vec::new(),
            dir_picker_error: None,
            dir_picker_create_open: false,
            dir_picker_new_name: String::new(),
            dir_picker_create_error: None,
            dir_picker_last: String::new(),
            hero_project_just_opened: false,
            worktree_cwd: String::new(),
            worktree_loaded: false,
            worktree_branch: None,
            worktree_current_path: None,
            worktree_is_top_level: false,
            worktrees: Vec::new(),
            hero_worktree_menu_open: false,
            hero_worktree_just_opened: false,
            hero_worktree_rect: (0.0, 0.0),
            hero_worktree_create_open: false,
            hero_worktree_branch: String::new(),
            hero_worktree_error: String::new(),
            hero_worktree_busy: false,
            thinking_menu_just_opened: false,
            tool_menu_just_opened: false,
            models: Vec::new(),
            model_inputs: Default::default(),
            model_error: None,
            extension_ui: Vec::new(),
            model_menu_open: false,
            model_filter: String::new(),
            model_show_all: false,
            archived_count: archived_count_std(),
            selected_path: String::new(),
            active_turn: None,
            project_order: project_order_std(), project_pinned_at: project_pinned_at_std(),
            row_menu_path: None,
            session_rename: None,
            session_delete_confirm: None,
            row_notice: String::new(),
            group_hover: String::new(),
            group_menu: None,
            archived_menu: None,
            archive_bar_menu: false,
            archive_group_menu: None,
            archive_delete_confirm: None,
            archive_menu_anchor: (0.0, 0.0, 0.0, 0.0),
            archive_group_menu_anchor: (0.0, 0.0, 0.0, 0.0),
            archived_menu_anchor: (0.0, 0.0, 0.0, 0.0),
            group_menu_anchor: (0.0, 0.0, 0.0, 0.0),
            row_menu_anchor: (0.0, 0.0, 0.0, 0.0),
            upload_menu_anchor: (0.0, 0.0, 0.0, 0.0),
            file_menu: None,
            file_menu_anchor: (0.0, 0.0, 0.0, 0.0),
            upload_menu_open: false,
            model_row_hover: String::new(),
            group_rename: None,
            group_delete_confirm: None,
            project_names: project_names_std(),
            tab_drag: None,
            drawer_anim: 0.0,
            sidebar_panel: Some("文件"),
            cfg,
            search_open: false,
            list_recent: false,
            search_query: String::new(),
            sound_on,
            gui_notice: None,
            file_target_lines: None,
            is_compacting: false,
            compact_error: None,
            compact_result: None,
            notice_error: None,
            attached_images: Vec::new(),
            attached_refs: Vec::new(),
            pending_queued: 0,
            missing_cwd: None,
            local_steer: Vec::new(),
            local_followup: Vec::new(),
            commands: Vec::new(),
            agent_commands: Vec::new(),
            slash_requested: false,
            slash_loading: false,
            slash_active: 0,
            slash_last_query: String::new(),
            slash_dismissed: false,
            archived_ids: archived_ids_std(),
            pinned_ids: pinned_ids_std(),
            pinned_at: session_state_times_std("pinnedAt"),
            cwd: std::env::var("PI_CPUI_CWD").unwrap_or_else(|_| std::env::current_dir().map(|p| p.to_string_lossy().to_string()).unwrap_or_else(|_| ".".into())),
            jump_row: None,
            scroll_tail: true,
            visible_count: 50, loaded_tail: 50, has_earlier: false,
            more_shown: Default::default(),
            group_expansion: {
                let dir = crate::agent_dir();
                std::fs::read_to_string(format!("{dir}/pi-cpui-group-expansion.txt"))
                    .map(|t| t.lines().filter_map(|l| {
                        let (name, v) = l.rsplit_once('\t')?;
                        Some((name.to_string(), v == "1"))
                    }).collect())
                    .unwrap_or_default()
            },
            last_scan: Instant::now(),
            scan_rx: None,
            session_meta_rx: None,
            session_notices_rx: None,
            auto_name_status: String::new(),
            auto_name_rx: None,
            auto_name_until: None,
            conversation: ConversationState::default(),
        }
    }
}

fn spawn_agent(binary: PiBinary) -> Option<PiRpcClient> {
    spawn_agent_cwd(binary, std::env::var("PI_CPUI_CWD").ok())
}

fn spawn_agent_cwd(binary: PiBinary, cwd: Option<String>) -> Option<PiRpcClient> {
    spawn_agent_cwd_with(binary, cwd, None, None)
}

fn spawn_agent_cwd_with(
    binary: PiBinary,
    cwd: Option<String>,
    provider: Option<String>,
    model: Option<String>,
) -> Option<PiRpcClient> {
    let options = PiRpcOptions {
        cwd,
        model: model.or_else(|| std::env::var("PI_CPUI_MODEL").ok()),
        provider: provider.or_else(|| std::env::var("PI_CPUI_PROVIDER").ok()),
        ..Default::default()
    };
    PiRpcClient::spawn(&binary, &options).ok()
}

/// `ensureStarterProject`: creates ~/pi-cwd/starter and writes the three
/// sample files only when the folder is new; an existing folder is the
/// user's and is returned untouched (lib/starter_project.rs rules).
pub(crate) fn ensure_starter_dir(home: &str) -> String {
    use crate::lib::starter_project::{ensure_starter_project, StarterFolder};
    ensure_starter_project(
        home,
        |parent| std::fs::create_dir_all(parent).map_err(|e| e.to_string()),
        |dir| match std::fs::create_dir(dir) {
            Ok(()) => Ok(StarterFolder::Created),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Ok(StarterFolder::AlreadyThere),
            Err(e) => Err(e.to_string()),
        },
        |path, content| {
            std::fs::OpenOptions::new()
                .write(true).create_new(true).open(path)
                .and_then(|mut f| std::io::Write::write_all(&mut f, content.as_bytes()))
                .map_err(|e| e.to_string())
        },
    )
    .unwrap_or_else(|_| crate::lib::starter_project::starter_project_path(home))
}

/// Conversation rows as the view's messages (tool cards keep the
/// `name|detail|duration` shape the view already draws).
pub fn rows_to_messages(rows: &[ConversationRow]) -> Vec<Message> {
    rows.iter()
        .map(|row| match row {
            ConversationRow::User { text, timestamp_ms, image, entry_id } => Message { role: Role::User, text: text.clone(), output_tokens: 0, input_tokens: 0, cache_read: 0, timestamp_ms: *timestamp_ms, tool_output: String::new(), thinking: String::new(), model: String::new(), image: image.clone(), written_files: Vec::new(), args_text: String::new(), diff_text: String::new(), tokens_before: 0, body_text: String::new(), duration_ms: 0, details_text: String::new(), cost_text: String::new(), stop_reason: String::new(), error_message: String::new(), entry_id: entry_id.clone(), notices: Vec::new() },
            ConversationRow::Assistant { text, model, output_tokens, input_tokens, cache_read, timestamp_ms, thinking, duration_ms, stop_reason, error_message, entry_id, .. } => Message { role: Role::Assistant, text: text.clone(), output_tokens: *output_tokens, input_tokens: *input_tokens, cache_read: *cache_read, timestamp_ms: *timestamp_ms, tool_output: String::new(), thinking: thinking.clone(), model: model.clone(), image: String::new(), written_files: Vec::new(), args_text: String::new(), diff_text: String::new(), tokens_before: 0, body_text: String::new(), duration_ms: *duration_ms, details_text: String::new(), cost_text: String::new(), stop_reason: stop_reason.clone(), error_message: error_message.clone(), entry_id: entry_id.clone(), notices: Vec::new() },
            ConversationRow::Tool {
                image,
                model,
                name,
                detail,
                running,
                duration_ms,
                output,
                is_error,
                written_files,
                input_tokens,
                output_tokens,
                cache_read,
                args_text,
                diff_text,
                body_text,
                entry_id,
                ..
            } => Message {
                role: Role::Tool,
                text: format!(
                "{name}|{detail}|{}|{}",
                if *running {
                    "运行中".to_string()
                } else {
                    crate::lib::pi_rpc_events::format_duration_ms(*duration_ms)
                },
                if *is_error { "1" } else { "0" }
                ),
                output_tokens: *output_tokens,
                input_tokens: *input_tokens,
                cache_read: *cache_read,
                timestamp_ms: 0,
                tool_output: output.clone(),
                thinking: String::new(), model: model.clone(), image: image.clone(),
                written_files: written_files.clone(),
                args_text: args_text.clone(),
                diff_text: diff_text.clone(),
                tokens_before: 0,
                body_text: body_text.clone(),
                duration_ms: 0,
                details_text: String::new(),
                cost_text: String::new(),
                stop_reason: String::new(),
                error_message: String::new(),
                entry_id: entry_id.clone(),
                notices: Vec::new(),
            },
            ConversationRow::Compaction { summary, tokens_before, timestamp_ms, cost_text, entry_id } => Message {
                role: Role::Compaction,
                text: summary.clone(),
                output_tokens: 0,
                input_tokens: 0,
                cache_read: 0,
                timestamp_ms: *timestamp_ms,
                tool_output: String::new(),
                thinking: String::new(),
                model: String::new(),
                image: String::new(),
                written_files: Vec::new(),
                args_text: String::new(),
                diff_text: String::new(),
                tokens_before: *tokens_before,
                body_text: String::new(),
                duration_ms: 0,
                details_text: String::new(),
                cost_text: cost_text.clone(),
                stop_reason: String::new(),
                error_message: String::new(),
                entry_id: entry_id.clone(),
                notices: Vec::new(),
            },
            ConversationRow::Custom { custom_type, text, timestamp_ms, details_text, entry_id } => Message {
                role: Role::Custom,
                text: text.clone(),
                output_tokens: 0,
                input_tokens: 0,
                cache_read: 0,
                timestamp_ms: *timestamp_ms,
                tool_output: String::new(),
                thinking: String::new(),
                model: custom_type.clone(),
                image: String::new(),
                written_files: Vec::new(),
                args_text: String::new(),
                diff_text: String::new(),
                tokens_before: 0,
                body_text: String::new(),
                duration_ms: 0,
                details_text: details_text.clone(),
                cost_text: String::new(),
                stop_reason: String::new(),
                error_message: String::new(),
                entry_id: entry_id.clone(),
                notices: Vec::new(),
            },
        })
        .collect()
}


fn base64_encode(data: &[u8]) -> String {
    const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        out.push(TABLE[(b[0] >> 2) as usize] as char);
        out.push(TABLE[(((b[0] & 3) << 4) | (b[1] >> 4)) as usize] as char);
        out.push(if chunk.len() > 1 { TABLE[(((b[1] & 15) << 2) | (b[2] >> 6)) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { TABLE[(b[2] & 63) as usize] as char } else { '=' });
    }
    out
}

/// `@path.png` mentions become real RPC image attachments.
fn images_field(text: &str) -> String {
    let mut images = Vec::new();
    for token in text.split_whitespace() {
        let Some(path) = token.strip_prefix('@') else { continue };
        let mime = if path.ends_with(".png") { "image/png" }
            else if path.ends_with(".jpg") || path.ends_with(".jpeg") { "image/jpeg" }
            else if path.ends_with(".gif") { "image/gif" }
            else if path.ends_with(".webp") { "image/webp" }
            else { continue };
        if let Ok(data) = std::fs::read(path) {
            images.push(format!(
                "{{\"type\":\"image\",\"data\":\"{}\",\"mimeType\":\"{mime}\"}}",
                base64_encode(&data)
            ));
        }
    }
    if images.is_empty() { String::new() } else { format!(",\"images\":[{}]", images.join(",")) }
}

fn message_fields(text: &str) -> String {
    message_fields_attached(text, &[])
}

fn message_fields_attached(text: &str, attached: &[(String, String)]) -> String {
    let mut extra = images_field(text);
    if !attached.is_empty() {
        let mut images = Vec::new();
        for (path, mime) in attached {
            if let Ok(data) = std::fs::read(path) {
                images.push(format!(
                    "{{\"type\":\"image\",\"data\":\"{}\",\"mimeType\":\"{mime}\"}}",
                    base64_encode(&data)
                ));
            }
        }
        if !images.is_empty() {
            // Merge with any @token images already in extra.
            if extra.is_empty() {
                extra = format!(",\"images\":[{}]", images.join(","));
            } else {
                extra = format!("{},{}]", &extra[..extra.len() - 1], images.join(","));
            }
        }
    }
    format!(
        "\"message\":{}{}",
        crate::lib::builtin_extensions::json_string(text),
        extra
    )
}

impl Shell {
    /// pi-web isFamilyArchived: archivedAt set and not older than the
    /// session file's mtime (new activity un-archives).
    pub fn is_archived(&self, row: &crate::lib::session_list_scanner::SessionListRow) -> bool {
        // pi-web isFamilyArchived: archivedAt set AND no family member running
        // AND (root.detailsPending OR archivedAt >= modified); an unparsable
        // modified keeps the family archived.
        let Some(&at) = self.archived_ids.get(&row.id) else {
            return false;
        };
        if self.session_is_running(&row.path, &row.id) {
            return false;
        }
        if row.modified_ms <= 0.0 {
            return true;
        }
        at >= row.modified_ms
    }

    /// Whether a session is running (selected run, an agent tab, or the
    /// running poll's ids — prefix match on the short id like the sidebar).
    pub fn session_is_running(&self, path: &str, id: &str) -> bool {
        if path == self.selected_path && self.waiting() {
            return true;
        }
        if self.tab_agents.iter().any(|t| t.path == path && t.conversation.agent_running) {
            return true;
        }
        let snap = crate::lib::running_poll::snapshot();
        let id8: String = id.chars().take(8).collect();
        !id8.is_empty() && snap.running.iter().any(|rid| rid == id || rid.starts_with(&id8))
    }

    pub fn has_agent(&self) -> bool {
        self.agent.is_some()
    }

    /// Apply metadata produced by the background session-index build.
    fn apply_session_meta(&mut self, path: &str, pin: Option<Vec<String>>, stats: Option<(u64, u64, u64, f64)>) {
        if self.selected_path != path {
            return;
        }
        if let Some(pin) = pin {
            if let Some(agent) = &self.agent {
                let fields = format!(
                    "\"toolNames\":[{}]",
                    pin.iter().map(|n| crate::lib::builtin_extensions::json_string(n)).collect::<Vec<_>>().join(",")
                );
                let _ = agent.send_command("set_tools", &fields);
            }
        }
        if let Some((input, output, cache, cost)) = stats {
            if input + output + cache > 0 {
                let (percent, window) = self.stats.map(|s| (s.0, s.1)).unwrap_or((0.0, 0));
                self.stats = Some((percent, window, input, output, cache, cost));
            }
        }
    }

    /// Before sending a prompt to a freshly opened session, make sure its
    /// background metadata (the session's own tool pin) has been applied so
    /// the prompt cannot overtake the pin on the RPC pipe.
    fn flush_session_meta_before_prompt(&mut self) {
        if let Some((path, rx)) = self.session_meta_rx.take() {
            if let Ok((pin, stats)) = rx.recv() {
                self.apply_session_meta(&path, pin, stats);
            }
        }
    }

    fn start_reply(&mut self, text: String) {
        let refs = std::mem::take(&mut self.attached_refs);
        let text = crate::lib::session_reference_target::with_session_references(&text, &refs);
        if self.agent.is_some() {
            self.flush_session_meta_before_prompt();
        }
        if let Some(agent) = &self.agent {
            let fields = message_fields(&text);
            let _ = agent.send_command("prompt", &fields);
            return;
        }
        // No agent: never fabricate a reply. Restore the draft and say so.
        self.input = text;
        self.notice_error = Some("agent 未连接，消息未发送".to_string());
    }

    /// 引导: send now; while streaming it steers (interrupts current reply).
    /// Project roots for the project menu, in sidebar group order.
    pub fn project_roots(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for (_, rows) in &self.groups {
            for row in rows {
                if !row.cwd.is_empty() && !out.contains(&row.cwd) {
                    out.push(row.cwd.clone());
                }
            }
        }
        out
    }

    /// Project activity (running, awaiting, unread) for one project root,
    /// from GET /api/agent/running (pi-web useSessionCatalog poll).
    pub fn project_activity(&self, cwd: &str) -> (u32, u32, u32) {
        let snap = crate::lib::running_poll::snapshot();
        let (mut running, mut awaiting) = (0u32, 0u32);
        for (_, rows) in &self.groups {
            for row in rows {
                if row.cwd != cwd { continue; }
                let id8: String = row.id.chars().take(8).collect();
                if id8.is_empty() { continue; }
                let hit = |id: &String| id == &row.id || id.starts_with(&id8);
                if snap.running.iter().any(hit) { running += 1; }
                if snap.awaiting.iter().any(hit) { awaiting += 1; }
            }
        }
        (running, awaiting, 0)
    }

    /// `sidebar.useDefaultDirectory`: today's ~/pi-cwd/<YYYYMMDD>, created.
    pub fn open_default_project_dir(&mut self) {
        let home = std::env::var("HOME").unwrap_or_default();
        let offset_min: i64 = std::env::var("PI_CPUI_TZ_OFFSET_MIN")
            .ok().and_then(|v| v.parse().ok()).unwrap_or(480);
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64).unwrap_or(0);
        let dir = crate::lib::default_cwd::default_cwd_path(&home, now, offset_min * 60);
        let _ = std::fs::create_dir_all(&dir);
        if self.no_project || dir != self.files_cwd() {
            self.open_project(&dir);
        }
    }

    /// `sidebar.openStarterProject`: ensure ~/pi-cwd/starter (write the three
    /// sample files only when the folder is new; an existing folder is the
    /// user's and opens untouched) and start there.
    pub fn open_starter_project(&mut self) {
        let home = std::env::var("HOME").unwrap_or_default();
        let dir = ensure_starter_dir(&home);
        self.open_project(&dir);
    }

    pub fn open_project(&mut self, cwd: &str) {
        self.no_project = false;
        self.change_file_workspace(cwd);
        self.cwd = cwd.to_string();
        self.missing_cwd = if !cwd.is_empty() && !std::path::Path::new(cwd).exists() {
            Some(cwd.to_string())
        } else {
            None
        };
        self.conversation = ConversationState::default();
        self.stats = None;
        // Carry the composer's draft and model pick over the project switch
        // (NewSessionContextBar keeps draft/model picks when the composer
        // remounts in the new folder).
        let keep_provider = if self.model_provider.is_empty() { None } else { Some(self.model_provider.clone()) };
        let keep_model = if self.model_id.is_empty() { None } else { Some(self.model_id.clone()) };
        self.agent = spawn_agent_cwd_with(PiBinary::Pi, Some(cwd.to_string()), keep_provider, keep_model);
        self.worktree_loaded = false;
        self.hero_worktree_menu_open = false;
        self.hero_worktree_create_open = false;
        self.hero_worktree_error.clear();
        self.hero_worktree_branch.clear();
    }

    /// Resolve the cwd's project identity and worktrees with git (worktree.ts
    /// listWorktrees / resolveProject): top-level only, missing worktrees
    /// dropped, first remaining is main. Cached until cwd changes or a
    /// switch/create reloads it.
    pub fn refresh_worktrees(&mut self) {
        let cwd = self.files_cwd();
        let run_git = |args: &[&str]| -> Option<String> {
            let out = std::process::Command::new("git")
                .arg("-C").arg(&cwd).args(args)
                .output().ok()?;
            if !out.status.success() { return None; }
            Some(String::from_utf8_lossy(&out.stdout).into_owned())
        };
        let branch = run_git(&["rev-parse", "--abbrev-ref", "HEAD"])
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty() && s != "HEAD");
        let toplevel = run_git(&["rev-parse", "--show-toplevel"])
            .map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
        let real = |path: &str| std::fs::canonicalize(path)
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|_| path.to_string());
        let real_cwd = real(&cwd);
        let is_top = toplevel.as_deref().map(|t| real(t) == real_cwd).unwrap_or(false);
        let mut worktrees: Vec<crate::lib::worktree::WorktreeInfo> = Vec::new();
        let mut current_path: Option<String> = None;
        if is_top {
            if let Some(out) = run_git(&["worktree", "list", "--porcelain"]) {
                let mut registered = crate::lib::worktree::parse_porcelain_worktrees(&out);
                crate::lib::worktree::mark_missing_worktrees(&mut registered, |p| {
                    std::path::Path::new(p).exists()
                });
                worktrees = crate::lib::worktree::list_worktrees_from_registered(registered);
                current_path = crate::lib::worktree::find_current_worktree_path(
                    &worktrees, &cwd,
                    |a, b| real(a) == real(b),
                    |p| real(p),
                );
            }
        }
        self.worktrees = worktrees;
        self.worktree_branch = branch;
        self.worktree_current_path = current_path;
        self.worktree_is_top_level = is_top;
        self.worktree_cwd = cwd;
        self.worktree_loaded = true;
    }

    /// Create a worktree checkout from the hero's worktree menu
    /// (addWorktree): validate branch, reject an existing folder/branch in
    /// use, git worktree add (reusing an existing branch, else -b, preferring
    /// refs/remotes/origin/<branch>), then open the new checkout.
    pub fn create_hero_worktree(&mut self) {
        if self.hero_worktree_busy { return; }
        let trimmed = match crate::lib::worktree::validate_branch_name(&self.hero_worktree_branch) {
            Ok(branch) => branch,
            Err(error) => { self.hero_worktree_error = error; return; }
        };
        let current_cwd = self.files_cwd();
        let project_root = self.worktrees.iter().find(|w| w.is_main)
            .map(|w| w.path.clone()).unwrap_or_else(|| current_cwd.clone());
        let suffix = std::env::var(crate::lib::worktree::WORKTREE_BASE_SUFFIX_ENV).ok();
        let base = crate::lib::worktree::resolve_worktree_base_dir(&project_root, suffix.as_deref());
        let dir_name = crate::lib::worktree::sanitize_branch_for_dir(&trimmed);
        let path = format!("{}/{}", base.trim_end_matches('/'), dir_name);
        if let Some(holder) = self.worktrees.iter().find(|w| w.branch.as_deref() == Some(trimmed.as_str())) {
            self.hero_worktree_error = format!("分支「{trimmed}」已在 {} 检出。", holder.path);
            return;
        }
        if std::path::Path::new(&path).exists() {
            self.hero_worktree_error = crate::lib::worktree::worktree_path_exists_error(&path);
            return;
        }
        let git_ok = |args: &[&str]| -> bool {
            std::process::Command::new("git").arg("-C").arg(&project_root)
                .args(args).output().map(|o| o.status.success()).unwrap_or(false)
        };
        let branch_exists = git_ok(&["show-ref", "--verify", "--quiet", &format!("refs/heads/{trimmed}")]);
        let remote_tip_exists = !branch_exists && git_ok(&["show-ref", "--verify", "--quiet",
            &format!("refs/remotes/origin/{trimmed}")]);
        let _ = std::fs::create_dir_all(&base);
        let args = crate::lib::worktree::worktree_add_args(&trimmed, &path, branch_exists, remote_tip_exists);
        match std::process::Command::new("git").arg("-C").arg(&project_root).args(&args).output() {
            Ok(out) if out.status.success() => {
                self.hero_worktree_create_open = false;
                self.hero_worktree_branch.clear();
                self.hero_worktree_error.clear();
                self.hero_worktree_menu_open = false;
                self.open_project(&path);
                self.refresh_worktrees();
            }
            Ok(out) => {
                let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
                self.hero_worktree_error = if err.is_empty() { "创建 worktree 失败".to_string() } else { err };
            }
            Err(error) => { self.hero_worktree_error = format!("创建 worktree 失败：{error}"); }
        }
    }

    /// DirectoryPicker (web components/DirectoryPicker.tsx): open at the
    /// last picked folder, else home (getBrowseStartDirectory).
    pub fn open_dir_picker(&mut self) {
        self.dir_picker_open = true;
        self.dir_picker_create_open = false;
        self.dir_picker_new_name.clear();
        self.dir_picker_create_error = None;
        if self.dir_picker_last.is_empty() {
            // loadLastCustomCwd: persisted across restarts.
            if let Some(v) = self.cfg.texts.get("pi-web:last-custom-cwd") {
                self.dir_picker_last = v.clone();
            }
        }
        let start = if self.dir_picker_last.is_empty() {
            std::env::var("HOME").unwrap_or_else(|_| "/".to_string())
        } else {
            self.dir_picker_last.clone()
        };
        self.dir_picker_input = start.clone();
        self.dir_picker_navigate(&start);
    }

    /// navigateTo + /api/cwd/browse locally: ~ expands, realpath resolves,
    /// subdirectories listed hidden-last then by name.
    pub fn dir_picker_navigate(&mut self, directory: &str) -> bool {
        let home = std::env::var("HOME").unwrap_or_default();
        let expanded = if directory == "~" {
            home.clone()
        } else if let Some(rest) = directory.strip_prefix("~/") {
            format!("{home}/{rest}")
        } else {
            directory.to_string()
        };
        let resolved = match std::fs::canonicalize(&expanded) {
            Ok(path) => path,
            Err(_) => {
                self.dir_picker_error = Some("Directory does not exist".to_string());
                return false;
            }
        };
        if !resolved.is_dir() {
            self.dir_picker_error = Some("Path is not a directory".to_string());
            return false;
        }
        let mut entries: Vec<(String, String)> = Vec::new();
        if let Ok(read) = std::fs::read_dir(&resolved) {
            for entry in read.flatten() {
                let path = entry.path();
                let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false)
                    || (entry.file_type().map(|t| t.is_symlink()).unwrap_or(false)
                        && path.is_dir());
                if is_dir {
                    entries.push((
                        entry.file_name().to_string_lossy().to_string(),
                        path.display().to_string(),
                    ));
                }
            }
        }
        entries.sort_by(|a, b| {
            let hidden = |name: &str| name.starts_with('.') as u8;
            hidden(&a.0).cmp(&hidden(&b.0))
                .then_with(|| a.0.to_lowercase().cmp(&b.0.to_lowercase()))
                .then_with(|| a.0.cmp(&b.0))
        });
        self.dir_picker_current = resolved.display().to_string();
        self.dir_picker_parent = resolved.parent().map(|p| p.display().to_string());
        self.dir_picker_input = self.dir_picker_current.clone();
        self.dir_picker_entries = entries;
        self.dir_picker_error = None;
        true
    }

    /// handleCompact (useAgentSession.ts:2310): no-op while compacting;
    /// result/error arrive via the compact response + compaction_end event.
    pub fn compact(&mut self) {
        if self.is_compacting { return; }
        if let Some(agent) = &self.agent {
            self.is_compacting = true;
            self.compact_error = None;
            self.compact_result = None;
            let _ = agent.send_command("compact", "");
        }
    }

    /// handleAbortCompaction (useAgentSession.ts:2565).
    pub fn abort_compaction(&mut self) {
        if let Some(agent) = &self.agent {
            let _ = agent.send_command("abort_compaction", "");
        }
    }

    pub fn steer(&mut self) {
        let text = self.input.trim().to_owned();
        if text.is_empty() && self.attached_images.is_empty() && self.attached_refs.is_empty() {
            return;
        }
        let refs = std::mem::take(&mut self.attached_refs);
        let text = crate::lib::session_reference_target::with_session_references(&text, &refs);
        self.input.clear();
        let attached = std::mem::take(&mut self.attached_images);
        crate::lib::pi_rpc_events::rename_side_on_first_message(&self.selected_path.clone(), &text);
        if let Some(agent) = &self.agent {
            let fields = message_fields_attached(&text, &attached);
            let _ = agent.send_command("steer", &fields);
            self.local_steer.push(text);
            return;
        }
        self.stream = None;
        self.attached_images = attached;
        self.start_reply(text);
    }

    /// 后续消息: queue behind the current reply.
    pub fn enqueue(&mut self) {
        let text = self.input.trim().to_owned();
        if text.is_empty() && self.attached_images.is_empty() && self.attached_refs.is_empty() {
            return;
        }
        let refs = std::mem::take(&mut self.attached_refs);
        let text = crate::lib::session_reference_target::with_session_references(&text, &refs);
        self.input.clear();
        let attached = std::mem::take(&mut self.attached_images);
        crate::lib::pi_rpc_events::rename_side_on_first_message(&self.selected_path.clone(), &text);
        if self.agent.is_some() {
            self.flush_session_meta_before_prompt();
        }
        if let Some(agent) = &self.agent {
            let command = if self.conversation.agent_running {
                "follow_up"
            } else {
                "prompt"
            };
            let fields = message_fields_attached(&text, &attached);
            let _ = agent.send_command(command, &fields);
            if command == "follow_up" {
                self.local_followup.push(text);
            }
            return;
        }
        self.attached_images = attached;
        if self.stream.is_some() {
            self.queue.push(text);
        } else {
            self.start_reply(text);
        }
    }

    /// handleRecallQueue: clear pi's queue and put the texts back in the
    /// composer (clear_queue answers `{ steering, followUp }`).
    pub fn recall_queue(&mut self) {
        if let Some(agent) = &self.agent {
            let _ = agent.send_command("clear_queue", "");
        }
    }

    pub fn stop(&mut self) {
        if let Some(agent) = &self.agent {
            let _ = agent.send_command("abort", "");
        }
        self.stream = None;
        self.queue.clear();
        self.local_steer.clear();
        self.local_followup.clear();
    }

    /// Switch the agent to an existing session file and backfill history.
    pub fn persist_group_expansion(&self) {
        let dir = crate::agent_dir();
        let text: Vec<String> = self.group_expansion.iter()
            .map(|(name, v)| format!("{name}\t{}", if *v { 1 } else { 0 }))
            .collect();
        let _ = std::fs::write(format!("{dir}/pi-cpui-group-expansion.txt"), text.join("\n"));
    }

    pub fn select_session(&mut self, path: &str) {
        crate::lib::running_poll::clear_unread(path);
        self.no_project = false;
        // draftKey swap (ChatInput): save the outgoing draft under its
        // session, restore the incoming session's draft.
        if self.selected_path != path {
            let old_key = std::mem::take(&mut self.selected_path);
            let draft = (std::mem::take(&mut self.input), std::mem::take(&mut self.attached_images));
            if draft.0.is_empty() && draft.1.is_empty() {
                self.drafts.remove(&old_key);
            } else {
                self.drafts.insert(old_key, draft);
            }
            if let Some((value, images)) = self.drafts.remove(path) {
                self.input = value;
                self.attached_images = images;
            }
        }
        self.selected_path = path.to_string();
        // MissingCwdBanner: the session's folder gone shows the composer error
        // with a fork offer (cwd-missing).
        self.missing_cwd = if !self.cwd.is_empty() && !std::path::Path::new(&self.cwd).exists() {
            Some(self.cwd.clone())
        } else {
            None
        };
        self.session_stats = None;
        self.agent_commands.clear();
        self.reset_slash_commands();
        // Current project follows the selected session (session-tree current).
        for (_, rows) in &self.groups {
            if let Some(row) = rows.iter().find(|r| r.path == path) {
                let cwd = row.cwd.clone();
                self.change_file_workspace(&cwd);
                self.cwd = cwd;
                break;
            }
        }
        let Some(agent) = &self.agent else { return };
        let fields = format!(
            "\"sessionPath\":{}",
            crate::lib::builtin_extensions::json_string(path)
        );
        let _ = agent.send_command("switch_session", &fields);
        self.pending_switch = true;
        self.scroll_tail = true;
        self.visible_count = 50;
        // Tool pin and usage stats live in the unified session index, a full
        // parse of the file on a cold path (115MB ≈ 0.8s). Never do that on
        // the UI thread while opening a session: when the index is already
        // warm (hover/prewarm) answer at once; otherwise read it in the
        // background and apply when it lands, keeping the selected path check
        // so a fast switch back/forth cannot apply stale metadata.
        if crate::lib::session_index::is_cached(path) {
            if let Some(pin) = crate::lib::pi_rpc_events::read_session_tool_selection_file(path) {
                let fields = format!(
                    "\"toolNames\":[{}]",
                    pin.iter().map(|n| crate::lib::builtin_extensions::json_string(n)).collect::<Vec<_>>().join(",")
                );
                let _ = agent.send_command("set_tools", &fields);
            }
            if let Some((input, output, cache, cost)) = crate::lib::pi_rpc_events::file_stats(path) {
                if input + output + cache > 0 {
                    let (percent, window) = self.stats.map(|s| (s.0, s.1)).unwrap_or((0.0, 0));
                    self.stats = Some((percent, window, input, output, cache, cost));
                }
            }
        } else {
            self.stats = None;
            let p = path.to_string();
            let (tx, rx) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                crate::lib::session_index::prewarm(&p);
                let pin = crate::lib::pi_rpc_events::read_session_tool_selection_file(&p);
                let stats = crate::lib::pi_rpc_events::file_stats(&p);
                let _ = tx.send((pin, stats));
            });
            self.session_meta_rx = Some((path.to_string(), rx));
        }
        // (tool pin / stats are applied below via session_meta_rx when cold)
        self.loaded_tail = 50;
        let (rows, has_more) = crate::lib::pi_rpc_events::rows_from_session_file_tail(path, self.loaded_tail);
        self.has_earlier = has_more;
        self.conversation.rows = rows;
        self.messages = rows_to_messages(&self.conversation.rows);
        let path = self.selected_path.clone();
        self.attach_transcript_notices(&path);
    }


    /// Attach transcript notices (lib/transcript-notices-server.ts) to the
    /// loaded messages: recomputed from the whole session file, keyed by entry
    /// id (only the kinds the pi `notices` settings show).
    fn attach_transcript_notices(&mut self, path: &str) {
        if path.is_empty() || self.messages.is_empty() {
            return;
        }
        // Session files can be huge (100MB+): while every notice kind is off
        // (the default) do not read the entries at all. When on, use the
        // current selection's cached map, else build it off the UI thread so
        // opening a session never blocks on the full parse.
        let agent = crate::agent_dir();
        if !crate::lib::transcript_notices_server::notices_enabled(&self.cwd, &agent) {
            return;
        }
        let meta = std::fs::metadata(path).ok().map(|m| {
            (m.modified().ok(), m.len())
        });
        let mtime = meta.as_ref().and_then(|m| m.0);
        let len = meta.as_ref().map(|m| m.1).unwrap_or(0);
        let hit = NOTICES_CACHE.with(|c| match &*c.borrow() {
            Some((key, map))
                if key.0 == path && key.1 == mtime && key.2 == len => Some(map.clone()),
            _ => None,
        });
        if let Some(map) = hit {
            apply_notices(&mut self.messages, &map);
            return;
        }
        // Already building this exact key: wait for that result.
        if self.session_notices_rx.as_ref().is_some_and(|(p, t, l, _)| p == path && *t == mtime && *l == len) {
            return;
        }
        let cwd = self.cwd.clone();
        let path2 = path.to_string();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let entries = crate::lib::transcript_notices_server::entries_from_session_file(&path2);
            let map = crate::lib::transcript_notices_server::read_session_transcript_notices(
                &entries, &cwd, None, &agent,
            );
            let _ = tx.send(map);
        });
        self.session_notices_rx = Some((path.to_string(), mtime, len, rx));
    }

    /// Apply a background-computed notices map when it lands (advance_stream).
    fn poll_session_notices(&mut self) {
        let Some((path, mtime, len, rx)) = self.session_notices_rx.take() else { return };
        match rx.try_recv() {
            Ok(map) => {
                if let Some(map) = map {
                    NOTICES_CACHE.with(|c| {
                        *c.borrow_mut() = Some(((path.clone(), mtime, len), map.clone()));
                    });
                    if self.selected_path == path {
                        apply_notices(&mut self.messages, &map);
                    }
                }
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                self.session_notices_rx = Some((path, mtime, len, rx));
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {}
        }
    }

    pub fn load_older_page(&mut self) {
        if !self.has_earlier || self.selected_path.is_empty() { return; }
        self.loaded_tail += 200;
        let path = self.selected_path.clone();
        let (rows, has_more) = crate::lib::pi_rpc_events::rows_from_session_file_tail(&path, self.loaded_tail);
        self.has_earlier = has_more;
        self.conversation.rows = rows;
        self.messages = rows_to_messages(&self.conversation.rows);
        // Notices hang off entry ids; reapply the session's cached map to
        // the newly loaded page (compaction cards derive their cost line
        // from it). Without this older compaction cards lose their notice.
        self.attach_transcript_notices(&path);
    }

    pub fn set_model(&mut self, provider: &str, model_id: &str) {
        if let Some(agent) = &self.agent {
            let fields = format!(
                "\"provider\":{},\"modelId\":{}",
                crate::lib::builtin_extensions::json_string(provider),
                crate::lib::builtin_extensions::json_string(model_id)
            );
            let _ = agent.send_command("set_model", &fields);
        }
    }

    /// handleToolPresetChange: preset label -> toolNames (lib/tool-presets);
    /// configured omits toolNames so the session follows settings defaults.
    pub fn set_tool_preset(&mut self, preset: &str) {
        self.tool_preset = preset.to_string();
        let pinned = self.tool_preset_value_names(preset);
        if let Some(agent) = &self.agent {
            let names: Option<Vec<String>> = pinned.clone();
            let fields = match names {
                None => String::new(),
                Some(names) => format!(
                    "\"toolNames\":[{}]",
                    names.iter().map(|n| crate::lib::builtin_extensions::json_string(n)).collect::<Vec<_>>().join(",")
                ),
            };
            let _ = agent.send_command("set_tools", &fields);
        }
        // Persist the selection as the session's own pin (rpc-manager
        // setRpcSessionTools: appendSessionToolSelection / cleared marker;
        // "configured" retracts any earlier pin so defaultTools applies).
        if !self.selected_path.is_empty() {
            crate::lib::pi_rpc_events::append_session_tool_selection(&self.selected_path, pinned.as_deref());
        }
    }

    /// The tool names a preset pins (lib/tool-presets.ts), None for configured.
    fn tool_preset_value_names(&self, preset: &str) -> Option<Vec<String>> {
        match preset {
            "configured" => None,
            "chat-only" => Some(Vec::new()),
            "read-only" => Some(["read", "grep", "find", "ls"].iter().map(|s| s.to_string()).collect()),
            "full" => Some(["bash", "read", "edit", "write", "grep", "find", "ls"].iter().map(|s| s.to_string()).collect()),
            _ => Some(["read", "bash", "edit", "write"].iter().map(|s| s.to_string()).collect()),
        }
    }

    pub fn set_thinking(&mut self, level: &str) {
        if let Some(agent) = &self.agent {
            let fields = format!("\"level\":{}", crate::lib::builtin_extensions::json_string(level));
            let _ = agent.send_command("set_thinking_level", &fields);
        }
        self.thinking_level = level.to_string();
    }

    pub fn cycle_thinking(&mut self) {
        const LEVELS: [&str; 6] = ["off", "minimal", "low", "medium", "high", "xhigh"];
        let next = LEVELS
            .iter()
            .position(|level| *level == self.thinking_level)
            .map(|index| LEVELS[(index + 1) % LEVELS.len()])
            .unwrap_or("medium");
        if let Some(agent) = &self.agent {
            let fields = format!(
                "\"level\":{}",
                crate::lib::builtin_extensions::json_string(next)
            );
            let _ = agent.send_command("set_thinking_level", &fields);
            self.thinking_level = next.to_string();
        }
    }

    /// Answer the oldest extension UI request: value, or cancel.
    pub fn answer_extension_ui(&mut self, value: Option<&str>) {
        if self.extension_ui.is_empty() {
            return;
        }
        let request = self.extension_ui.remove(0);
        if let Some(agent) = &self.agent {
            let line = match (request.method.as_str(), value) {
                ("confirm", Some(_)) => format!(
                    "{{\"type\":\"extension_ui_response\",\"id\":{},\"confirmed\":true}}",
                    crate::lib::builtin_extensions::json_string(&request.id)
                ),
                (_, Some(value)) => format!(
                    "{{\"type\":\"extension_ui_response\",\"id\":{},\"value\":{}}}",
                    crate::lib::builtin_extensions::json_string(&request.id),
                    crate::lib::builtin_extensions::json_string(value)
                ),
                (_, None) => format!(
                    "{{\"type\":\"extension_ui_response\",\"id\":{},\"cancelled\":true}}",
                    crate::lib::builtin_extensions::json_string(&request.id)
                ),
            };
            let _ = agent.send_raw(&line);
        }
    }

    pub fn new_session(&mut self) {
        if self.no_project {
            return;
        }
        self.stop();
        if let Some(agent) = &self.agent {
            let _ = agent.send_command("new_session", "");
            self.conversation = ConversationState::default();
        }
        self.messages.clear();
    }

    fn advance_stream(&mut self) {
        crate::components::message_view::set_thinking_default_expanded(self.cfg.toggle("general:默认展开思考块", false));
        crate::theme::set_chat_font_offset(
            ((12.0 + self.cfg.values.get("chat-font-size").copied().unwrap_or(2.0 / 12.0) * 12.0).round() as i32) - 14,
        );
        for t in &mut self.terminals { t.pump(); }
        if let Some(rx) = &self.auto_name_rx {
            if let Ok(result) = rx.try_recv() {
                self.auto_name_rx = None;
                match result {
                    Ok(title) => {
                        crate::lib::pi_rpc_events::append_session_name(&self.selected_path.clone(), &title);
                        self.auto_name_status = "success".to_string();
                        self.auto_name_until = Some(std::time::Instant::now() + std::time::Duration::from_millis(1800));
                        self.last_scan = std::time::Instant::now() - std::time::Duration::from_secs(10);
                    }
                    Err(e) => {
                        self.auto_name_status = format!("error:{e}");
                        self.auto_name_until = Some(std::time::Instant::now() + std::time::Duration::from_secs(5));
                    }
                }
            }
        }
        if self.auto_name_until.map(|t| std::time::Instant::now() >= t).unwrap_or(false) {
            self.auto_name_status.clear();
            self.auto_name_until = None;
        }
        if let Some(rx) = &self.scan_rx {
            if let Ok(groups) = rx.try_recv() {
                self.groups = groups;
                self.scan_rx = None;
            }
        }
        if self.agent.is_some() && self.scan_rx.is_none() && self.last_scan.elapsed().as_secs() >= 5 {
            self.last_scan = Instant::now();
            let agent = crate::agent_dir();
            let dir = std::env::var("PI_CPUI_SESSIONS_DIR")
                .unwrap_or_else(|_| format!("{agent}/sessions"));
            let (tx, rx) = std::sync::mpsc::channel();
            self.scan_rx = Some(rx);
            std::thread::spawn(move || {
                let groups = crate::lib::session_list_scanner::group_session_rows(
                    crate::lib::session_list_scanner::scan_session_list_std(&dir),
                );
                let _ = tx.send(groups);
            });
        }
        self.poll_session_notices();
        // Apply background session metadata (tool pin / usage) for the
        // selected session once the index build finishes.
        if let Some((expect, rx)) = self.session_meta_rx.take() {
            match rx.try_recv() {
                Ok((pin, stats)) => self.apply_session_meta(&expect, pin, stats),
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    self.session_meta_rx = Some((expect, rx));
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {}
            }
        }
        if let Some(agent) = &self.agent {
            if self.model_label.is_empty() {
                let _ = agent.send_command("get_state", "");
                let _ = agent.send_command("get_session_stats", "");
                let _ = agent.send_command("get_available_models", "");
                self.model_label = "…".to_string();
            }
            if !self.selected_path.is_empty() {
                let path = self.selected_path.clone();
                // Only refresh from an index already in cache: a cold path is
                // being built by session_meta_rx in the background; parsing it
                // on the UI thread every frame would stall the frame.
                if crate::lib::session_index::is_cached(&path) {
                    if let Some((input, output, cache, cost)) = crate::lib::pi_rpc_events::file_stats(&path) {
                        if input + output + cache > 0 {
                            let (percent, window) = self.stats.map(|s| (s.0, s.1)).unwrap_or((0.0, 0));
                            self.stats = Some((percent, window, input, output, cache, cost));
                        }
                    }
                }
            }
            if self.last_scan.elapsed().as_secs() >= 2 {
                // Stats go stale/zero when requested before switch_session
                // lands; refresh on the scan cadence until real numbers.
                let stale = match self.stats { None => true, Some((_, _, i, o, c, _)) => i + o + c == 0 && !self.messages.is_empty() };
                if stale {
                    let _ = agent.send_command("get_session_stats", "");
                }
            }
            let mut changed = false;
            while let Some(record) = agent.try_next_record() {
                if let crate::lib::pi_rpc_client::PiRpcRecord::Response { line, .. } = &record {
                    if self.pending_switch && line.contains("\"command\":\"switch_session\"") {
                        self.pending_switch = false;
                        let _ = agent.send_command("get_messages", "");
                        let _ = agent.send_command("get_session_stats", "");
                        let _ = agent.send_command("get_state", "");
                        continue;
                    }
                    if line.contains("\"command\":\"compact\"") {
                        self.is_compacting = false;
                        if let Ok(v) = serde_json::from_str::<serde_json::Value>(line) {
                            if v["success"].as_bool() == Some(true) {
                                let d = &v["data"];
                                if let (Some(before), Some(after)) = (d["tokensBefore"].as_f64(), d["estimatedTokensAfter"].as_f64()) {
                                    self.compact_result = Some((compact_result_text(before, after), std::time::Instant::now()));
                                }
                                let _ = agent.send_command("get_messages", "");
                                let _ = agent.send_command("get_session_stats", "");
                            } else {
                                self.compact_error = Some(v["error"].as_str().unwrap_or("compact failed").to_string());
                                self.compact_result = None;
                            }
                        }
                        continue;
                    }
                    if line.contains("\"command\":\"clear_queue\"") {
                        if let Some((steering, follow_up)) = crate::lib::pi_rpc_events::queue_from_clear_response(line) {
                            let mut all: Vec<String> = steering;
                            all.extend(follow_up);
                            if !all.is_empty() {
                                let joined = all.join("\n");
                                if self.input.trim().is_empty() {
                                    self.input = joined;
                                } else {
                                    self.input.push('\n');
                                    self.input.push_str(&joined);
                                }
                            }
                        }
                        self.local_steer.clear();
                        self.local_followup.clear();
                        self.pending_queued = 0;
                        continue;
                    }
                    if line.contains("\"command\":\"get_state\"") {
                        if let Some((provider, id)) = crate::lib::pi_rpc_events::model_ref_from_state(line) {
                            self.model_provider = provider;
                            self.model_id = id;
                        }
                        if let Some(label) = crate::lib::pi_rpc_events::model_label_from_state(line) {
                            self.model_label = label;
                        }
                        if let Some(level) = crate::lib::pi_rpc_events::thinking_from_state(line) {
                            self.thinking_level = level;
                        }
                        if let Some(n) = crate::lib::pi_rpc_events::pending_message_count_from_state(line) {
                            self.pending_queued = n;
                            // Keep local queue texts in step with pi's count:
                            // drop the oldest entries pi already ran (or the
                            // tail when it reports fewer than we hold).
                            let mut excess = self.local_steer.len() + self.local_followup.len();
                            while excess > n {
                                if self.local_steer.len() >= self.local_followup.len() && !self.local_steer.is_empty() {
                                    self.local_steer.remove(0);
                                } else if !self.local_followup.is_empty() {
                                    self.local_followup.remove(0);
                                } else if !self.local_steer.is_empty() {
                                    self.local_steer.remove(0);
                                }
                                excess -= 1;
                            }
                        }
                        continue;
                    }
                    if line.contains("\"command\":\"get_commands\"") {
                        self.commands =
                            crate::lib::pi_rpc_events::commands_from_response(line);
                        self.agent_commands =
                            crate::lib::pi_rpc_events::slash_commands_from_response(line);
                        self.slash_loading = false;
                    }
                    if line.contains("\"command\":\"get_available_models\"") {
                        self.models_listed = true;
                        self.models = crate::lib::pi_rpc_events::models_from_response(line);
                        self.model_inputs = crate::lib::pi_rpc_events::model_inputs_from_response(line);
                        if let Ok(v) = serde_json::from_str::<serde_json::Value>(line) {
                            if v["success"].as_bool() == Some(false) {
                                self.model_error = Some(v["error"].as_str().unwrap_or("model list failed").to_string());
                            } else {
                                self.model_error = v["data"]["modelError"].as_str().map(|s| s.to_string());
                            }
                        }
                        continue;
                    }
                    if line.contains("\"command\":\"set_model\"")
                        || line.contains("\"command\":\"cycle_model\"")
                    {
                        let _ = agent.send_command("get_state", "");
                        continue;
                    }
                    if line.contains("\"command\":\"get_session_stats\"") {
                        if let Some(st) = crate::lib::pi_rpc_events::session_stats_view_from_response(line) {
                            self.session_stats = Some(st);
                        }
                        if let Some(rpc) = crate::lib::pi_rpc_events::stats_from_response(line) {
                            let (input, output, cache, cost) = match self.stats {
                                Some((_, _, i, o, c, cost)) if i + o + c > 0 => (i, o, c, cost),
                                _ => (rpc.2, rpc.3, rpc.4, rpc.5),
                            };
                            self.stats = Some((rpc.0, rpc.1, input, output, cache, cost));
                        }
                        continue;
                    }
                    if line.contains("\"command\":\"get_messages\"") {
                        if self.selected_path.is_empty() { self.conversation.rows =
                            crate::lib::pi_rpc_events::rows_from_get_messages(line);
                            changed = true; }
                        let _ = agent.send_command("get_session_stats", "");
                        continue;
                    }
                }
                if let crate::lib::pi_rpc_client::PiRpcRecord::ExtensionUiRequest { line, .. } = &record {
                    if let Some(request) = crate::lib::pi_rpc_events::parse_extension_ui(line) {
                        // Fire-and-forget methods need no answer.
                        if matches!(request.method.as_str(), "select" | "confirm" | "input" | "editor") {
                            self.extension_ui.push(request);
                        }
                    }
                    continue;
                }
                // compaction_start/end (useAgentSession.ts:1884): state +
                // error/result banners, no fabricated transcript row.
                if let crate::lib::pi_rpc_client::PiRpcRecord::Event { event_type, line } = &record {
                    if event_type == "compaction_start" {
                        self.is_compacting = true;
                        self.compact_error = None;
                        self.compact_result = None;
                    } else if event_type == "compaction_end" {
                        self.is_compacting = false;
                        if let Ok(v) = serde_json::from_str::<serde_json::Value>(line) {
                            if let Some(err) = v["errorMessage"].as_str() {
                                self.compact_error = Some(err.to_string());
                                self.compact_result = None;
                            } else if v["aborted"].as_bool() != Some(true) {
                                let r = &v["result"];
                                if let (Some(before), Some(after)) = (r["tokensBefore"].as_f64(), r["estimatedTokensAfter"].as_f64()) {
                                    self.compact_result = Some((compact_result_text(before, after), std::time::Instant::now()));
                                }
                                let _ = agent.send_command("get_messages", "");
                                let _ = agent.send_command("get_session_stats", "");
                            }
                        }
                    }
                }
                let settled = matches!(&record, crate::lib::pi_rpc_client::PiRpcRecord::Event { event_type, .. } if event_type == "agent_settled");
                self.conversation.apply(&record);
                if settled {
                    if self.cfg.toggle("general:push-registered", false) {
                        self.gui_notice = Some(("会话已完成".to_string(), std::time::Instant::now()));
                        // Native equivalent of a web-push notification: a desktop
                        // notification reaches the user when the window is
                        // hidden/unfocused (notify-send on Linux, fallback silent).
                        let title = if self.cfg.texts.get("session:name").map(|s| !s.is_empty()).unwrap_or(false) {
                            self.cfg.texts.get("session:name").cloned().unwrap_or_default()
                        } else {
                            self.selected_path.rsplit('/').next().unwrap_or("")
                                .trim_end_matches(".jsonl").to_string()
                        };
                        let title = if title.is_empty() { "pi-cpui".to_string() } else { title };
                        let _ = std::process::Command::new("notify-send")
                            .args(["-a", "pi-cpui", "-t", "6000", &title, "会话已完成"])
                            .spawn();
                    }
                    let _ = agent.send_command("get_session_stats", "");
                    if self.sound_on {
                        let _ = std::process::Command::new("paplay")
                            .arg("/usr/share/sounds/freedesktop/stereo/complete.oga")
                            .spawn();
                    }
                }
                changed = true;
            }
            if changed {
                self.messages = rows_to_messages(&self.conversation.rows);
                // Notices are derived from finished entries: recompute when
                // the run settled instead of once per streamed chunk.
                if !self.conversation.agent_running {
                    let path = self.selected_path.clone();
                    self.attach_transcript_notices(&path);
                }
            }
            let active_agent = self.active_file_tab.clone().unwrap_or_default();
            for tab in &mut self.tab_agents {
                let was_running = tab.conversation.agent_running;
                while let Some(record) = tab.client.try_next_record() {
                    tab.conversation.apply(&record);
                }
                if active_agent == format!("agent:{}", tab.path) {
                    tab.unread = false;
                } else if was_running && !tab.conversation.agent_running {
                    tab.unread = true;
                }
            }
            return;
        }
        let Some(stream) = &self.stream else { return };
        let elapsed = stream.start.elapsed().as_secs_f32();
        // 0.8s waiting-for-model phase, then ~90 chars/sec.
        let chars = ((elapsed - 0.8).max(0.0) * 90.0) as usize;
        let total = stream.full.chars().count();
        let shown: String = stream.full.chars().take(chars.min(total)).collect();
        if let Some(last) = self.messages.last_mut() {
            last.text = shown;
        }
        if chars >= total {
            self.stream = None;
            if !self.queue.is_empty() {
                let next = self.queue.remove(0);
                self.start_reply(next);
            }
        }
    }

    /// Retry info from the last auto_retry_start event, cleared on
    /// auto_retry_end.
    pub fn retry_info(&self) -> Option<crate::lib::pi_rpc_events::RetryInfo> {
        self.conversation.retry_info.clone()
    }

    pub fn waiting(&self) -> bool {
        if self.agent.is_some() {
            return self.conversation.agent_running;
        }
        self.stream
            .as_ref()
            .is_some_and(|s| s.start.elapsed().as_secs_f32() < 0.8)
    }

    pub fn streaming(&self) -> bool {
        if self.agent.is_some() {
            return self.conversation.agent_running;
        }
        self.stream.is_some()
    }
}

impl App for Shell {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        // Native cpui widgets (text inputs, selects, switches, tooltips) follow
        // the pi-web palette; without this they kept cpui's own defaults and,
        // once anything called set_themes, resolved to the light theme.
        ui.set_theme(crate::theme::cpui_theme());
        // Settings › General steeringMode/followUpMode changes apply to the
        // running pi session (pi-web rpc-manager applyQueueModes sets
        // agent.steeringMode on each open session): push via RPC when the
        // persisted values move.
        if let Some(agent) = &self.agent {
            let path = format!("{}/settings.json", crate::agent_dir());
            if let Some(text) = crate::file_cache::cached_read(&path) {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) {
                    let mode_of = |k: &str, d: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or(d).to_string();
                    let steering = mode_of("steeringMode", "one-at-a-time");
                    let follow_up = mode_of("followUpMode", "one-at-a-time");
                    if self.queue_modes_pushed.0 != steering {
                        let _ = agent.send_command("set_steering_mode", &format!("\"mode\":{}", crate::lib::builtin_extensions::json_string(&steering)));
                        self.queue_modes_pushed.0 = steering;
                    }
                    if self.queue_modes_pushed.1 != follow_up {
                        let _ = agent.send_command("set_follow_up_mode", &format!("\"mode\":{}", crate::lib::builtin_extensions::json_string(&follow_up)));
                        self.queue_modes_pushed.1 = follow_up;
                    }
                }
            }
        }
        // Top-panel dismiss (lib/top-panel-dismiss.ts): Escape closes the
        // active top panel unless a dialog nearer took it; a press outside
        // the top bar closes all but Debug. The Escape rule lives in
        // lib/top_panel_dismiss; here we apply it before the top bar draws.
        if crate::components::app_shell::active_top_panel().is_some() {
            let dialog_open = matches!(self.sidebar_panel,
                Some("模型" | "技能" | "设置" | "子代理" | "插件" | "MCP"));
            if ui.key_pressed(cpui::Key::Escape)
                && crate::lib::top_panel_dismiss::should_close_top_panel_on_escape(
                    &crate::lib::top_panel_dismiss::EscapeEvent::escape(), dialog_open)
            {
                crate::components::app_shell::set_active_top_panel(None);
            } else if let Some(panel) = crate::components::app_shell::active_top_panel() {
                let outside_press = ui.pointer_pressed()
                    && ui.pointer().map(|(_, py)| py > crate::theme::TOP_BAR_H as f32).unwrap_or(false);
                if crate::lib::top_panel_dismiss::closes_on_outside_press(panel) && outside_press {
                    crate::components::app_shell::set_active_top_panel(None);
                }
            }
        }
        // useBackToClose: the touch Back gesture closes the sheet/panel that
        // opened last (hero menus, settings/picker, mobile minimap, right
        // panel on a phone, then the sidebar drawer).
        if ui.back_pressed() {
            let phone = ui.window_size().0 <= 640.0;
            if self.hero_worktree_menu_open {
                self.hero_worktree_menu_open = false;
                self.hero_worktree_create_open = false;
                self.hero_worktree_branch.clear();
                self.hero_worktree_error.clear();
            } else if self.hero_project_menu_open {
                self.hero_project_menu_open = false;
                self.hero_project_filter.clear();
            } else if self.sidebar_panel == Some("项目") {
                self.sidebar_panel = None;
            } else if self.dir_picker_open {
                if self.dir_picker_create_open {
                    self.dir_picker_create_open = false;
                    self.dir_picker_create_error = None;
                } else {
                    self.dir_picker_open = false;
                }
            } else if matches!(self.sidebar_panel,
                Some("模型" | "技能" | "设置" | "子代理" | "插件" | "MCP"))
            {
                self.sidebar_panel = None;
            } else if self.mobile_minimap_open {
                self.mobile_minimap_open = false;
            } else if phone && self.right_panel_open {
                self.right_panel_open = false;
                self.right_panel_expanded = false;
            } else if phone && self.sidebar_open_mobile {
                self.sidebar_open_mobile = false;
            }
        }
        if self.right_panel_open {
            if let Some(path) = self.active_file_tab.clone() {
                if !path.starts_with("agent:")
                    && self.file_watch_last.elapsed() >= std::time::Duration::from_millis(400)
                {
                    // FileViewer watchEnabled: poll every 400ms; the cache
                    // key (mtime+len) reloads the text when the file changes.
                    self.file_watch_last = Instant::now();
                    ui.request_repaint();
                }
            }
        }
        let now = Instant::now();
        let dt_dur = now.duration_since(self.last);
        let dt = dt_dur.as_secs_f32();
        self.last = now;
        crate::frame_log::record(dt_dur);
        // Right-panel open/close transition: width 0.2s ease (desktop) /
        // translateX 0.2s ease (compact overlay). Cap dt so a sleeping
        // frame does not jump the animation.
        let adt = dt.clamp(0.0, 1.0 / 60.0);
        let rp_target = if self.right_panel_open { 1.0 } else { 0.0 };
        if self.right_panel_expanded && self.right_panel_open {
            self.right_panel_anim = 1.0;
        } else if (self.right_panel_anim - rp_target).abs() > 0.001 {
            let step = adt / 0.2;
            self.right_panel_anim += (rp_target - self.right_panel_anim).clamp(-step, step);
            ui.request_repaint();
        }
        let __ui_t0 = std::time::Instant::now();
        {
            use std::sync::atomic::{AtomicBool, Ordering};
            static RESTORED: AtomicBool = AtomicBool::new(false);
            if !RESTORED.swap(true, Ordering::SeqCst) {
                self.restore_agent_tabs();
            }
        }
        if crate::config_watch::take_changed() {
            let section = self.cfg.section;
            self.cfg = crate::components::settings_pages::CfgState::load();
            crate::lib::i18n::apply_language(self.cfg.selected.get("语言").copied().unwrap_or(1));
            self.cfg.section = section;
        }
        if dt > 0.0 && dt < 1.0 {
            self.fps = self.fps * 0.9 + 0.1 / dt;
        }
        let __t = std::time::Instant::now(); self.advance_stream(); crate::frame_log::section("advance", __t.elapsed());
        let streaming = self.streaming();

        ui.stack().fill().children(|ui| {
        let (rp_overlay, rp_full_w) = crate::components::app_shell::right_panel_desktop_metrics(self, ui);
        let rp_visible = (self.right_panel_open || self.right_panel_anim > 0.001) && !rp_overlay;
        let rp_display_w = if rp_visible {
            ((rp_full_w as f32) * self.right_panel_anim.clamp(0.0, 1.0)).round() as i32
        } else { 0 };
        let left_w = (ui.window_size().0 as i32 - rp_display_w).max(0);
        ui.row().fill().children(|ui| {
        let (sa_t, sa_r, sa_b, sa_l) = theme::safe_insets();
        ui.column().w(left_w).fill().bg(theme::c(theme::BG()))
            .pt(sa_t).pr(sa_r).pb(sa_b).pl(sa_l).children(|ui| {
            let __t = std::time::Instant::now(); view::topbar(self, ui); crate::frame_log::section("topbar", __t.elapsed());
            ui.row().fill().children(|ui| {
                // Mobile: sidebar is a fixed overlay drawer (below),
                // never a flex sibling squeezing the chat.
                if ui.window_size().0 > 640.0 {
                    let __t = std::time::Instant::now(); view::sidebar(self, ui); crate::frame_log::section("sidebar", __t.elapsed());
                }
                // panel-resize-handle.sidebar-resize-handle: 6px drag
                // strip, col-resize cursor, width clamped 180..480.
                if self.sidebar_open && ui.window_size().0 > 640.0 {
                    let (_, hresp) = ui.column().w(12).ml(-12).h_fill()
                        .children_with_response(|_| {});
                    if hresp.hovered() || hresp.pressed() || self.dragging_sidebar {
                        ui.set_cursor(cpui::CursorIcon::ResizeColumn);
                    }
                    if hresp.pressed() {
                        if let Some((px, _)) = ui.pointer() {
                            let room = (ui.window_size().0 as f64 - 320.0).max(180.0);
                            let w = (px as f64).clamp(180.0, 480.0f64.min(room));
                            self.sidebar_width = Some(w);
                            self.cfg.values.insert("sidebar-width", w as f32);
                            self.dragging_sidebar = true;
                        }
                    } else if self.dragging_sidebar {
                        self.dragging_sidebar = false;
                        self.cfg.save();
                    }
                }
                let __t = std::time::Instant::now(); view::chat(self, ui); crate::frame_log::section("chat", __t.elapsed());
                let win_start = self.messages.len().saturating_sub(self.visible_count.max(50));
                let mut turn_rows: Vec<usize> = Vec::new();
                let mut previews: Vec<view::TurnPreview> = Vec::new();
                {
                    let mut i = win_start;
                    while i < self.messages.len() {
                        if self.messages[i].role != Role::User { i += 1; continue; }
                        turn_rows.push(i - win_start);
                        let mut assistant = String::new();
                        let mut tools = 0usize;
                        let mut j = i + 1;
                        while j < self.messages.len() && self.messages[j].role != Role::User {
                            if self.messages[j].role == Role::Tool { tools += 1; }
                            if self.messages[j].role == Role::Assistant && !self.messages[j].text.trim().is_empty() {
                                assistant = self.messages[j].text.clone();
                            }
                            j += 1;
                        }
                        previews.push(view::TurnPreview {
                            user: self.messages[i].text.clone(),
                            assistant,
                            tools,
                        });
                        i = j;
                    }
                }
                let loaded_before = self.messages[..win_start]
                    .iter()
                    .filter(|m| m.role == Role::User)
                    .count();
                let turns_before = if self.has_earlier {
                    // Never block the frame on a cold index build (the
                    // background session_meta_rx thread warms it; the minimap
                    // count catches up the next frame once cached).
                    match crate::lib::session_index::user_turn_count_cached(&self.selected_path) {
                        Some(total) => {
                            let loaded = loaded_before + previews.len();
                            total.saturating_sub(loaded) + loaded_before
                        }
                        None => loaded_before,
                    }
                } else {
                    loaded_before
                };
                let mut locked = self.cfg.values.get("minimap-locked").copied().unwrap_or(0.0) > 0.5;
                let was_locked = locked;
                match view::minimap(ui, &previews, turns_before, &mut locked, self.active_turn) {
                    Some(view::MinimapAction::Jump(turn)) => {
                        self.jump_row = turn_rows.get(turn).copied();
                    }
                    Some(view::MinimapAction::Earlier) => {
                        self.visible_count = self.visible_count.saturating_add(200);
                        self.load_older_page();
                        self.jump_row = Some(0);
                    }
                    Some(view::MinimapAction::Close) | None => {}
                }
                if ui.window_size().0 <= 640.0 && self.mobile_minimap_open {
                    match view::mobile_minimap_panel(ui, &previews, turns_before, self.active_turn) {
                        Some(view::MinimapAction::Jump(turn)) => {
                            self.jump_row = turn_rows.get(turn).copied();
                            self.mobile_minimap_open = false;
                        }
                        Some(view::MinimapAction::Earlier) => {
                            self.visible_count = self.visible_count.saturating_add(200);
                            self.load_older_page();
                            self.jump_row = Some(0);
                        }
                        Some(view::MinimapAction::Close) => {
                            self.mobile_minimap_open = false;
                        }
                        None => {}
                    }
                }
                if locked != was_locked {
                    self.cfg.values.insert("minimap-locked", if locked { 1.0 } else { 0.0 });
                    self.cfg.save();
                }
            });
        });
        if rp_visible {
        let rp_overlay = self.right_panel_expanded;
        if (self.right_panel_open || self.right_panel_anim > 0.001) && !rp_overlay {
            // panel-resize-handle.right-panel-resize-handle: 6px
            // drag strip on the panel's left edge, width clamped
            // RIGHT_PANEL_MIN_WIDTH..MAX (lib/panel_layout).
            if !self.right_panel_expanded {
                let (_, hresp) = ui.column().w(12).ml(-6).mr(-6).h_fill()
                    .children_with_response(|_| {});
                let target = if hresp.hovered() || hresp.pressed() || self.dragging_right_panel {
                    1.0
                } else { 0.0 };
                self.right_handle_hover = hresp.hovered();
                if (self.right_handle_anim - target).abs() > 0.001 {
                    // background 0.12s ease
                    let step = adt / 0.12;
                    self.right_handle_anim += (target - self.right_handle_anim)
                        .clamp(-step, step);
                    ui.request_repaint();
                }
                if hresp.hovered() || hresp.pressed() || self.dragging_right_panel {
                    ui.set_cursor(cpui::CursorIcon::ResizeColumn);
                }
                if hresp.pressed() {
                    if let Some((px, _)) = ui.pointer() {
                        let max_w = crate::lib::panel_layout::get_right_panel_max_width(
                            ui.window_size().0 as f64, self.sidebar_open,
                            if self.sidebar_open { 260.0 } else { 0.0 });
                        let w = (ui.window_size().0 as f64 - px as f64)
                            .clamp(300.0, max_w.max(300.0));
                        self.right_panel_width = Some(w);
                        self.cfg.values.insert("right-panel-width", w as f32);
                        self.dragging_right_panel = true;
                        self.right_handle_anim = 1.0;
                    }
                } else if self.dragging_right_panel {
                    self.dragging_right_panel = false;
                    self.cfg.save();
                }
            }
            let __t = std::time::Instant::now();
            crate::components::app_shell::right_panel(self, ui);
            crate::frame_log::section("right_panel", __t.elapsed());
        }
        }
        });

        // Mobile sidebar drawer (globals.css max-width:640px):
        // fixed 280px/max-85vw overlay, rgba(0,0,0,0.4) backdrop
        // closes on click, shadow 4px 0 20px rgba(0,0,0,0.15).
        {
            let (vw, vh) = ui.window_size();
            // Drawer slide 0.25s (globals.css transition): anim
            // advances ~1/15 per frame at 60fps toward open/closed.
            let target = if self.sidebar_open_mobile { 1.0_f32 } else { 0.0 };
            // cpui-motion spring drives the drawer slide.
            use cpui_motion::prelude::*;
            self.drawer_anim = ui.motion("drawer", target, Spring::snappy()).clamp(0.0, 1.0);
            if vw <= 640.0 && self.drawer_anim > 0.001 {
                let drawer_w = 280.min((vw * 0.85) as i32);
                let drawer_x = -((1.0 - self.drawer_anim) * drawer_w as f32) as i32;
                let (_, bresp) = ui.column().absolute().left(drawer_w + drawer_x).top(0)
                    .w((vw as i32 - drawer_w).max(0)).h(vh as i32)
                    .bg(cpui::Color::hex(if crate::theme::is_dark() { 0x0f0f0f } else { 0x999999 }))
                    .children_with_response(|_| {});
                if bresp.clicked() {
                    self.sidebar_open_mobile = false;
                }
                ui.column().absolute().left(drawer_x).top(0)
                    .w(drawer_w).h(vh as i32)
                    .bg(theme::c(theme::PANEL()))
                    .shadow(20, 0, cpui::Color::hex(0x000000).alpha(0.15))
                    .children(|ui| {
                        crate::components::app_shell::sidebar_header(self, ui, drawer_w, 44);
                        view::sidebar(self, ui);
                    });
            }
        }
        // Right panel overlay modes (globals.css): expanded fixed
        // inset 0; <=640 fixed full width; 641..959 fixed right
        // min(560, 100vw-48) over a rgba(0,0,0,0.24) backdrop that
        // closes on click. Desktop >=960 is a flex sibling above.
        {
            let (vw, vh) = ui.window_size();
            if (self.right_panel_open || self.right_panel_anim > 0.001)
                && self.right_panel_expanded
            {
                let panel_w = if self.right_panel_expanded || vw <= 640.0 {
                    vw as i32
                } else {
                    560.min(vw as i32 - 48).max(300)
                };
                let anim = self.right_panel_anim.clamp(0.0, 1.0);
                let slide = if self.right_panel_expanded {
                    0
                } else {
                    ((1.0 - anim) * panel_w as f32).round() as i32
                };
                if !self.right_panel_expanded && vw > 640.0 && self.right_panel_open {
                    let (_, bresp) = ui.column().absolute().left(0).top(0)
                        .w(vw as i32).h(vh as i32)
                        .bg(cpui::Color::hex(0x000000).alpha(0.24))
                        .children_with_response(|_| {});
                    if bresp.clicked() {
                        self.right_panel_open = false;
                    }
                }
                ui.column().absolute().left(vw as i32 - panel_w + slide).top(0)
                    .w(panel_w).h(vh as i32)
                    .children(|ui| {
                        crate::components::app_shell::right_panel(self, ui);
                    });
            }
        }
        // Sidebar project menu (ProjectWorktreePicker project menu on the
        // 打开其他项目… row): SidebarMenu portaled at z-index 400, classic
        // look (rows divided by lines, whole paths, 10px check accent).
        if self.sidebar_panel == Some("项目") {
            let (vw, vh) = ui.window_size();
            let (ax, ay, aw, ah) = self.project_menu_anchor;
            let projects = self.project_roots();
            let menu_w = (aw.round() as i32).max(220).min((vw as i32 - 16).max(220));
            let filter_extra = if projects.len() >= crate::components::project_worktree_picker::PROJECT_FILTER_MIN_CHOICES_CLASSIC { 37 } else { 0 };
            let est_h = (projects.len() as i32) * 32
                + if projects.is_empty() { 0 } else { 1 }
                + 64 + filter_extra;
            let max_left = (vw as i32 - menu_w - 8).max(8);
            let left = (ax.round() as i32).clamp(8, max_left);
            let below = ay.round() as i32 + ah.round() as i32 + 4;
            let above = ay.round() as i32 - 4 - est_h;
            let top = if below + est_h > vh as i32 - 8 && above >= 8 { above } else { below };
            let top = top.clamp(8, (vh as i32 - est_h - 8).max(8));
            let (_, backdrop) = ui.column().absolute().left(0).top(0)
                .w(vw as i32).h(vh as i32).children_with_response(|_| {});
            if backdrop.clicked() {
                self.sidebar_panel = None;
                self.project_menu_filter.clear();
            }
            let mut filter = std::mem::take(&mut self.project_menu_filter);
            let current = self.files_cwd();
            let home = std::env::var("HOME").ok();
            let mut act = None;
            ui.column().style(crate::ui::surface_style(crate::ui::MenuShadow::Down))
                .absolute().left(left).top(top).w(menu_w)
                .children(|ui| {
                    let activity = |cwd: &str| self.project_activity(cwd);
                    act = crate::components::project_worktree_picker::render_classic_project_menu(
                        ui, &projects, &current, home.as_deref(), &activity, &mut filter, menu_w);
                });
            self.project_menu_filter = filter;
            match act {
                Some(crate::components::project_worktree_picker::ProjectMenuAction::Pick(cwd)) => {
                    self.sidebar_panel = None;
                    self.project_menu_filter.clear();
                    if cwd != current { self.open_project(&cwd); }
                }
                Some(crate::components::project_worktree_picker::ProjectMenuAction::DefaultDirectory) => {
                    self.sidebar_panel = None;
                    self.project_menu_filter.clear();
                    self.open_default_project_dir();
                }
                Some(crate::components::project_worktree_picker::ProjectMenuAction::CustomPath) => {
                    self.sidebar_panel = None;
                    self.project_menu_filter.clear();
                    self.open_dir_picker();
                }
                None => {}
            }
        }
        // The archive view's floating menus (SessionSidebar.tsx SidebarMenu
        // portaled to document.body): the bar's ⋯, an archive project's ⋯,
        // and an archived row's ⋯. One overlay layer above everything,
        // placed by placeSidebarMenu from the opener's rect.
        self.show_sidebar_menu(ui);

        // Top panel dropdown (AppShell topPanelPos): fixed under the top bar,
        // spanning the main area from the sidebar edge to the window edge,
        // above the chat and right panel.
        {
            let (vw, _) = ui.window_size();
            let lay = crate::lib::panel_layout::layout(ui, self);
            if crate::components::app_shell::active_top_panel().is_some() {
                let left = if lay.mobile { 0 } else { lay.sidebar_w };
                let top = if lay.mobile { 45 } else { crate::theme::TOP_BAR_H + 1 };
                ui.column().absolute().left(left).top(top)
                    .w((vw as i32 - left).max(0)).children(|ui| {
                        crate::components::chat_window::top_panel_strip(self, ui);
                    });
            }
        }
        let (vw, vh) = ui.window_size();
        let __t = std::time::Instant::now(); crate::components::settings_dialog::settings_dialog(self, ui, vw as i32, vh as i32); crate::frame_log::section("settings", __t.elapsed());
        // Quote-selection popover (QuoteSelectionPopover): while text
        // is selected and the setting is on, a small bar near the
        // pointer offers 引用, inserting the selection as a quote.
        if self.cfg.toggle("general:选中文字时显示操作浮窗", false) {
            if let (Some(selected), Some((px, py))) = (ui.selected_text(), ui.pointer()) {
                let left = (px as i32).clamp(crate::components::quote_selection_popover::QUOTE_VIEWPORT_MARGIN as i32, (vw as i32 - 180).max(8));
                let top = (py as i32 - 44).max(8);
                let mut quote = false;
                ui.row().absolute().top(top).left(left)
                    .px(4).py(4).gap(2).items_center().rounded(8)
                    .bg(cpui::Color::hex(theme::PANEL()))
                    .border(1, cpui::Color::hex(theme::BORDER()))
                    .shadow(16, 4, cpui::Color::hex(0x000000).alpha(0.35))
                    .children(|ui| {
                        let row = ui.row().h(26).px(10).rounded(6).items_center()
                            .hover(|s| s.bg(cpui::Color::hex(theme::HOVER())));
                        let (_, resp) = row.children_with_response(|ui| {
                            ui.text("引用").text_size(12)
                                .text_color(cpui::Color::hex(theme::TEXT()));
                        });
                        if resp.clicked() { quote = true; }
                    });
                if quote {
                    let quoted = crate::components::quote_selection_popover::build_quoted_selection(&selected);
                    let quoted = quoted.trim_end_matches('\n');
                    if !self.input.is_empty() && !self.input.ends_with('\n') {
                        self.input.push('\n');
                    }
                    self.input.push_str(&quoted);
                    self.input.push_str("\n\n");
                }
            }
        }
        // GUI notification (native push equivalent): blue dot + text,
        // top-right, auto-dismiss after 5s.
        if let Some((text, since)) = self.gui_notice.clone() {
            if since.elapsed().as_secs() >= 5 {
                self.gui_notice = None;
            } else {
                ui.request_repaint();
                let w = 260;
                ui.row().absolute().top(12).left((vw as i32 - w - 12).max(0)).w(w)
                    .px(12).py(10).gap(8).items_center().rounded(8)
                    .bg(cpui::Color::hex(theme::PANEL()))
                    .border(1, cpui::Color::hex(theme::BORDER()))
                    .shadow(16, 4, cpui::Color::hex(0x000000).alpha(0.35))
                    .children(|ui| {
                        ui.column().w(8).h(8).rounded(4)
                            .bg(cpui::Color::hex(0x3b82f6)).children(|_| {});
                        ui.text(text).text_size(13).text_color(cpui::Color::hex(theme::TEXT()));
                    });
            }
        }
        crate::components::directory_picker::directory_picker(self, ui, vw as i32, vh as i32);
        });
        crate::frame_log::record_ui(__ui_t0.elapsed());
        if streaming {
            ui.request_repaint();
        }
    }
}


/// Total user turns in a session file (from the shared incremental index).
fn count_file_user_turns(path: &str) -> usize {
    crate::lib::session_index::user_turn_count(path)
}

/// `projectOrder` from pi-web's state file: the sidebar's group order.
fn project_order_std() -> Vec<String> {
    let agent = crate::agent_dir();
    let path = format!("{agent}/pi-web-session-state.json");
    let Ok(text) = std::fs::read_to_string(path) else { return Vec::new() };
    let Ok(root) = crate::lib::global_settings_file::parse_json_value(&text) else {
        return Vec::new();
    };
    match &root {
        crate::lib::codemode_settings::SettingsValue::Object(map) => match map.get("projectOrder") {
            Some(crate::lib::codemode_settings::SettingsValue::Array(items)) => items
                .iter()
                .filter_map(|item| match item {
                    crate::lib::codemode_settings::SettingsValue::String(s) => Some(s.clone()),
                    _ => None,
                })
                .collect(),
            _ => Vec::new(),
        },
        _ => Vec::new(),
    }
}

/// projects[key].pinnedAt from pi-web's state file.
fn project_pinned_at_std() -> std::collections::HashMap<String, f64> {
    let agent = crate::agent_dir();
    let path = format!("{agent}/pi-web-session-state.json");
    let mut out = std::collections::HashMap::new();
    let Ok(text) = std::fs::read_to_string(path) else { return out };
    let Ok(root) = crate::lib::global_settings_file::parse_json_value(&text) else { return out };
    if let crate::lib::codemode_settings::SettingsValue::Object(map) = &root {
        if let Some(crate::lib::codemode_settings::SettingsValue::Object(projects)) = map.get("projects") {
            for (key, entry) in projects {
                if let crate::lib::codemode_settings::SettingsValue::Object(entry) = entry {
                    if let Some(crate::lib::codemode_settings::SettingsValue::Number(at)) = entry.get("pinnedAt") {
                        out.insert(key.clone(), *at);
                    }
                }
            }
        }
    }
    out
}

/// Archived session ids from pi-web's state file.
fn pinned_ids_std() -> std::collections::HashSet<String> {
    session_state_ids_std("pinnedAt")
}

fn archived_ids_std() -> std::collections::HashMap<String, f64> { session_state_times_std("archivedAt") }

fn session_state_times_std(key: &str) -> std::collections::HashMap<String, f64> {
    let agent = crate::agent_dir();
    let path = format!("{agent}/pi-web-session-state.json");
    let Ok(text) = std::fs::read_to_string(path) else { return Default::default() };
    let Ok(root) = crate::lib::global_settings_file::parse_json_value(&text) else {
        return Default::default();
    };
    let mut out = std::collections::HashMap::new();
    if let crate::lib::codemode_settings::SettingsValue::Object(map) = &root {
        if let Some(crate::lib::codemode_settings::SettingsValue::Object(sessions)) = map.get("sessions") {
            for (id, value) in sessions {
                if let crate::lib::codemode_settings::SettingsValue::Object(entry) = value {
                    if let Some(crate::lib::codemode_settings::SettingsValue::Number(at)) = entry.get(key) {
                        out.insert(id.clone(), *at);
                    }
                }
            }
        }
    }
    out
}

fn session_state_ids_std(key: &str) -> std::collections::HashSet<String> {
    let agent = crate::agent_dir();
    let path = format!("{agent}/pi-web-session-state.json");
    let Ok(text) = std::fs::read_to_string(path) else {
        return Default::default();
    };
    let Ok(root) = crate::lib::global_settings_file::parse_json_value(&text) else {
        return Default::default();
    };
    match &root {
        crate::lib::codemode_settings::SettingsValue::Object(map) => match map.get("sessions") {
            Some(crate::lib::codemode_settings::SettingsValue::Object(sessions)) => sessions
                .iter()
                .filter(|(_, value)| match value {
                    crate::lib::codemode_settings::SettingsValue::Object(entry) => {
                        entry.contains_key(key)
                    }
                    _ => false,
                })
                .map(|(id, _)| id.clone())
                .collect(),
            _ => Default::default(),
        },
        _ => Default::default(),
    }
}

/// Archived sessions from pi-web's state file (`archivedAt` entries).
fn archived_count_std() -> usize {
    let agent = crate::agent_dir();
    let path = format!("{agent}/pi-web-session-state.json");
    let Ok(text) = std::fs::read_to_string(path) else {
        return 0;
    };
    let Ok(root) = crate::lib::global_settings_file::parse_json_value(&text) else {
        return 0;
    };
    match &root {
        crate::lib::codemode_settings::SettingsValue::Object(map) => match map.get("sessions") {
            Some(crate::lib::codemode_settings::SettingsValue::Object(sessions)) => sessions
                .values()
                .filter(|value| match value {
                    crate::lib::codemode_settings::SettingsValue::Object(entry) => {
                        entry.contains_key("archivedAt")
                    }
                    _ => false,
                })
                .count(),
            _ => 0,
        },
        _ => 0,
    }
}

impl Shell {
    /// 完整历史: reload the full message history from the agent.
    pub fn reload_history(&mut self) {
        if let Some(agent) = &self.agent {
            let _ = agent.send_command("get_messages", "");
        }
    }

    /// 生成标题: web POST /api/sessions/{id}/auto-name (server-side, does
    /// not touch the conversation). Native equivalent: ephemeral pi -p
    /// --no-session run over an excerpt, then append session_info.
    pub fn generate_title(&mut self) {
        if self.messages.is_empty() || self.conversation.agent_running { return; }
        if self.auto_name_status == "naming" { return; }
        let mut excerpt = String::new();
        for m in self.messages.iter().take(6) {
            let role = match m.role { crate::model::Role::User => "用户", crate::model::Role::Assistant => "助手", _ => continue };
            let text: String = m.text.chars().take(500).collect();
            if !text.trim().is_empty() { excerpt.push_str(&format!("{role}：{text}\\n")); }
        }
        if excerpt.trim().is_empty() { return; }
        self.auto_name_status = "naming".to_string();
        let (tx, rx) = std::sync::mpsc::channel();
        self.auto_name_rx = Some(rx);
        std::thread::spawn(move || {
            let prompt = format!("用不超过20个字给下面这段会话起个标题，只回标题本身，不要标点包裹：\\n{excerpt}");
            let out = std::process::Command::new("pi")
                .args(["-p", "--no-session", "--no-tools", "--no-extensions", "--no-skills", "--no-context-files"])
                .arg(&prompt)
                .output();
            let result = match out {
                Ok(o) if o.status.success() => {
                    let title = String::from_utf8_lossy(&o.stdout).trim().lines().next().unwrap_or("").trim().trim_matches(|ch| ch == '"' || ch == '《' || ch == '》').to_string();
                    if title.is_empty() { Err("empty title".to_string()) } else { Ok(title.chars().take(40).collect()) }
                }
                Ok(o) => Err(format!("pi exit {}", o.status)),
                Err(e) => Err(e.to_string()),
            };
            let _ = tx.send(result);
        });
    }
}

impl Shell {
    /// setFilesSectionCollapsed: every fold/unfold (toggle, the keys
    /// that reveal the files) moves 180ms and persists.
    pub fn set_files_collapsed(&mut self, collapsed: bool) {
        if collapsed == self.files_collapsed { return; }
        self.files_fold_from = self.files_h_shown;
        self.files_fold_start = Some(Instant::now());
        self.files_collapsed = collapsed;
        self.cfg.values.insert("files-collapsed", if collapsed { 1.0 } else { 0.0 });
        self.cfg.save();
    }

    /// Lazy get_commands request when the slash palette first opens
    /// (ChatInput.tsx effect on slashQuery). Without an agent the built-in
    /// commands still render immediately.
    pub fn ensure_slash_commands(&mut self) {
        if self.slash_requested { return; }
        self.slash_requested = true;
        if let Some(agent) = &self.agent {
            self.slash_loading = true;
            let _ = agent.send_command("get_commands", "");
        }
    }

    /// applySlashCommand / closing the palette: next open asks again.
    pub fn reset_slash_commands(&mut self) {
        self.slash_requested = false;
        self.slash_loading = false;
        self.slash_active = 0;
        self.slash_last_query.clear();
        self.slash_dismissed = false;
    }

    pub fn toggle_sidebar_panel(&mut self, name: &'static str) {
        // Settings entry restores the last section (web settings-navigation).
        let name = if name == "设置" { self.cfg.section } else { name };
        self.sidebar_panel = if self.sidebar_panel == Some(name) {
            None
        } else {
            Some(name)
        };
        if name == "技能" {
            if let Some(agent) = &self.agent {
                let _ = agent.send_command("get_commands", "");
            }
        }
    }


    /// AppShell handleRightPanelToggle: flip the panel; on mobile it
    /// also closes the drawer/top panels (drawer part here).
    pub fn toggle_right_panel(&mut self, is_mobile: bool) {
        if is_mobile {
            self.sidebar_open_mobile = false;
        }
        self.right_panel_open = !self.right_panel_open;
        if !self.right_panel_open {
            self.right_panel_expanded = false;
        }
    }

    /// AppShell handleOpenFile: one tab per path, activate it, open
    /// the right panel.
    pub fn open_file(&mut self, path: &str) {
        self.open_file_mode(path, None);
    }

    /// handleOpenFile with options: modeHint "diff" (changes list), else the
    /// file-kind default (Markdown/HTML/table/image open as Preview, code as
    /// Source).
    pub fn open_file_mode(&mut self, path: &str, mode_hint: Option<&str>) {
        // File link target: `:42`, `:42:7`, `:10-20`, `#L42` suffixes
        // (lib/file-links.ts LINE_SUFFIX / LINE_FRAGMENT).
        let (path, target) = split_file_link_target(path);
        self.file_target_lines = target;
        let path = path.replace('\\', "/");
        if !self.file_tabs.contains(&path) {
            self.file_tabs.push(path.clone());
        }
        if self.active_file_tab.as_deref() != Some(path.as_str()) {
            self.file_editing = false;
            // Per-tab viewer state (file-tab-state viewerState): park the
            // outgoing tab's mode/wrap, restore the incoming tab's.
            if let Some(out) = self.active_file_tab.clone() {
                if !out.starts_with("agent:") && !out.starts_with("term:") {
                    self.file_viewer_states.retain(|(p, _, _)| p != &out);
                    self.file_viewer_states.push((out, self.file_view_mode.clone(), self.file_wrap));
                }
            }
            if let Some((_, mode, wrap)) = self.file_viewer_states.iter().find(|(p, _, _)| p == &path).cloned() {
                self.file_view_mode = mode;
                self.file_wrap = wrap;
            } else {
                self.file_view_mode = crate::components::app_shell::default_file_view_mode(&path);
            }
        }
        if let Some(mode) = mode_hint {
            self.file_view_mode = mode.to_string();
        }
        self.active_file_tab = Some(path);
        self.right_panel_open = true;
    }

    /// Agent tabs (AppShell agentTabs): a member session as a right-panel
    /// tab, id `agent:<path>`, beside the file tabs.

    /// Draw the open archive menu (bar / project / row) as a floating
    /// SidebarMenu overlay, or its delete question when one is asked.
    /// One floating SidebarMenu for every sidebar popup (SessionSidebar.tsx
    /// `<SidebarMenu>` portaled to document.body): a session row's menu, a
    /// project group's menu, the archive view's three menus, and the files
    /// upload menu. One code path builds the items (lib/sidebar_menus.rs) and
    /// renders them; placement is `placeSidebarMenu` from the opener's rect.
    fn show_sidebar_menu(&mut self, ui: &mut Ui<'_>) {
        use crate::components::sidebar_menu::{
            close_shell_menus, open_shell_menu, place_sidebar_menu, ArchiveMenu,
            ShellMenu, SidebarMenuAnchor, SidebarMenuViewport, MENU_MARGIN,
        };
        use crate::lib::sidebar_menus::{
            group_menu_items, session_menu_items, upload_menu_items, GroupMenuInput,
            SessionRowContext, SidebarFamilyStatus, SidebarMenuEntry, SidebarProject,
        };
        let Some(menu) = open_shell_menu(self) else { return };
        let (vw, vh) = ui.window_size();
        // Close a row/group menu when its row/group is no longer on the page
        // (SessionSidebar.tsx: a visible row that left the tree takes its menu
        // with it).
        if let ShellMenu::Row(path) = &menu {
            let exists = self.groups.iter().any(|(_, rows)| {
                rows.iter().any(|r| &r.path == path && !r.hidden && !self.is_archived(r))
            });
            if !exists {
                close_shell_menus(self);
                return;
            }
        }
        if let ShellMenu::Group(key) = &menu {
            let exists = self.groups.iter().any(|(_, rows)| {
                rows.first().map(|r| &r.cwd == key).unwrap_or(false)
            });
            if self.sidebar_panel == Some("归档") || !exists {
                close_shell_menus(self);
                return;
            }
        }
        // The archive view's menus belong to the archive page only.
        if matches!(menu, ShellMenu::Archive(_)) && self.sidebar_panel != Some("归档") {
            self.archive_bar_menu = false;
            self.archive_group_menu = None;
            self.archived_menu = None;
            self.archive_delete_confirm = None;
            return;
        }
        // Escape closes any open sidebar menu.
        if ui.key_pressed(cpui::Key::Escape) {
            close_shell_menus(self);
            self.archive_delete_confirm = None;
            self.session_rename = None;
            self.session_delete_confirm = None;
            self.group_rename = None;
            self.group_delete_confirm = None;
            return;
        }
        let (ax, ay, aw, ah) = menu.anchor(self);
        let t = crate::components::session_sidebar::archive_menu_t;

        // The items as the web's `lib/sidebar-menus.ts` builds them.
        let mut items: Vec<SidebarMenuEntry> = Vec::new();
        let mut row_context = SessionRowContext::All;
        let mut group_project: Option<SidebarProject> = None;
        if let ShellMenu::Row(path) = &menu {
            if let Some((name, row)) = self.groups.iter().find_map(|(name, rows)| {
                rows.iter().find(|r| &r.path == path).map(|r| (name, r))
            }) {
                let row_id = row.id.clone();
                let pinned = self.pinned_ids.contains(&row_id);
                row_context = if pinned { SessionRowContext::Pinned } else { SessionRowContext::All };
                let running = self.session_is_running(&row.path, &row_id);
                let unread = crate::lib::running_poll::unread_ids().iter().any(|id| {
                    let id8: String = row_id.chars().take(8).collect();
                    id == &row_id || (!id8.is_empty() && id.starts_with(&id8))
                });
                let _ = name;
                let status = SidebarFamilyStatus { transient: false, unread, running };
                items = session_menu_items(row_context, status, &t);
            }
        }
        if let ShellMenu::Group(key) = &menu {
            let projects = crate::components::session_sidebar::project_list(self);
            let current_cwd = self.selected_path.clone();
            let tree_projects: Vec<crate::lib::session_tree::SidebarProject> = projects.iter().map(|p| {
                let current = self.groups.iter().find(|(_, rows)| {
                    rows.first().map(|r| &r.cwd == &p.key).unwrap_or(false)
                }).map(|(_, rows)| rows.iter().any(|r| r.path == current_cwd)).unwrap_or(false);
                crate::lib::session_tree::SidebarProject {
                    key: p.key.clone(), root: p.root.clone(), name: p.name.clone(),
                    custom_name: p.custom_name.clone(), pinned: p.pinned, current,
                }
            }).collect();
            let project = projects.iter().find(|p| &p.key == key).cloned();
            if let Some(project) = project {
                let rows: Vec<_> = self.groups.iter()
                    .find(|(_, rows)| rows.first().map(|r| &r.cwd == key).unwrap_or(false))
                    .map(|(_, rows)| rows.clone())
                    .unwrap_or_default();
                let now_ms = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_millis() as i64).unwrap_or(0);
                let older_cutoff = now_ms - 7 * 24 * 3600 * 1000;
                let live: Vec<_> = rows.iter().filter(|r| !r.hidden && !self.is_archived(r)).collect();
                let older_count = live.iter().filter(|r| (r.modified_ms as i64) < older_cutoff).count();
                let all_count = live.len();
                let archived_count = rows.iter().filter(|r| self.is_archived(r)).count();
                let deletable_count = rows.len();
                let expansion: Vec<(String, bool)> = self.group_expansion.iter()
                    .map(|(k, v)| (k.clone(), *v)).collect();
                let input = GroupMenuInput {
                    project: project.clone(),
                    projects: projects.clone(),
                    group_expansion: expansion.clone(),
                    older_count,
                    all_count,
                    archived_count,
                    deletable_count,
                    file_manager_label: Some(crate::components::session_sidebar::file_manager_label()),
                };
                let up = crate::lib::session_tree::adjacent_project_move(
                    &tree_projects, key, crate::lib::session_tree::ProjectMoveDirection::Up);
                let down = crate::lib::session_tree::adjacent_project_move(
                    &tree_projects, key, crate::lib::session_tree::ProjectMoveDirection::Down);
                let tree_lookup: Vec<crate::lib::session_tree::SidebarProject> = tree_projects.clone();
                items = group_menu_items(&input, up.map(|m| crate::lib::sidebar_menus::ProjectMove {
                    anchor_key: m.anchor_key,
                    position: match m.position {
                        crate::lib::session_ui_state_shared::ProjectMovePosition::Before => crate::lib::sidebar_menus::ProjectMovePosition::Before,
                        crate::lib::session_ui_state_shared::ProjectMovePosition::After => crate::lib::sidebar_menus::ProjectMovePosition::After,
                    },
                }), down.map(|m| crate::lib::sidebar_menus::ProjectMove {
                    anchor_key: m.anchor_key,
                    position: match m.position {
                        crate::lib::session_ui_state_shared::ProjectMovePosition::Before => crate::lib::sidebar_menus::ProjectMovePosition::Before,
                        crate::lib::session_ui_state_shared::ProjectMovePosition::After => crate::lib::sidebar_menus::ProjectMovePosition::After,
                    },
                }), |p, exp| {
                    tree_lookup.iter().find(|tp| tp.key == p.key)
                        .map(|tp| crate::lib::session_tree::is_group_expanded(tp, exp))
                        .unwrap_or(p.pinned)
                }, &t);
                group_project = Some(project);
            }
        }
        if let ShellMenu::Archive(amenu) = &menu {
            let projects = crate::components::session_sidebar::archive_projects(self);
            match amenu {
                ArchiveMenu::Bar => {
                    let collapsed = crate::components::session_sidebar::load_archive_collapsed(self);
                    let group_count = projects.len();
                    let folded_count = projects.iter()
                        .filter(|p| collapsed.iter().any(|k| k == &p.key)).count();
                    let all_count: usize = projects.iter().map(|p| p.rows.len()).sum();
                    let cutoff = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_millis() as i64).unwrap_or(0) - 30 * 24 * 3600 * 1000;
                    let old_count: usize = projects.iter().flat_map(|p| p.rows.iter())
                        .filter(|r| (r.archived_at as i64) < cutoff).count();
                    let input = crate::lib::sidebar_menus::ArchiveMenuInput {
                        group_count, folded_count, all_count, old_count,
                    };
                    items = crate::lib::sidebar_menus::archive_menu_items(&input, &t);
                }
                ArchiveMenu::Group(key) => {
                    let count = projects.iter().find(|p| &p.key == key)
                        .map(|p| p.rows.len()).unwrap_or(0);
                    items = crate::lib::sidebar_menus::archive_group_menu_items(count, &t);
                }
                ArchiveMenu::Row(_) => {
                    let status = SidebarFamilyStatus::default();
                    items = session_menu_items(SessionRowContext::Archive, status, &t);
                }
            }
        }
        if matches!(menu, ShellMenu::Upload) {
            items = upload_menu_items(&t);
        }
        if let ShellMenu::File(_, is_dir, _) = &menu {
            let label = crate::components::session_sidebar::file_manager_label();
            items = crate::lib::sidebar_menus::file_menu_items(
                *is_dir, &t, true, Some(label.as_str()));
        }

        // The delete question replaces a menu's body (askArchiveDelete /
        // askProjectDelete): heading, notes, Delete N / Cancel.
        let question = if let ShellMenu::Archive(a) = &menu {
            self.archive_delete_confirm.clone().filter(|(scope, _)| match a {
                ArchiveMenu::Bar => scope == "old" || scope == "all",
                ArchiveMenu::Group(key) => scope == key,
                ArchiveMenu::Row(path) => scope == &format!("row:{path}"),
            })
        } else {
            None
        };
        let group_question = if let ShellMenu::Group(key) = &menu {
            if self.group_delete_confirm.as_deref() == Some(key.as_str()) {
                Some(key.clone())
            } else { None }
        } else { None };

        let est_h: f32 = if question.is_some() || group_question.is_some() {
            112.0
        } else {
            crate::ui::sidebar_menu_height(&items)
        };
        let width = menu.width();
        let (left, top) = place_sidebar_menu(
            SidebarMenuAnchor::Rect {
                left: ax, top: ay, right: ax + aw, bottom: ay + ah, align_end: true,
            },
            (width, est_h),
            SidebarMenuViewport { left: 0.0, top: 0.0, width: vw, height: vh },
            MENU_MARGIN,
        );
        // Click outside the menu closes it: a full-window transparent backdrop
        // below the floating panel takes the press.
        let (_, backdrop) = ui.column().absolute().left(0).top(0)
            .w(vw as i32).h(vh as i32).children_with_response(|_| {});
        if backdrop.clicked() {
            close_shell_menus(self);
            self.archive_delete_confirm = None;
            self.session_rename = None;
            self.session_delete_confirm = None;
            self.group_rename = None;
            self.group_delete_confirm = None;
            return;
        }
        let mut action: Option<String> = None;
        let mut confirm_done = false;
        let mut cancel_done = false;
        crate::ui::sidebar_menu_surface(ui, left, top, width, |ui| {
            if let Some((scope, count)) = &question {
                let section = if scope == "old" || scope == "all" { Some(scope.as_str()) } else { None };
                let projects = crate::components::session_sidebar::archive_projects(self);
                let project_name = match &menu {
                    ShellMenu::Archive(ArchiveMenu::Group(key)) => projects.iter()
                        .find(|p| &p.key == key).map(|p| p.name.as_str()),
                    _ => None,
                };
                let q = crate::components::sidebar_menu::archive_delete_question_text(
                    section, project_name, *count);
                let (confirmed, cancelled) = crate::ui::menu_question_answers(
                    ui, &q.0, &q.1, *count);
                if confirmed && *count > 0 { confirm_done = true; }
                if cancelled { cancel_done = true; }
            } else if let Some(key) = &group_question {
                let rows_len = self.groups.iter()
                    .find(|(_, rows)| rows.first().map(|r| &r.cwd == key).unwrap_or(false))
                    .map(|(_, rows)| rows.len()).unwrap_or(0);
                let project = group_project.as_ref();
                let q = crate::lib::sidebar_menus::project_delete_question(
                    &SidebarProject {
                        key: project.map(|p| p.key.clone()).unwrap_or_else(|| key.clone()),
                        root: project.map(|p| p.root.clone()).unwrap_or_else(|| key.clone()),
                        name: project.map(|p| p.name.clone()).unwrap_or_else(|| key.clone()),
                        pinned: project.map(|p| p.pinned).unwrap_or(false),
                        custom_name: project.and_then(|p| p.custom_name.clone()),
                    },
                    &vec![String::new(); rows_len],
                    0,
                    &t,
                );
                let heading = crate::lib::lib_i18n_format::interpolate_message(
                    &q.heading,
                    &[("name", project.map(|p| p.name.as_str()).unwrap_or(key.as_str()))],
                );
                let (confirmed, cancelled) = crate::ui::menu_question_answers(
                    ui, &heading, &q.notes, q.count);
                if confirmed { confirm_done = true; }
                if cancelled { cancel_done = true; }
            } else {
                action = crate::ui::sidebar_menu_entries(ui, &items);
            }
        });
        if cancel_done {
            if question.is_some() { self.archive_delete_confirm = None; }
            if group_question.is_some() { self.group_delete_confirm = None; }
            if self.session_delete_confirm.is_some() { self.session_delete_confirm = None; }
            return;
        }
        if confirm_done {
            if let Some((scope, _)) = self.archive_delete_confirm.take() {
                crate::components::session_sidebar::archive_delete(self, &scope);
                close_shell_menus(self);
                return;
            }
            if let Some(key) = group_question.clone() {
                let rows: Vec<_> = self.groups.iter()
                    .find(|(_, rows)| rows.first().map(|r| r.cwd == key).unwrap_or(false))
                    .map(|(_, rows)| rows.iter().map(|r| r.path.clone()).collect())
                    .unwrap_or_default();
                for p in rows { let _ = std::fs::remove_file(&p); }
                self.groups.retain(|(name, _)| name != &key);
                self.group_delete_confirm = None;
                close_shell_menus(self);
                return;
            }
        }
        if let Some(id) = action {
            if matches!(menu, ShellMenu::Upload) {
                match id.as_str() {
                    "upload-files" => { ui.show_file_dialog("upload-files", cpui::FileDialog::open_files()); }
                    "upload-folder" => { ui.show_file_dialog("upload-folder", cpui::FileDialog::open_folder()); }
                    _ => {}
                }
                close_shell_menus(self);
                return;
            }
            self.run_sidebar_menu_action(&menu, &id, row_context, group_project.as_ref());
        }
    }
    /// Run one item of the open floating sidebar menu. The actions are the
    /// web's `runSessionAction` / `groupMenuItems` actions / archive actions.
    fn run_sidebar_menu_action(
        &mut self,
        menu: &crate::components::sidebar_menu::ShellMenu,
        id: &str,
        row_context: crate::lib::sidebar_menus::SessionRowContext,
        group_project: Option<&crate::lib::sidebar_menus::SidebarProject>,
    ) {
        use crate::components::sidebar_menu::{close_shell_menus, ArchiveMenu, ShellMenu};
        match menu {
            ShellMenu::Row(path) => {
                let (title, cwd, row_id) = self.groups.iter().find_map(|(_, rows)| {
                    rows.iter().find(|r| &r.path == path)
                        .map(|r| (r.title.clone(), r.cwd.clone(), r.id.clone()))
                }).unwrap_or_else(|| (String::new(), String::new(), String::new()));
                match id {
                    "pin" | "unpin" => {
                        self.pin_session(path);
                        close_shell_menus(self);
                    }
                    "rename" => {
                        self.session_rename = Some((path.clone(), title));
                        close_shell_menus(self);
                    }
                    "fork" => match crate::lib::pi_rpc_events::fork_session_branch(path) {
                        Ok((p, _)) => {
                            let t = p.rsplit('/').next().unwrap_or(&p).to_string();
                            self.file_notice = format!("已分叉：{t}");
                        }
                        Err(e) => self.file_notice = e,
                    },
                    "mark-read" => {
                        crate::lib::running_poll::clear_unread(path);
                        close_shell_menus(self);
                    }
                    "mark-unread" => {
                        crate::lib::running_poll::mark_unread(path);
                        close_shell_menus(self);
                    }
                    "archive" => {
                        self.archive_session(path);
                        close_shell_menus(self);
                    }
                    "unarchive" => {
                        self.unarchive_session(path);
                        close_shell_menus(self);
                    }
                    "insert-into-chat" => {
                        let id = path.rsplit('/').next().unwrap_or("").trim_end_matches(".jsonl")
                            .rsplit('_').next().unwrap_or("").to_string();
                        let ids: Vec<String> = self.attached_refs.iter().map(|r| r.id.clone()).collect();
                        if crate::components::chat_input::can_add_session_reference(&ids, &id) {
                            self.attached_refs.push(crate::lib::session_reference_target::SessionReferenceTarget {
                                id, title, cwd: Some(cwd), modified: None,
                            });
                        }
                        close_shell_menus(self);
                    }
                    "open-new-tab" => {
                        self.open_agent_tab(path);
                        close_shell_menus(self);
                    }
                    "copy-id" => {
                        let sid = path.rsplit('/').next().unwrap_or("").trim_end_matches(".jsonl")
                            .rsplit('_').next().unwrap_or("").to_string();
                        crate::clipboard::copy_text(sid);
                        close_shell_menus(self);
                    }
                    "delete" => {
                        self.session_delete_confirm = Some(path.clone());
                        self.row_menu_path = Some(path.clone());
                    }
                    _ => { close_shell_menus(self); }
                }
            }
            ShellMenu::Group(key) => {
                let Some(project) = group_project.cloned().or_else(|| {
                    crate::components::session_sidebar::project_list(self)
                        .into_iter().find(|p| &p.key == key)
                }) else { close_shell_menus(self); return };
                let all: Vec<String> = self.groups.iter()
                    .filter_map(|(_, rows)| rows.first().map(|r| r.cwd.clone())).collect();
                match id {
                    "rename-save" => {
                        if let Some((k, name)) = self.group_rename.take() {
                            let trimmed = name.trim().to_string();
                            if trimmed.is_empty() { self.project_names.remove(&k); }
                            else { self.project_names.insert(k, trimmed); }
                            self.save_project_state();
                        }
                        close_shell_menus(self);
                    }
                    "pin-project" => { self.pin_project(&project.key); close_shell_menus(self); }
                    "rename-project" => {
                        self.group_rename = Some((project.key.clone(), project.name.clone()));
                        close_shell_menus(self);
                    }
                    "reset-project-name" => {
                        self.project_names.remove(&project.key);
                        self.save_project_state();
                        close_shell_menus(self);
                    }
                    "open-in-files" => {
                        if !project.key.is_empty() { self.open_project(&project.key); }
                        self.right_panel_open = true;
                        close_shell_menus(self);
                    }
                    "open-new-tab" => { self.open_agent_tab(""); close_shell_menus(self); }
                    "open-in-file-manager" => {
                        if !project.key.is_empty() {
                            let _ = std::process::Command::new("xdg-open").arg(&project.key).spawn();
                        }
                        close_shell_menus(self);
                    }
                    "move-up" | "move-down" => {
                        self.move_project(&project.key, if id == "move-up" { -1 } else { 1 }, &all);
                        close_shell_menus(self);
                    }
                    "collapse-others" | "expand-all" => {
                        let expand = id == "expand-all";
                        let this_name = self.groups.iter()
                            .find(|(_, rows)| rows.first().map(|r| r.cwd == project.key).unwrap_or(false))
                            .map(|(name, _)| name.clone());
                        for (name, _) in self.groups.clone() {
                            let v = if expand { true } else { Some(&name) == this_name.as_ref() };
                            self.group_expansion.insert(name, v);
                        }
                        self.persist_group_expansion();
                        close_shell_menus(self);
                    }
                    "archive-older" | "archive-all" => {
                        let cutoff = std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .map(|d| d.as_millis() as i64).unwrap_or(0) - 7 * 24 * 3600 * 1000;
                        let rows: Vec<_> = self.groups.iter()
                            .find(|(_, rows)| rows.first().map(|r| r.cwd == *key).unwrap_or(false))
                            .map(|(_, rows)| rows.clone()).unwrap_or_default();
                        let paths: Vec<String> = rows.iter().filter(|r| {
                            !r.hidden && !self.is_archived(r)
                                && (id == "archive-all" || (r.modified_ms as i64) < cutoff)
                        }).map(|r| r.path.clone()).collect();
                        for path in paths { self.archive_session(&path); }
                        close_shell_menus(self);
                    }
                    "view-archived" => {
                        self.sidebar_panel = Some("归档");
                        close_shell_menus(self);
                    }
                    "delete-all" => {
                        self.group_delete_confirm = Some(project.key.clone());
                        // keep the menu open showing the question
                    }
                    _ => { close_shell_menus(self); }
                }
            }
            ShellMenu::Archive(ArchiveMenu::Bar) => match id {
                "collapse-all" | "expand-all" => {
                    let collapsed = crate::components::session_sidebar::load_archive_collapsed(self);
                    let projects = crate::components::session_sidebar::archive_projects(self);
                    let keys: Vec<String> = projects.iter().map(|p| p.key.clone()).collect();
                    let next = crate::components::session_sidebar::set_all_archive_groups_expanded(
                        &collapsed, &keys, id == "expand-all");
                    crate::components::session_sidebar::save_archive_collapsed(self, &next);
                    close_shell_menus(self);
                }
                "restore-all" => {
                    crate::components::session_sidebar::archive_restore(self, "all");
                    close_shell_menus(self);
                }
                "delete-old" | "delete-all" => {
                    let scope = if id == "delete-old" { "old" } else { "all" };
                    let projects = crate::components::session_sidebar::archive_projects(self);
                    let cutoff = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_millis() as i64).unwrap_or(0) - 30 * 24 * 3600 * 1000;
                    let count = projects.iter().flat_map(|p| p.rows.iter()).filter(|r| {
                        if scope == "all" { true } else { (r.archived_at as i64) < cutoff }
                    }).count();
                    self.archive_delete_confirm = Some((scope.to_string(), count));
                    self.archive_bar_menu = true;
                }
                _ => { close_shell_menus(self); }
            },
            ShellMenu::Archive(ArchiveMenu::Group(key)) => match id {
                "restore-all" => {
                    let projects = crate::components::session_sidebar::archive_projects(self);
                    if let Some(p) = projects.iter().find(|p| &p.key == key) {
                        for r in &p.rows { self.unarchive_session(&r.path); }
                    }
                    close_shell_menus(self);
                }
                "delete-all" => {
                    let projects = crate::components::session_sidebar::archive_projects(self);
                    let count = projects.iter().find(|p| &p.key == key).map(|p| p.rows.len()).unwrap_or(0);
                    self.archive_delete_confirm = Some((key.clone(), count));
                    self.archive_group_menu = Some(key.clone());
                }
                _ => { close_shell_menus(self); }
            },
            ShellMenu::Archive(ArchiveMenu::Row(path)) => {
                let projects = crate::components::session_sidebar::archive_projects(self);
                match id {
                    "unarchive" => { self.unarchive_session(path); close_shell_menus(self); }
                    "pin" => { self.pin_session(path); close_shell_menus(self); }
                    "rename" => {
                        let title = projects.iter().flat_map(|p| p.rows.iter())
                            .find(|r| &r.path == path).map(|r| r.title.clone()).unwrap_or_default();
                        self.session_rename = Some((path.clone(), title));
                        close_shell_menus(self);
                    }
                    "fork" => match crate::lib::pi_rpc_events::fork_session_branch(path) {
                        Ok((p, _)) => {
                            let t = p.rsplit('/').next().unwrap_or(&p).to_string();
                            self.file_notice = format!("已分叉：{t}");
                            close_shell_menus(self);
                        }
                        Err(e) => self.file_notice = e,
                    },
                    "insert-into-chat" => {
                        let sid = path.rsplit('/').next().unwrap_or("").trim_end_matches(".jsonl")
                            .rsplit('_').next().unwrap_or("").to_string();
                        let ids: Vec<String> = self.attached_refs.iter().map(|r| r.id.clone()).collect();
                        if crate::components::chat_input::can_add_session_reference(&ids, &sid) {
                            let title = projects.iter().flat_map(|p| p.rows.iter())
                                .find(|r| &r.path == path).map(|r| r.title.clone()).unwrap_or_default();
                            let cwd = projects.iter().find(|p| p.rows.iter().any(|r| &r.path == path))
                                .map(|p| p.key.clone());
                            self.attached_refs.push(crate::lib::session_reference_target::SessionReferenceTarget {
                                id: sid, title, cwd, modified: None,
                            });
                        }
                        close_shell_menus(self);
                    }
                    "open-new-tab" => { self.open_agent_tab(path); close_shell_menus(self); }
                    "copy-id" => {
                        let sid = path.rsplit('/').next().unwrap_or("").trim_end_matches(".jsonl")
                            .rsplit('_').next().unwrap_or("").to_string();
                        crate::clipboard::copy_text(sid);
                        close_shell_menus(self);
                    }
                    "delete" => {
                        self.archive_delete_confirm = Some((format!("row:{path}"), 1));
                        self.archived_menu = Some(path.clone());
                    }
                    _ => { close_shell_menus(self); }
                }
            }
            ShellMenu::Upload => {
                close_shell_menus(self);
            }
            ShellMenu::File(path, is_dir, name) => {
                match id {
                    "mention" => {
                        let cwd = self.files_cwd();
                        let rel = path.strip_prefix(&format!("{cwd}/")).unwrap_or(path).to_string();
                        self.input.push_str(&format!("@{rel} "));
                    }
                    "copy-path" => crate::clipboard::copy_text(path.clone()),
                    "download" => {
                        let home = std::env::var("HOME").unwrap_or_default();
                        let dest = format!("{home}/Downloads/{name}");
                        match std::fs::copy(path, &dest) {
                            Ok(_) => self.file_notice = format!("已下载到 {dest}"),
                            Err(e) => self.file_notice = format!("下载失败：{e}"),
                        }
                    }
                    "reveal" => {
                        let parent = std::path::Path::new(path).parent()
                            .map(|p| p.to_string_lossy().into_owned())
                            .unwrap_or_else(|| path.clone());
                        let _ = std::process::Command::new("xdg-open").arg(parent).spawn();
                    }
                    "rename" => self.file_rename = Some((path.clone(), name.clone())),
                    "new-folder" => {
                        self.creating_folder = true;
                        self.new_folder_name.clear();
                    }
                    "delete" => self.file_delete_confirm = Some(path.clone()),
                    _ => {}
                }
                let _ = is_dir;
                close_shell_menus(self);
            }
        }
    }

    pub fn open_agent_tab(&mut self, path: &str) {
        let id = format!("agent:{path}");
        if !self.file_tabs.contains(&id) {
            self.file_tabs.push(id.clone());
        }
        self.active_file_tab = Some(id);
        self.right_panel_open = true;
        self.persist_agent_tabs();
        if !self.tab_agents.iter().any(|t| t.path == path) {
            // Side chats run only SIDE_TOOLS (side-session.ts); the source
            // keeps the parent list in the request for prompt cache and cuts
            // runnable tools via a policy extension — same runnable set here
            // via pi's --tools allowlist.
            let is_side = std::fs::read_to_string(path).map(|t| t.contains("\"pi-web:side\"")).unwrap_or(false);
            let client = if is_side {
                let options = PiRpcOptions {
                    cwd: Some(self.cwd.clone()),
                    extra_args: vec!["--tools".into(), "read,bash,powershell,grep,find,ls".into()],
                    ..Default::default()
                };
                PiRpcClient::spawn(&PiBinary::Pi, &options).ok()
            } else {
                spawn_agent_cwd(PiBinary::Pi, Some(self.cwd.clone()))
            };
            if let Some(client) = client {
                let fields = format!(
                    "\"sessionPath\":{}",
                    crate::lib::builtin_extensions::json_string(path)
                );
                let _ = client.send_command("switch_session", &fields);
                let (rows, _) = crate::lib::pi_rpc_events::rows_from_session_file_tail(path, 200);
                self.tab_agents.push(TabAgent {
                    path: path.to_string(),
                    client,
                    conversation: ConversationState { rows, ..Default::default() },
                    input: String::new(),
                    unread: false,
                });
            }
        }
    }

    pub fn persist_agent_tabs(&mut self) {
        let tabs: Vec<&str> = self.file_tabs.iter()
            .filter_map(|t| t.strip_prefix("agent:")).collect();
        let dir = crate::agent_dir();
        let _ = std::fs::write(format!("{dir}/pi-cpui-agent-tabs.txt"), tabs.join("\n"));
    }

    pub fn restore_agent_tabs(&mut self) {
        let dir = crate::agent_dir();
        if let Ok(text) = std::fs::read_to_string(format!("{dir}/pi-cpui-agent-tabs.txt")) {
            for path in text.lines().filter(|l| !l.trim().is_empty()) {
                if std::path::Path::new(path).exists() {
                    self.open_agent_tab(path);
                }
            }
            if !self.tab_agents.is_empty() {
                self.right_panel_open = true;
            }
        }
    }

    pub fn tab_agent_send(&mut self, path: &str) {
        if let Some(tab) = self.tab_agents.iter_mut().find(|t| t.path == path) {
            let text = tab.input.trim().to_owned();
            if text.is_empty() { return }
            tab.input.clear();
            crate::lib::pi_rpc_events::rename_side_on_first_message(path, &text);
            let command = if tab.conversation.agent_running { "follow_up" } else { "prompt" };
            let fields = message_fields(&text);
            let _ = tab.client.send_command(command, &fields);
        }
    }

    pub fn tab_agent_stop(&mut self, path: &str) {
        if let Some(tab) = self.tab_agents.iter().find(|t| t.path == path) {
            let _ = tab.client.send_command("abort", "");
        }
    }

    pub fn toggle_agent_tab(&mut self, path: &str) {
        let id = format!("agent:{path}");
        if self.file_tabs.contains(&id) {
            self.close_file_tab(&id);
        } else {
            self.open_agent_tab(path);
        }
    }

    /// AppShell handleCloseFileTab (file kind): drop the tab, the
    /// neighbour becomes active, last tab closes the panel.
    pub fn open_terminal(&mut self) {
        self.term_seq += 1;
        let cwd = self.files_cwd();
        let id = format!("term:{}:{}", self.term_seq, cwd);
        match crate::terminal::Terminal::spawn(id.clone(), cwd, 80, 24) {
            Ok(term) => {
                self.terminals.push(term);
                self.file_tabs.push(id.clone());
                self.active_file_tab = Some(id);
                self.right_panel_open = true;
            }
            Err(e) => {
                self.notice_error = Some(format!("终端启动失败：{e}"));
            }
        }
    }
    pub fn close_file_tab(&mut self, path: &str) {
        // Unsaved-draft confirm (handleCloseFileTab): first close on a
        // dirty editing tab arms the confirm, second close discards.
        if self.file_editing
            && self.active_file_tab.as_deref() == Some(path)
            && std::fs::read_to_string(path).map(|disk| disk != self.file_draft).unwrap_or(false)
            && self.file_close_confirm.as_deref() != Some(path)
        {
            self.file_close_confirm = Some(path.to_string());
            self.file_notice = "有未保存的修改，再点一次关闭将放弃".to_string();
            return;
        }
        self.file_close_confirm = None;
        if let Some(agent_path) = path.strip_prefix("agent:") {
            self.tab_agents.retain(|t| t.path != agent_path);
            self.persist_agent_tabs();
        }
        let Some(index) = self.file_tabs.iter().position(|p| p == path) else { return };
        self.file_tabs.remove(index);
        self.terminals.retain(|t| t.id != path);
        if self.active_file_tab.as_deref() == Some(path) {
            self.file_editing = false;
            self.active_file_tab = self
                .file_tabs
                .get(index)
                .or_else(|| self.file_tabs.last())
                .cloned();
        }
        if self.file_tabs.is_empty() {
            self.right_panel_open = false;
            self.right_panel_expanded = false;
        }
    }


    /// retargetFileTabs: explorer rename moves open tabs (and parked
    /// workspaces + viewer states) to the new path, prefix for folders.
    pub fn retarget_file_tabs(&mut self, old: &str, new: &str) {
        let map = |t: &String| -> String {
            if t == old { new.to_string() }
            else if let Some(rest) = t.strip_prefix(&format!("{old}/")) { format!("{new}/{rest}") }
            else { t.clone() }
        };
        self.file_tabs = self.file_tabs.iter().map(&map).collect();
        if let Some(active) = &self.active_file_tab { self.active_file_tab = Some(map(active)); }
        for (_, tabs, active, _) in &mut self.parked_file_workspaces {
            *tabs = tabs.iter().map(&map).collect();
            if let Some(a) = active { *a = map(a); }
        }
        for (p, _, _) in &mut self.file_viewer_states { *p = map(p); }
    }

    /// dropDeletedFileTabs: explorer delete closes matching tabs.
    pub fn drop_deleted_file_tabs(&mut self, path: &str) {
        let gone: Vec<String> = self.file_tabs.iter()
            .filter(|t| *t == path || t.starts_with(&format!("{path}/")))
            .cloned().collect();
        for tab in gone { self.close_file_tab(&tab); }
        for (_, tabs, active, _) in &mut self.parked_file_workspaces {
            tabs.retain(|t| t != path && !t.starts_with(&format!("{path}/")));
            if active.as_ref().is_some_and(|a| a == path || a.starts_with(&format!("{path}/"))) {
                *active = tabs.last().cloned();
            }
        }
        self.file_viewer_states.retain(|(p, _, _)| p != path && !p.starts_with(&format!("{path}/")));
    }

    /// AppShell changeFileWorkspace: file tabs are parked per project
    /// (cwd); switching project restores that project's tabs/active/open.
    /// Agent and terminal tabs span workspaces and stay.
    pub fn change_file_workspace(&mut self, next_key: &str) {
        if self.file_workspace_key.as_deref() == Some(next_key) {
            return;
        }
        let is_file = |t: &String| !t.starts_with("agent:") && !t.starts_with("term:");
        if let Some(current) = self.file_workspace_key.clone() {
            let tabs: Vec<String> = self.file_tabs.iter().filter(|t| is_file(t)).cloned().collect();
            let active = self.active_file_tab.clone().filter(|t| is_file(t));
            let open = self.right_panel_open && active.is_some();
            self.parked_file_workspaces.retain(|(k, _, _, _)| k != &current);
            self.parked_file_workspaces.push((current, tabs, active, open));
        }
        let parked = self.parked_file_workspaces.iter()
            .position(|(k, _, _, _)| k == next_key)
            .map(|i| self.parked_file_workspaces.remove(i));
        let (tabs, active, open) = match parked {
            Some((_, tabs, active, open)) => (tabs, active, open),
            None => (Vec::new(), None, false),
        };
        let had_key = self.file_workspace_key.is_some();
        self.file_workspace_key = Some(next_key.to_string());
        self.file_tabs.retain(|t| !is_file(t));
        self.file_tabs.extend(tabs);
        let active_spans = self.active_file_tab.as_ref().is_some_and(|t| !is_file(t));
        if !active_spans {
            self.active_file_tab = active;
            if had_key {
                self.right_panel_open = open;
                if !open {
                    self.right_panel_expanded = false;
                }
            }
        }
    }

    /// The files section's directory: the selected session's cwd.
    pub fn files_cwd(&self) -> String {
        if self.cwd == "." {
            std::env::var("PI_CPUI_CWD").unwrap_or_else(|_| "/tmp".to_string())
        } else {
            self.cwd.clone()
        }
    }

    /// File-tree entries of the cwd, pi-web's list order: dirs first,
    /// then files, both alphabetical (localeCompare ~ case-insensitive);
    /// the name-list hidden entries (node_modules, target, .git, ...)
    /// are left out (lib/file-tree-visibility.ts).
    pub fn file_entries(&self) -> Vec<(String, bool)> {
        const HIDDEN: [&str; 13] = [
            "node_modules", ".git", ".next", "dist", "build", "__pycache__",
            ".turbo", ".cache", "coverage", ".pytest_cache", ".mypy_cache",
            "target", "vendor",
        ];
        let cwd = self.files_cwd();
        // Memoized by cwd mtime (Winc pattern): called every frame.
        {
            use std::sync::Mutex;
            static CACHE: Mutex<Option<(String, std::time::SystemTime, Vec<(String, bool)>)>> = Mutex::new(None);
            if let Ok(mtime) = std::fs::metadata(&cwd).and_then(|m| m.modified()) {
                if let Some((c, t, v)) = CACHE.lock().unwrap().as_ref() {
                    if *c == cwd && *t == mtime { return v.clone(); }
                }
                let out = Self::file_entries_uncached(&cwd);
                *CACHE.lock().unwrap() = Some((cwd, mtime, out.clone()));
                return out;
            }
        }
        Self::file_entries_uncached(&cwd)
    }

    fn file_entries_uncached(cwd: &str) -> Vec<(String, bool)> {
        const HIDDEN: [&str; 13] = [
            "node_modules", ".git", ".next", "dist", "build", "__pycache__",
            ".turbo", ".cache", "coverage", ".pytest_cache", ".mypy_cache",
            "target", "vendor",
        ];
        let Ok(entries) = std::fs::read_dir(cwd) else { return Vec::new() };
        let mut out: Vec<(String, bool)> = entries
            .flatten()
            .filter_map(|e| {
                let name = e.file_name().to_string_lossy().into_owned();
                if HIDDEN.contains(&name.as_str()) || name == ".DS_Store" || name.ends_with(".pyc") {
                    return None;
                }
                Some((name, e.path().is_dir()))
            })
            .collect();
        out.sort_by(|a, b| {
            b.1.cmp(&a.1).then_with(|| a.0.to_lowercase().cmp(&b.0.to_lowercase()))
        });
        out
    }

    /// Lines for the sidebar bottom panel, from real state/files.
    pub fn sidebar_panel_lines(&self) -> Vec<String> {
        match self.sidebar_panel {
            Some("文件") => {
                // Resident file tree of the session cwd (pi-web sidebar).
                let cwd = if self.cwd == "." {
                    std::env::var("PI_CPUI_CWD").unwrap_or_else(|_| "/tmp".to_string())
                } else {
                    self.cwd.clone()
                };
                let mut lines = vec![cwd.clone()];
                if let Ok(entries) = std::fs::read_dir(&cwd) {
                    let mut names: Vec<String> = entries
                        .flatten()
                        .map(|e| {
                            let name = e.file_name().to_string_lossy().into_owned();
                            if e.path().is_dir() { format!("› {name}") } else { name }
                        })
                        .collect();
                    names.sort();
                    lines.extend(names.into_iter().take(14));
                }
                lines
            }
            Some("模型") => {
                if self.models.is_empty() {
                    vec!["（模型列表加载中…）".to_string()]
                } else {
                    self.models
                        .iter()
                        .map(|(provider, id)| format!("{provider}/{id}"))
                        .collect()
                }
            }
            Some("技能") => {
                if self.commands.is_empty() {
                    vec!["（命令列表加载中…）".to_string()]
                } else {
                    self.commands.iter().take(20).cloned().collect()
                }
            }
            Some("设置") => {
                let agent = crate::agent_dir();
                let path = format!("{agent}/settings.json");
                match std::fs::read_to_string(&path) {
                    Ok(text) => text.lines().take(12).map(str::to_string).collect(),
                    Err(error) => vec![format!("settings.json: {error}")],
                }
            }
            _ => Vec::new(),
        }
    }
}


fn project_names_std() -> std::collections::HashMap<String, String> {
    let agent = crate::agent_dir();
    let path = format!("{agent}/pi-web-session-state.json");
    let Ok(text) = std::fs::read_to_string(path) else { return Default::default() };
    let Ok(root) = crate::lib::global_settings_file::parse_json_value(&text) else { return Default::default() };
    let mut out = std::collections::HashMap::new();
    if let crate::lib::codemode_settings::SettingsValue::Object(map) = &root {
        if let Some(crate::lib::codemode_settings::SettingsValue::Object(names)) = map.get("projectNames") {
            for (k, v) in names {
                if let crate::lib::codemode_settings::SettingsValue::String(name) = v {
                    out.insert(k.clone(), name.clone());
                }
            }
        }
    }
    out
}

impl Shell {
    /// Archive a session into pi-web's state file (archivedAt entry),
    /// keyed by the session file path pi-web uses.
    pub fn pin_session(&mut self, session_path: &str) {
        let session_id = session_path.rsplit('/').next().unwrap_or(session_path)
            .trim_end_matches(".jsonl").rsplit('_').next().unwrap_or(session_path).to_string();
        if self.pinned_ids.remove(&session_id) {
            self.pinned_at.remove(&session_id);
            self.unmark_session(&session_id, "pinnedAt");
        } else {
            // nextFamily "set pinned": pin and archive exclude each other, so
            // pinning an archived family restores it.
            if self.archived_ids.remove(&session_id).is_some() {
                self.unmark_session(&session_id, "archivedAt");
                self.archived_count = self.archived_count.saturating_sub(1);
            }
            self.mark_session(session_path, "pinnedAt");
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis() as f64).unwrap_or(0.0);
            self.pinned_at.insert(session_id.clone(), now);
            self.pinned_ids.insert(session_id);
        }
    }

    fn unmark_session(&mut self, session_id: &str, mark_key: &str) {
        let agent = crate::agent_dir();
        let path = format!("{agent}/pi-web-session-state.json");
        let Ok(text) = std::fs::read_to_string(&path) else { return };
        let Ok(crate::lib::codemode_settings::SettingsValue::Object(mut root)) =
            crate::lib::global_settings_file::parse_json_value(&text) else { return };
        if let Some(crate::lib::codemode_settings::SettingsValue::Object(sessions)) = root.get_mut("sessions") {
            let mut drop_entry = false;
            if let Some(crate::lib::codemode_settings::SettingsValue::Object(entry)) = sessions.get_mut(session_id) {
                entry.remove(mark_key);
                drop_entry = entry.is_empty();
            }
            if drop_entry {
                sessions.remove(session_id);
            }
        }
        let _ = std::fs::write(&path, settings_value_json(&crate::lib::codemode_settings::SettingsValue::Object(root)));
    }
    pub fn archive_session(&mut self, session_path: &str) {
        // nextFamily "set archived": archival refreshes archivedAt and clears
        // pinnedAt (pin and archive exclude each other).
        let session_id = session_path.rsplit('/').next().unwrap_or(session_path)
            .trim_end_matches(".jsonl").rsplit('_').next().unwrap_or(session_path).to_string();
        self.mark_session(session_path, "archivedAt");
        if self.pinned_ids.remove(&session_id) {
            self.pinned_at.remove(&session_id);
            self.unmark_session(&session_id, "pinnedAt");
        }
        if self.archived_ids.contains_key(&session_id) {
            // count already accounted by mark_session's insert path; keep the
            // numeric field in step with the map.
        }
    }
    pub fn save_project_state(&self) {
        let agent = crate::agent_dir();
        let path = format!("{agent}/pi-web-session-state.json");
        let mut root = std::fs::read_to_string(&path).ok()
            .and_then(|t| crate::lib::global_settings_file::parse_json_value(&t).ok())
            .unwrap_or(crate::lib::codemode_settings::SettingsValue::Object(Default::default()));
        if let crate::lib::codemode_settings::SettingsValue::Object(map) = &mut root {
            map.insert("projectOrder".into(), crate::lib::codemode_settings::SettingsValue::Array(
                self.project_order.iter().map(|s| crate::lib::codemode_settings::SettingsValue::String(s.clone())).collect()));
            map.insert("projectNames".into(), crate::lib::codemode_settings::SettingsValue::Object(
                self.project_names.iter().map(|(k, v)| (k.clone(), crate::lib::codemode_settings::SettingsValue::String(v.clone()))).collect()));
        }
        let _ = std::fs::write(&path, settings_value_json(&root));
    }
    /// pin-project toggle: projects[key].pinnedAt in the shared state
    /// file (session-tree pinned band), not just projectOrder front.
    pub fn pin_project(&mut self, cwd: &str) {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as f64).unwrap_or(0.0);
        if self.project_pinned_at.remove(cwd).is_none() {
            self.project_pinned_at.insert(cwd.to_string(), now);
        }
        let agent = crate::agent_dir();
        let path = format!("{agent}/pi-web-session-state.json");
        let text = std::fs::read_to_string(&path).unwrap_or_else(|_| "{}".to_string());
        if let Ok(crate::lib::codemode_settings::SettingsValue::Object(mut root)) =
            crate::lib::global_settings_file::parse_json_value(&text)
        {
            let projects = root.entry("projects".to_string())
                .or_insert_with(|| crate::lib::codemode_settings::SettingsValue::Object(Default::default()));
            if let crate::lib::codemode_settings::SettingsValue::Object(projects) = projects {
                match self.project_pinned_at.get(cwd) {
                    Some(at) => {
                        let entry = projects.entry(cwd.to_string())
                            .or_insert_with(|| crate::lib::codemode_settings::SettingsValue::Object(Default::default()));
                        if let crate::lib::codemode_settings::SettingsValue::Object(entry) = entry {
                            entry.insert("pinnedAt".into(),
                                crate::lib::codemode_settings::SettingsValue::Number(*at));
                            entry.entry("root".to_string()).or_insert_with(||
                                crate::lib::codemode_settings::SettingsValue::String(cwd.to_string()));
                        }
                    }
                    None => { projects.remove(cwd); }
                }
            }
            let _ = std::fs::write(&path,
                settings_value_json(&crate::lib::codemode_settings::SettingsValue::Object(root)));
        }
    }
    pub fn move_project(&mut self, cwd: &str, delta: i32, all_cwds: &[String]) {
        if self.project_order.is_empty() { self.project_order = all_cwds.to_vec(); }
        if let Some(i) = self.project_order.iter().position(|k| k == cwd) {
            let j = (i as i32 + delta).clamp(0, self.project_order.len() as i32 - 1) as usize;
            self.project_order.swap(i, j);
            self.save_project_state();
        }
    }
    pub fn unarchive_session(&mut self, session_path: &str) {
        // nextFamily "set archived false": delete archivedAt only; an entry
        // left empty is removed. Any pinnedAt that shared the entry stays.
        let session_id = session_path.rsplit('/').next().unwrap_or(session_path)
            .trim_end_matches(".jsonl").rsplit('_').next().unwrap_or(session_path).to_string();
        if !self.archived_ids.remove(&session_id).is_some() {
            return;
        }
        self.unmark_session(&session_id, "archivedAt");
        self.archived_count = self.archived_count.saturating_sub(1);
    }
    fn mark_session(&mut self, session_path: &str, mark_key: &str) {
        // Read-modify-write pi-web's own state file, preserving every
        // top-level key (projects/projectOrder/readAt/revision) so the
        // two clients stay interoperable on the user's real data.
        let agent = crate::agent_dir();
        let path = format!("{agent}/pi-web-session-state.json");
        let text = std::fs::read_to_string(&path).unwrap_or_else(|_| "{}".to_string());
        let Ok(crate::lib::codemode_settings::SettingsValue::Object(mut root)) =
            crate::lib::global_settings_file::parse_json_value(&text)
        else {
            return;
        };
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_millis() as f64)
            .unwrap_or(0.0);
        let session_id = session_path
            .rsplit('/')
            .next()
            .unwrap_or(session_path)
            .trim_end_matches(".jsonl")
            .rsplit('_')
            .next()
            .unwrap_or(session_path)
            .to_string();
        let sessions = root
            .entry("sessions".to_string())
            .or_insert_with(|| crate::lib::codemode_settings::SettingsValue::Object(Default::default()));
        if let crate::lib::codemode_settings::SettingsValue::Object(sessions) = sessions {
            let entry = sessions
                .entry(session_id.clone())
                .or_insert_with(|| crate::lib::codemode_settings::SettingsValue::Object(Default::default()));
            if let crate::lib::codemode_settings::SettingsValue::Object(entry) = entry {
                entry.insert(
                    mark_key.to_string(),
                    crate::lib::codemode_settings::SettingsValue::Number(now),
                );
            }
        }
        let out = settings_value_json(&crate::lib::codemode_settings::SettingsValue::Object(root));
        if std::fs::write(&path, out).is_ok() && mark_key == "archivedAt" {
            self.archived_ids.insert(session_id, now);
        }
    }
}

fn settings_value_json(value: &crate::lib::codemode_settings::SettingsValue) -> String {
    use crate::lib::codemode_settings::SettingsValue;
    match value {
        SettingsValue::Undefined | SettingsValue::Null => "null".to_string(),
        SettingsValue::Bool(b) => b.to_string(),
        SettingsValue::Number(n) => n.to_string(),
        SettingsValue::String(t) => crate::lib::builtin_extensions::json_string(t),
        SettingsValue::Array(items) => format!(
            "[{}]",
            items.iter().map(settings_value_json).collect::<Vec<_>>().join(",")
        ),
        SettingsValue::Object(map) => format!(
            "{{{}}}",
            map.iter()
                .map(|(key, value)| format!(
                    "{}:{}",
                    crate::lib::builtin_extensions::json_string(key),
                    settings_value_json(value)
                ))
                .collect::<Vec<_>>()
                .join(",")
        ),
    }
}


/// ChatInput compactResultText: "已压缩 X -> Y tokens (节省 Z)", 6s banner.
pub fn compact_result_text(before: f64, after: f64) -> String {
    let fmt = |n: f64| if n >= 1000.0 { format!("{:.1}k", n / 1000.0) } else { format!("{}", n as i64) };
    format!("已压缩 {} -> {} tokens (节省 {})", fmt(before), fmt(after), fmt((before - after).max(0.0)))
}


/// Split a file link's line target off its path.
pub fn split_file_link_target(path: &str) -> (String, Option<(usize, usize)>) {
    if let Some((base, frag)) = path.rsplit_once('#') {
        let frag = frag.trim_start_matches(['L', 'l']);
        let mut parts = frag.splitn(2, '-');
        if let Some(start) = parts.next().and_then(|v| v.parse::<usize>().ok()) {
            if start >= 1 {
                let end = parts.next()
                    .map(|v| v.trim_start_matches(['L', 'l']))
                    .and_then(|v| v.parse::<usize>().ok())
                    .filter(|e| *e > start)
                    .unwrap_or(start);
                return (base.to_string(), Some((start, end)));
            }
        }
    }
    // :42 / :42:7 / :10-20 at the end (but not a Windows drive).
    if let Some(idx) = path.rfind(':') {
        if idx > 1 {
            let tail = &path[idx + 1..];
            let (start_s, rest) = match tail.find([':', '-']) {
                Some(i) => (&tail[..i], Some(&tail[i..])),
                None => (tail, None),
            };
            if let Ok(start) = start_s.parse::<usize>() {
                if start >= 1 {
                    let end = rest
                        .and_then(|r| r.strip_prefix('-'))
                        .and_then(|v| v.parse::<usize>().ok())
                        .filter(|e| *e > start)
                        .unwrap_or(start);
                    return (path[..idx].to_string(), Some((start, end)));
                }
            }
        }
    }
    (path.to_string(), None)
}

#[cfg(test)]
mod starter_dir_tests {
    use super::ensure_starter_dir;

    #[test]
    fn starter_dir_writes_files_only_when_new() {
        let root = std::env::temp_dir().join(format!("pi-cpui-starter-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let home = root.to_string_lossy().to_string();
        let dir = ensure_starter_dir(&home);
        assert_eq!(dir, format!("{home}/pi-cwd/starter"));
        for name in ["AGENTS.md", "sales.csv", "notes.md"] {
            assert!(std::path::Path::new(&format!("{dir}/{name}")).exists(), "{name}");
        }
        // Existing folder: edits are the user's and must stay untouched.
        std::fs::write(format!("{dir}/notes.md"), "mine").unwrap();
        let again = ensure_starter_dir(&home);
        assert_eq!(again, dir);
        assert_eq!(std::fs::read_to_string(format!("{dir}/notes.md")).unwrap(), "mine");
        let _ = std::fs::remove_dir_all(&root);
    }
}

#[cfg(test)]
mod turn_count_tests {
    use super::count_file_user_turns;

    #[test]
    fn count_file_user_turns_incremental() {
        let p = std::env::temp_dir().join(format!("pi-cpui-turns-{}.jsonl", std::process::id()));
        std::fs::write(&p, "{\"type\":\"message\",\"message\":{\"role\":\"user\"}}\n").unwrap();
        let s = p.to_string_lossy().to_string();
        assert_eq!(count_file_user_turns(&s), 1);
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new().append(true).open(&p).unwrap();
        // A half-written line (no newline yet) is not counted until complete.
        f.write_all(b"{\"type\":\"message\",\"message\":{\"role\":\"user\"}}").unwrap();
        assert_eq!(count_file_user_turns(&s), 1);
        f.write_all(b"\n").unwrap();
        assert_eq!(count_file_user_turns(&s), 2);
        let _ = std::fs::remove_file(&p);
    }
}
