//! Translated from pi-web components/SettingsPanel.tsx (panel core).
//!
//! The Settings dialog: six sections in a tab strip, a phone's level-by-level
//! navigation, the General pane's settings, and the close guard for unsaved
//! drafts.

/// The component's name.
pub const SETTINGS_PANEL_COMPONENT: &str = "SettingsPanel";

/// The dialog's class names.
pub const SETTINGS_BACKDROP_CLASS: &str = "settings-dialog-backdrop motion-open-backdrop";
pub const SETTINGS_SURFACE_CLASS: &str = "settings-dialog-surface motion-open-dialog";
pub const SETTINGS_HEADER_CLASS: &str = "settings-dialog-header";
pub const SETTINGS_TITLE_CLASS: &str = "settings-dialog-title";
pub const SETTINGS_CLOSE_CLASS: &str = "config-close-button settings-dialog-close";
pub const SETTINGS_TABS_CLASS: &str = "settings-section-tabs";
pub const SETTINGS_TAB_CLASS: &str = "settings-section-tab";
pub const SETTINGS_MAIN_CLASS: &str = "settings-dialog-main";
pub const SETTINGS_SECTION_HOST_CLASS: &str = "settings-section-host";
pub const SETTINGS_PHONE_BACK_CLASS: &str = "settings-phone-back";
pub const SETTINGS_PHONE_HOME_CLASS: &str = "settings-phone-home";
pub const SETTINGS_PHONE_HOME_ITEM_CLASS: &str = "settings-phone-home-item";
pub const SETTINGS_PHONE_HOME_LABEL_CLASS: &str = "settings-phone-home-label";
pub const SETTINGS_PHONE_HOME_NOTE_CLASS: &str = "settings-phone-home-note";
pub const SETTINGS_PHONE_HOME_CHEVRON_CLASS: &str = "settings-phone-home-chevron";

/// A settings section.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsSection {
    General,
    Models,
    Skills,
    Agents,
    Plugins,
    Mcp,
}

/// `SETTINGS_SECTION_VALUES`, in source order.
pub const SETTINGS_SECTION_VALUES: [SettingsSection; 6] = [
    SettingsSection::General,
    SettingsSection::Models,
    SettingsSection::Skills,
    SettingsSection::Agents,
    SettingsSection::Plugins,
    SettingsSection::Mcp,
];

impl SettingsSection {
    pub fn as_str(self) -> &'static str {
        match self {
            SettingsSection::General => "general",
            SettingsSection::Models => "models",
            SettingsSection::Skills => "skills",
            SettingsSection::Agents => "agents",
            SettingsSection::Plugins => "plugins",
            SettingsSection::Mcp => "mcp",
        }
    }

    pub fn from_str(value: &str) -> Option<SettingsSection> {
        SETTINGS_SECTION_VALUES
            .iter()
            .copied()
            .find(|section| section.as_str() == value)
    }

    /// The tab's label key.
    pub fn label_key(self) -> &'static str {
        match self {
            SettingsSection::General => "settings.general",
            SettingsSection::Models => "common.models",
            SettingsSection::Skills => "common.skills",
            SettingsSection::Agents => "common.agents",
            SettingsSection::Plugins => "common.plugins",
            SettingsSection::Mcp => "settings.mcp",
        }
    }
}

/// `PROJECT_SECTIONS`: sections that need a project to show anything. Settings ›
/// MCP is not one: it lists the global mcp.json without a project and adds a
/// Project group with one.
pub fn settings_section_requires_project(section: SettingsSection) -> bool {
    matches!(
        section,
        SettingsSection::Skills | SettingsSection::Agents | SettingsSection::Plugins
    )
}

/// A section's tab is disabled while it requires a project and there is none.
pub fn settings_section_disabled(section: SettingsSection, has_cwd: bool) -> bool {
    settings_section_requires_project(section) && !has_cwd
}

/// `if (cwd || !sectionRequiresProject) return;` — a section that needs a
/// project falls back to General when the project goes away.
pub fn settings_fallback_section(has_cwd: bool, section: SettingsSection) -> Option<SettingsSection> {
    if has_cwd || !settings_section_requires_project(section) {
        None
    } else {
        Some(SettingsSection::General)
    }
}

/// A phone shows Settings one level at a time: the sections, a section (its
/// list), a row's detail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhoneLevel {
    Home,
    Section,
    Detail,
}

impl PhoneLevel {
    pub fn as_str(self) -> &'static str {
        match self {
            PhoneLevel::Home => "home",
            PhoneLevel::Section => "section",
            PhoneLevel::Detail => "detail",
        }
    }
}

/// `PHONE_PARENT_LEVEL`: going up from each level.
pub fn phone_parent_level(level: PhoneLevel) -> PhoneLevel {
    match level {
        PhoneLevel::Home => PhoneLevel::Home,
        PhoneLevel::Section => PhoneLevel::Home,
        PhoneLevel::Detail => PhoneLevel::Section,
    }
}

/// `PHONE_LEVEL_DEPTH`: `{ home: 0, section: 1, detail: 2 }`.
pub fn phone_level_depth(level: PhoneLevel) -> u32 {
    match level {
        PhoneLevel::Home => 0,
        PhoneLevel::Section => 1,
        PhoneLevel::Detail => 2,
    }
}

/// The level a phone opens on: the sections when the plain Settings button
/// opened it, else the section.
pub fn phone_initial_level(open_at_home: bool) -> PhoneLevel {
    if open_at_home {
        PhoneLevel::Home
    } else {
        PhoneLevel::Section
    }
}

/// A desktop shows a section, so a window narrowed to a phone's width stays on
/// it instead of falling back to the level the panel opened at.
pub fn phone_level_for(is_phone: bool, level: PhoneLevel) -> PhoneLevel {
    if !is_phone && level != PhoneLevel::Section {
        PhoneLevel::Section
    } else {
        level
    }
}

/// The animation's fixed values.
pub const PHONE_LEVEL_EASING: &str = "cubic-bezier(0.2, 0.8, 0.2, 1)";
pub const PHONE_LEVEL_DURATION_MS: u32 = 280;
pub const PHONE_HEADER_DURATION_MS: u32 = 220;
pub const PHONE_FORWARD_TRANSLATE: &str = "translateX(100%)";
pub const PHONE_FORWARD_SHADOW: &str = "-12px 0 24px rgba(0, 0, 0, 0.12)";
pub const PHONE_BACK_TRANSLATE: &str = "translateX(-30%)";
pub const PHONE_BACK_OPACITY: f64 = 0.4;
pub const PHONE_HEADER_OFFSET: f64 = 16.0;

/// `forward = PHONE_LEVEL_DEPTH[to] > PHONE_LEVEL_DEPTH[from]`.
pub fn phone_level_forward(from: PhoneLevel, to: PhoneLevel) -> bool {
    phone_level_depth(to) > phone_level_depth(from)
}

/// The header's back/title offset: `translateX(${forward ? 16 : -16}px)`.
pub fn phone_header_offset(forward: bool) -> f64 {
    if forward {
        PHONE_HEADER_OFFSET
    } else {
        -PHONE_HEADER_OFFSET
    }
}

/// `popstate` goes up one level, but only over an entry the panel pushed.
pub fn phone_popstate_level(pushed: u64, current: PhoneLevel) -> Option<(u64, PhoneLevel, bool)> {
    if pushed == 0 {
        return None;
    }
    let pushed = pushed - 1;
    Some((pushed, phone_parent_level(current), pushed == 0))
}

/// `enter`: a phone pushes a history entry and sets the level.
pub fn phone_enter(is_phone: bool, pushed: u64, next: PhoneLevel) -> Option<(u64, PhoneLevel, bool)> {
    if !is_phone {
        return None;
    }
    Some((pushed + 1, next, false))
}

/// `goUp`: an entry this panel added pops through `history.back()`, as the
/// system Back does; otherwise the level goes up in place.
pub fn phone_go_up(pushed: u64, current: PhoneLevel) -> PhoneUpAction {
    if pushed > 0 {
        PhoneUpAction::HistoryBack
    } else {
        PhoneUpAction::SetLevel(phone_parent_level(current))
    }
}

/// What `goUp` does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhoneUpAction {
    HistoryBack,
    SetLevel(PhoneLevel),
}

/// Closing Settings drops the entries it added: `history.go(-pushed)`.
pub fn phone_drop_history(pushed: u64) -> Option<i64> {
    if pushed > 0 {
        Some(-(pushed as i64))
    } else {
        None
    }
}

/// The system Back where the history has no level left: out of Settings from the
/// sections, up from a section or a detail.
pub fn phone_back_to_close(level: PhoneLevel) -> PhoneBackAction {
    if level == PhoneLevel::Home {
        PhoneBackAction::Close
    } else {
        PhoneBackAction::Up
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhoneBackAction {
    Close,
    Up,
}

/// The title the header shows: Settings at the home level or on a desktop, the
/// section's label at a section, the detail's row at a detail.
pub fn settings_title(is_phone: bool, level: PhoneLevel, section_label: &str, detail_title: Option<&str>) -> Option<SettingsTitle> {
    if !is_phone || level == PhoneLevel::Home {
        return Some(SettingsTitle::Key("settings.title"));
    }
    match level {
        PhoneLevel::Section => Some(SettingsTitle::Label(section_label.to_string())),
        PhoneLevel::Detail => detail_title.map(|title| SettingsTitle::Label(title.to_string())),
        PhoneLevel::Home => Some(SettingsTitle::Key("settings.title")),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsTitle {
    Key(&'static str),
    Label(String),
}

/// The phone's back button names what it goes back to: the section at a detail,
/// Settings at a section.
pub fn settings_back_name(level: PhoneLevel, section_label: &str) -> Option<SettingsTitle> {
    if level == PhoneLevel::Home {
        return None;
    }
    if level == PhoneLevel::Detail {
        Some(SettingsTitle::Label(section_label.to_string()))
    } else {
        Some(SettingsTitle::Key("settings.title"))
    }
}

/// The detail navigation's guards: a detail opens only from a section, and
/// closes only from a detail.
pub fn settings_open_detail_allowed(level: PhoneLevel) -> bool {
    level == PhoneLevel::Section
}

pub fn settings_close_detail_allowed(level: PhoneLevel) -> bool {
    level == PhoneLevel::Detail
}

/// `hidden={section !== id || phone.level === "home"}`.
pub fn settings_section_hidden(is_current: bool, level: PhoneLevel) -> bool {
    !is_current || level == PhoneLevel::Home
}

/// The phone's home list item describes itself with the project-required note
/// while it is disabled.
pub fn phone_home_described_by(section: SettingsSection, disabled: bool) -> Option<String> {
    if disabled {
        Some(format!("settings-phone-home-{}-note", section.as_str()))
    } else {
        None
    }
}

/// Closing with an unsaved draft asks first.
pub fn settings_close_confirmed(dirty_count: usize, confirmed: bool) -> bool {
    dirty_count == 0 || confirmed
}

/// `aria-current={selected ? "page" : undefined}`.
pub fn settings_tab_current(selected: bool) -> Option<&'static str> {
    if selected {
        Some("page")
    } else {
        None
    }
}

/// A disabled tab's title explains why.
pub fn settings_tab_title(disabled: bool, label: &str) -> SettingsTabTitle {
    if disabled {
        SettingsTabTitle::Key("settings.projectRequired")
    } else {
        SettingsTabTitle::Label(label.to_string())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsTabTitle {
    Key(&'static str),
    Label(String),
}

/// The General pane's queue mode settings: `steeringMode` and `followUpMode`.
pub const QUEUE_MODE_SETTINGS: [(&str, &str); 2] = [
    ("steeringMode", "settings.steeringMode"),
    ("followUpMode", "settings.followUpMode"),
];

/// The two queue modes and their labels.
pub const QUEUE_MODES: [(&str, &str); 2] = [
    ("one-at-a-time", "settings.queueModeOneAtATime"),
    ("all", "settings.queueModeAll"),
];

/// The notification switches.
pub const NOTIFICATION_KIND_SWITCHES: [(&str, &str); 2] = [
    ("turnComplete", "settings.notifyTurnComplete"),
    ("needsInput", "settings.notifyNeedsInput"),
];

/// A queue mode.
pub const QUEUE_MODE_ONE_AT_A_TIME: &str = "one-at-a-time";
pub const QUEUE_MODE_ALL: &str = "all";

/// The General pane's endpoints.
pub const SETTINGS_WEB_AUTH_ENDPOINT: &str = "/api/web-auth";
pub const SETTINGS_TOOLS_ENDPOINT: &str = "/api/tools/settings";
pub const SETTINGS_NOTICES_ENDPOINT: &str = "/api/notices";
pub const SETTINGS_QUEUE_MODES_ENDPOINT: &str = "/api/queue-modes";
pub const SETTINGS_JSON_CONTENT_TYPE: &str = "Content-Type";
pub const SETTINGS_JSON_CONTENT_TYPE_VALUE: &str = "application/json";

/// The General pane's keys.
pub const SETTINGS_KEY_TITLE: &str = "settings.title";
pub const SETTINGS_KEY_PROJECT_REQUIRED: &str = "settings.projectRequired";
pub const SETTINGS_KEY_DISCARD_CHANGES: &str = "settings.discardChanges";
pub const SETTINGS_KEY_BACK_TO: &str = "settings.backTo";
pub const SETTINGS_KEY_CLOSE: &str = "i18n.close";
pub const SETTINGS_KEY_LOGOUT_FAILED: &str = "auth.logoutFailed";
pub const SETTINGS_KEY_PUSH_REGISTERED: &str = "settings.pushRegistered";
pub const SETTINGS_KEY_PUSH_REGISTER_FAILED: &str = "settings.pushRegisterFailed";

/// The login page the logout replaces the location with.
pub const LOGIN_PATH: &str = "/login";

/// The logout: `DELETE /api/web-auth`, then the drafts are cleared (unsent text
/// stays in this browser's storage otherwise) and the location replaced with
/// /login. A failure shows `auth.logoutFailed`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogoutOutcome {
    /// `!response.ok` — throw `HTTP ${status}`.
    HttpError,
    /// Replace the location with /login.
    ReplaceLocation,
}

pub fn logout_outcome(ok: bool) -> LogoutOutcome {
    if ok {
        LogoutOutcome::ReplaceLocation
    } else {
        LogoutOutcome::HttpError
    }
}

/// `HTTP ${status}`.
pub fn logout_http_error(status: u16) -> String {
    format!("HTTP {}", status)
}

/// `fetch("/api/web-auth", { method: "DELETE" })`.
pub fn logout_request() -> (&'static str, &'static str) {
    ("DELETE", SETTINGS_WEB_AUTH_ENDPOINT)
}

/// `data?.enabled === true` — anything else leaves web auth off.
pub fn web_auth_enabled(enabled: Option<bool>) -> bool {
    enabled == Some(true)
}

/// The notices toggle's request: `JSON.stringify({ key, shown })`.
pub fn notice_toggle_body(key: &str, shown: bool) -> String {
    format!("{{\"key\":{},\"shown\":{}}}", json_string(key), shown)
}

/// The queue mode's request: `JSON.stringify({ [key]: mode })`.
pub fn queue_mode_body(key: &str, mode: &str) -> String {
    format!("{{\"{}\":{}}}", key, json_string(mode))
}

/// The tools settings' request for the shell switch: `JSON.stringify({ enabled })`.
pub fn shell_settings_body(enabled: bool) -> String {
    format!("{{\"enabled\":{}}}", enabled)
}

/// The builtin tools the configured preset follows: `enabled ? [...tools, name]
/// : tools.filter(tool => tool !== name)`.
pub fn builtin_tools_toggled(tools: &[String], name: &str, enabled: bool) -> Vec<String> {
    if enabled {
        let mut next = tools.to_vec();
        next.push(name.to_string());
        next
    } else {
        tools
            .iter()
            .filter(|tool| tool.as_str() != name)
            .cloned()
            .collect()
    }
}

fn json_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch if (ch as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", ch as u32)),
            ch => out.push(ch),
        }
    }
    out.push('"');
    out
}

/// The push registration's reasons and statuses.
pub const PUSH_UNSUPPORTED: &str = "unsupported or not permitted";

/// `Notification.permission === "default" ? requestPermission() : permission`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PushPermission {
    Default,
    Granted,
    Denied,
}

pub fn push_permission_from(permission: &str) -> PushPermission {
    match permission {
        "granted" => PushPermission::Granted,
        "denied" => PushPermission::Denied,
        _ => PushPermission::Default,
    }
}

/// The registration needs a granted permission and a subscription.
pub fn push_can_register(permission: PushPermission, subscribed: bool) -> bool {
    permission == PushPermission::Granted && subscribed
}

/// The push status line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PushStatus {
    Ok(String),
    /// `${t("settings.pushRegisterFailed")} ${errorMessage(cause)}`.
    Error(String),
}

/// The failure line: the message, then the cause, separated by a space.
pub fn push_failure_message(cause: &str) -> String {
    format!("{} {}", SETTINGS_KEY_PUSH_REGISTER_FAILED, cause)
}

/// The dialog's parts: the backdrop closes only when the press started on it,
/// and the click ends on it too.
pub fn settings_backdrop_closes(pressed_backdrop: bool, target_is_backdrop: bool) -> bool {
    pressed_backdrop && target_is_backdrop
}

/// `onPointerDown`: the press is on the backdrop itself.
pub fn settings_backdrop_pressed(target_is_backdrop: bool) -> bool {
    target_is_backdrop
}

/// The Escape order: the trust dialog, which opens above Settings, takes Escape
/// in the capture phase and stops it, so one Escape closes that dialog and
/// leaves Settings open.
pub fn settings_escape_closes(handled_above: bool) -> bool {
    !handled_above
}

/// The close button's icon and the back/chevron paths.
pub const SETTINGS_CLOSE_GLYPH: &str = "×";
pub const SETTINGS_BACK_ICON_PATH: &str = "m15 18-6-6 6-6";
pub const SETTINGS_CHEVRON_PATH: &str = "m9 18 6-6-6-6";
pub const SETTINGS_BACK_ICON_SIZE: f64 = 20.0;
pub const SETTINGS_CHEVRON_SIZE: f64 = 16.0;

// TODO(untranslated): the JSX tree, `useEffect`/`useLayoutEffect`/`useState`/
// `useCallback`/`useMemo`, the panels it hosts (`ModelsConfig`, `SkillsConfig`,
// `AgentsConfig`, `PluginsConfig`, `McpConfig`, `FontSettings`,
// `HttpProxyForm`), `useBackToClose`/`focusModalPanel`/`listenForPanelEscape`/
// `openStackedDialog` (lib/stacked-dialog, hooks/useBackToClose),
// `useI18n`/`useTheme`/`useChatAppearance`/`useIsMobile`/`useEnterSendMode`/
// `useFilesPlacement`/`useNotificationPreferences`, `sendAgentCommand`
// (lib/agent-client), `clearStoredDrafts` (lib/draft-store),
// `setupPushSubscription` (lib/push-client), `setLastSettingsSection`
// (lib/settings-navigation), `isThinkingExpandedByDefault`/
// `setThinkingExpandedByDefault`, `readJsonOrThrow` (lib/fetch-json) and
// `errorMessage` (lib/errors) — React rendering, DOM effects and those lookups
// are not translated here.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_panel_matches_source() {
        assert_eq!(SETTINGS_PANEL_COMPONENT, "SettingsPanel");
        assert_eq!(SETTINGS_SECTION_VALUES.len(), 6);
        assert_eq!(SETTINGS_SECTION_VALUES[0].as_str(), "general");
        assert_eq!(SETTINGS_SECTION_VALUES[5].as_str(), "mcp");
    }
    #[test]
    fn sections_and_projects() {
        assert_eq!(SettingsSection::from_str("skills"), Some(SettingsSection::Skills));
        assert_eq!(SettingsSection::from_str("nope"), None);
        assert_eq!(SettingsSection::General.label_key(), "settings.general");
        assert_eq!(SettingsSection::Models.label_key(), "common.models");
        assert_eq!(SettingsSection::Mcp.label_key(), "settings.mcp");
        assert!(settings_section_requires_project(SettingsSection::Skills));
        assert!(settings_section_requires_project(SettingsSection::Agents));
        assert!(settings_section_requires_project(SettingsSection::Plugins));
        assert!(!settings_section_requires_project(SettingsSection::Mcp));
        assert!(!settings_section_requires_project(SettingsSection::General));
        assert!(settings_section_disabled(SettingsSection::Skills, false));
        assert!(!settings_section_disabled(SettingsSection::Skills, true));
        assert!(!settings_section_disabled(SettingsSection::Mcp, false));
        assert_eq!(
            settings_fallback_section(false, SettingsSection::Agents),
            Some(SettingsSection::General)
        );
        assert_eq!(settings_fallback_section(true, SettingsSection::Agents), None);
        assert_eq!(settings_fallback_section(false, SettingsSection::Mcp), None);
    }
    #[test]
    fn phone_levels() {
        assert_eq!(phone_parent_level(PhoneLevel::Detail), PhoneLevel::Section);
        assert_eq!(phone_parent_level(PhoneLevel::Section), PhoneLevel::Home);
        assert_eq!(phone_parent_level(PhoneLevel::Home), PhoneLevel::Home);
        assert_eq!(phone_level_depth(PhoneLevel::Home), 0);
        assert_eq!(phone_level_depth(PhoneLevel::Detail), 2);
        assert_eq!(phone_initial_level(true), PhoneLevel::Home);
        assert_eq!(phone_initial_level(false), PhoneLevel::Section);
        assert_eq!(phone_level_for(false, PhoneLevel::Home), PhoneLevel::Section);
        assert_eq!(phone_level_for(true, PhoneLevel::Home), PhoneLevel::Home);
        assert_eq!(phone_level_for(false, PhoneLevel::Section), PhoneLevel::Section);
        assert!(phone_level_forward(PhoneLevel::Home, PhoneLevel::Detail));
        assert!(!phone_level_forward(PhoneLevel::Detail, PhoneLevel::Section));
        assert_eq!(phone_header_offset(true), 16.0);
        assert_eq!(phone_header_offset(false), -16.0);
        assert_eq!(PHONE_LEVEL_DURATION_MS, 280);
        assert_eq!(PHONE_HEADER_DURATION_MS, 220);
        assert_eq!(PHONE_LEVEL_EASING, "cubic-bezier(0.2, 0.8, 0.2, 1)");
        assert_eq!(PHONE_BACK_OPACITY, 0.4);
    }
    #[test]
    fn phone_history() {
        assert_eq!(phone_popstate_level(0, PhoneLevel::Section), None);
        assert_eq!(
            phone_popstate_level(2, PhoneLevel::Detail),
            Some((1, PhoneLevel::Section, false))
        );
        assert_eq!(
            phone_popstate_level(1, PhoneLevel::Section),
            Some((0, PhoneLevel::Home, true))
        );
        assert_eq!(phone_enter(false, 0, PhoneLevel::Section), None);
        assert_eq!(
            phone_enter(true, 0, PhoneLevel::Section),
            Some((1, PhoneLevel::Section, false))
        );
        assert_eq!(phone_go_up(1, PhoneLevel::Detail), PhoneUpAction::HistoryBack);
        assert_eq!(
            phone_go_up(0, PhoneLevel::Detail),
            PhoneUpAction::SetLevel(PhoneLevel::Section)
        );
        assert_eq!(phone_drop_history(0), None);
        assert_eq!(phone_drop_history(2), Some(-2));
        assert_eq!(phone_back_to_close(PhoneLevel::Home), PhoneBackAction::Close);
        assert_eq!(phone_back_to_close(PhoneLevel::Section), PhoneBackAction::Up);
    }
    #[test]
    fn titles_and_tabs() {
        assert_eq!(
            settings_title(false, PhoneLevel::Detail, "Skills", None),
            Some(SettingsTitle::Key("settings.title"))
        );
        assert_eq!(
            settings_title(true, PhoneLevel::Section, "Skills", None),
            Some(SettingsTitle::Label("Skills".to_string()))
        );
        // A detail with no reported row has no title of its own.
        assert_eq!(settings_title(true, PhoneLevel::Detail, "Skills", None), None);
        assert_eq!(
            settings_title(true, PhoneLevel::Detail, "Skills", Some("Models")),
            Some(SettingsTitle::Label("Models".to_string()))
        );
        assert_eq!(settings_back_name(PhoneLevel::Home, "Skills"), None);
        assert_eq!(
            settings_back_name(PhoneLevel::Section, "Skills"),
            Some(SettingsTitle::Key("settings.title"))
        );
        assert_eq!(
            settings_back_name(PhoneLevel::Detail, "Skills"),
            Some(SettingsTitle::Label("Skills".to_string()))
        );
        assert!(settings_open_detail_allowed(PhoneLevel::Section));
        assert!(!settings_open_detail_allowed(PhoneLevel::Detail));
        assert!(settings_close_detail_allowed(PhoneLevel::Detail));
        assert!(!settings_close_detail_allowed(PhoneLevel::Section));
        assert!(settings_section_hidden(false, PhoneLevel::Section));
        assert!(settings_section_hidden(true, PhoneLevel::Home));
        assert!(!settings_section_hidden(true, PhoneLevel::Section));
        assert_eq!(
            phone_home_described_by(SettingsSection::Skills, true),
            Some("settings-phone-home-skills-note".to_string())
        );
        assert_eq!(phone_home_described_by(SettingsSection::Skills, false), None);
        assert!(settings_close_confirmed(0, false));
        assert!(!settings_close_confirmed(1, false));
        assert!(settings_close_confirmed(1, true));
        assert_eq!(settings_tab_current(true), Some("page"));
        assert_eq!(settings_tab_current(false), None);
        assert_eq!(
            settings_tab_title(true, "Skills"),
            SettingsTabTitle::Key("settings.projectRequired")
        );
        assert_eq!(
            settings_tab_title(false, "Skills"),
            SettingsTabTitle::Label("Skills".to_string())
        );
    }
    #[test]
    fn general_pane() {
        assert_eq!(QUEUE_MODE_SETTINGS[0], ("steeringMode", "settings.steeringMode"));
        assert_eq!(QUEUE_MODES[1], ("all", "settings.queueModeAll"));
        assert_eq!(
            NOTIFICATION_KIND_SWITCHES[0],
            ("turnComplete", "settings.notifyTurnComplete")
        );
        assert_eq!(logout_request(), ("DELETE", "/api/web-auth"));
        assert_eq!(logout_outcome(true), LogoutOutcome::ReplaceLocation);
        assert_eq!(logout_outcome(false), LogoutOutcome::HttpError);
        assert_eq!(logout_http_error(401), "HTTP 401");
        assert!(web_auth_enabled(Some(true)));
        assert!(!web_auth_enabled(Some(false)));
        assert!(!web_auth_enabled(None));
        assert_eq!(
            notice_toggle_body("notices.turnComplete", true),
            "{\"key\":\"notices.turnComplete\",\"shown\":true}"
        );
        assert_eq!(
            queue_mode_body("steeringMode", "all"),
            "{\"steeringMode\":\"all\"}"
        );
        assert_eq!(shell_settings_body(false), "{\"enabled\":false}");
        let tools = vec!["read".to_string(), "write".to_string()];
        assert_eq!(
            builtin_tools_toggled(&tools, "bash", true),
            vec!["read".to_string(), "write".to_string(), "bash".to_string()]
        );
        assert_eq!(
            builtin_tools_toggled(&tools, "read", false),
            vec!["write".to_string()]
        );
        assert_eq!(push_permission_from("granted"), PushPermission::Granted);
        assert_eq!(push_permission_from("denied"), PushPermission::Denied);
        assert_eq!(push_permission_from("default"), PushPermission::Default);
        assert!(push_can_register(PushPermission::Granted, true));
        assert!(!push_can_register(PushPermission::Granted, false));
        assert!(!push_can_register(PushPermission::Default, true));
        assert_eq!(
            push_failure_message("unsupported or not permitted"),
            "settings.pushRegisterFailed unsupported or not permitted"
        );
        assert_eq!(LOGIN_PATH, "/login");
    }
    #[test]
    fn dialog_rules() {
        assert!(settings_backdrop_closes(true, true));
        assert!(!settings_backdrop_closes(true, false));
        assert!(!settings_backdrop_closes(false, true));
        assert!(settings_backdrop_pressed(true));
        assert!(settings_escape_closes(false));
        assert!(!settings_escape_closes(true));
        assert_eq!(SETTINGS_CLOSE_GLYPH, "×");
        assert_eq!(SETTINGS_BACK_ICON_SIZE, 20.0);
        assert_eq!(SETTINGS_CHEVRON_SIZE, 16.0);
    }
}
