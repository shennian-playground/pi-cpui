//! Translated from pi-web components/SettingsUi.tsx (shared controls core).
//!
//! The controls every settings section is built from: the split view, sidebar
//! rows, group switches, scope switches, add panes, notices, footers, buttons
//! and switches.

/// The module's name, mirroring the component it comes from.
pub const SETTINGS_UI_MODULE: &str = "components/SettingsUi.tsx";

/// The shell's class names.
pub const CONFIG_SPLIT_VIEW_CLASS: &str = "config-split-view";
pub const CONFIG_SIDEBAR_CLASS: &str = "config-sidebar";
pub const CONFIG_SIDEBAR_LIST_CLASS: &str = "config-sidebar-list";
pub const CONFIG_SIDEBAR_ITEM_CLASS: &str = "config-sidebar-item";
pub const CONFIG_SIDEBAR_TEXT_CLASS: &str = "config-sidebar-text";
pub const CONFIG_SIDEBAR_GROUP_SWITCH_CLASS: &str = "config-sidebar-group-switch";
pub const CONFIG_SIDEBAR_GROUP_COUNT_CLASS: &str = "config-sidebar-group-count";
pub const CONFIG_SIDEBAR_GROUP_STATUS_CLASS: &str = "config-sidebar-group-status";
pub const CONFIG_SIDEBAR_GROUP_NOTE_CLASS: &str = "config-sidebar-group-note";
pub const CONFIG_SIDEBAR_GROUP_ERROR_CLASS: &str = "config-sidebar-group-error";
pub const CONFIG_DETAIL_CLASS: &str = "config-detail";
pub const CONFIG_DETAIL_STACK_CLASS: &str = "config-detail-stack";
pub const CONFIG_DETAIL_HEADER_CLASS: &str = "config-detail-header";
pub const CONFIG_DETAIL_HEADER_INFO_CLASS: &str = "config-detail-header-info";
pub const CONFIG_DETAIL_ACTIONS_CLASS: &str = "config-detail-actions";
pub const CONFIG_DETAIL_TITLE_CLASS: &str = "config-detail-title";
pub const CONFIG_SECTION_TITLE_CLASS: &str = "config-section-title";
pub const CONFIG_FIELD_CLASS: &str = "config-field";
pub const CONFIG_DETAIL_GRID_CLASS: &str = "config-detail-grid";
pub const CONFIG_DETAIL_GRID_ROW_CLASS: &str = "config-detail-grid-row";
pub const CONFIG_EMPTY_STATE_CLASS: &str = "config-empty-state";
pub const CONFIG_NOTICE_CLASS: &str = "config-notice";
pub const CONFIG_NOTICE_ACTION_CLASS: &str = "config-notice has-action";
pub const CONFIG_NOTICE_TEXT_CLASS: &str = "config-notice-text";
pub const CONFIG_FOOTER_CLASS: &str = "config-footer";
pub const CONFIG_FOOTER_STATUS_CLASS: &str = "config-footer-status";
pub const CONFIG_FOOTER_ACTIONS_CLASS: &str = "config-footer-actions";
pub const CONFIG_FOOTER_SUMMARY_CLASS: &str = "config-footer-status-summary";
pub const CONFIG_FOOTER_DETAILS_CLASS: &str = "config-footer-status-details";
pub const CONFIG_FOOTER_LIST_CLASS: &str = "config-footer-status-list";
pub const CONFIG_LIST_ACTION_CLASS: &str = "config-list-action";
pub const CONFIG_LIST_ACTION_BUTTON_CLASS: &str = "config-list-action-button";
pub const CONFIG_STATUS_DOT_CLASS: &str = "config-status-dot";
pub const CONFIG_SCOPE_TAG_CLASS: &str = "config-scope-tag";
pub const CONFIG_SCOPE_TAG_PROJECT_CLASS: &str = "config-scope-tag is-project";
pub const CONFIG_SCOPE_SWITCH_FIELD_CLASS: &str = "config-scope-switch-field";
pub const CONFIG_SCOPE_SWITCH_ROW_CLASS: &str = "config-scope-switch-row";
pub const CONFIG_SCOPE_SWITCH_CLASS: &str = "config-scope-switch";
pub const CONFIG_SCOPE_SWITCH_OPTION_CLASS: &str = "config-scope-switch-option";
pub const CONFIG_SCOPE_SWITCH_REASON_CLASS: &str = "config-scope-switch-reason";
pub const CONFIG_SAVE_TARGET_CLASS: &str = "config-save-target";
pub const CONFIG_SAVE_TARGET_PATH_CLASS: &str = "config-save-target-path";
pub const CONFIG_ADD_SOURCE_HEADING_CLASS: &str = "config-add-source-heading";
pub const CONFIG_ADD_SOURCE_PANEL_CLASS: &str = "config-add-source-panel";
pub const CONFIG_SWITCH_CLASS: &str = "config-switch";
pub const CONFIG_SWITCH_KNOB_CLASS: &str = "config-switch-knob";
pub const CONFIG_BUTTON_CLASS: &str = "config-button";

/// A button's variant and size.
pub const CONFIG_BUTTON_VARIANTS: [&str; 3] = ["primary", "secondary", "danger"];
pub const CONFIG_BUTTON_SIZES: [&str; 2] = ["default", "small"];

/// The classes a button joins: `config-button`, the variant, the size, and the
/// caller's own class, empty parts dropped.
pub fn config_button_class(variant: &str, size: &str, class_name: Option<&str>) -> String {
    let variant_class = format!("config-button-{}", variant);
    let size_class = format!("config-button-{}", size);
    [
        Some(CONFIG_BUTTON_CLASS),
        Some(variant_class.as_str()),
        Some(size_class.as_str()),
        class_name,
    ]
    .into_iter()
    .flatten()
    .filter(|part| !part.is_empty())
    .collect::<Vec<&str>>()
    .join(" ")
}

/// A switch's state: `inactive = disabled || loading`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfigSwitchState {
    pub checked: bool,
    pub inactive: bool,
}

pub fn config_switch_state(checked: bool, disabled: bool, loading: bool) -> ConfigSwitchState {
    ConfigSwitchState {
        checked,
        inactive: disabled || loading,
    }
}

/// `aria-busy={loading || undefined}`.
pub fn config_switch_busy(loading: bool) -> Option<bool> {
    if loading {
        Some(true)
    } else {
        None
    }
}

/// The switch's class: `config-switch`, plus `is-small` and `is-loading`.
pub fn config_switch_class(size_small: bool, loading: bool) -> String {
    let mut class = CONFIG_SWITCH_CLASS.to_string();
    if size_small {
        class.push_str(" is-small");
    }
    if loading {
        class.push_str(" is-loading");
    }
    class
}

/// `onClick={() => onChange(!checked)}` — a switch is toggled, not set.
pub fn config_switch_toggled(checked: bool) -> bool {
    !checked
}

/// The group switch reads on only while every row is: a partial group reads as
/// off beside its count and one click completes it; `checked` replaces that rule
/// for a group holding rows no switch can turn on.
pub fn group_switch_checked(
    enabled: u32,
    total: u32,
    checked_override: Option<bool>,
) -> bool {
    match checked_override {
        Some(checked) => checked,
        None => total > 0 && enabled == total,
    }
}

/// The group's count: `${enabled}/${total}`.
pub fn group_switch_count(enabled: u32, total: u32) -> String {
    format!("{}/{}", enabled, total)
}

/// What the last group switch left undone, under that group's heading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupStatus {
    pub note: Option<String>,
    pub error: Option<String>,
}

/// `if (!error && !note) return null` — an empty status renders nothing.
pub fn group_status_shown(status: &GroupStatus) -> bool {
    status.note.is_some() || status.error.is_some()
}

/// The scope tag is tinted for a project scope.
pub fn scope_tag_class(scope: &str) -> &'static str {
    if scope == "project" {
        CONFIG_SCOPE_TAG_PROJECT_CLASS
    } else {
        CONFIG_SCOPE_TAG_CLASS
    }
}

/// Why an option is unavailable: `disabledReason && options.some(o =>
/// o.disabled) ? disabledReason : null` — the text sits under the whole row,
/// never only in a tooltip a touch screen cannot show.
pub fn scope_switch_reason(
    disabled_reason: Option<&str>,
    any_option_disabled: bool,
) -> Option<String> {
    match disabled_reason {
        Some(reason) if !reason.is_empty() && any_option_disabled => Some(reason.to_string()),
        _ => None,
    }
}

/// The scope switch's class.
pub fn scope_switch_class(size_small: bool) -> String {
    if size_small {
        format!("{} is-small", CONFIG_SCOPE_SWITCH_CLASS)
    } else {
        CONFIG_SCOPE_SWITCH_CLASS.to_string()
    }
}

/// `aria-pressed={option.value === value}`.
pub fn scope_option_pressed(option_value: &str, value: &str) -> bool {
    option_value == value
}

/// A disabled option does not change the scope.
pub fn scope_option_selects(disabled: bool) -> bool {
    !disabled
}

/// A path that may wrap between folders: a break opportunity after each
/// separator, so a narrow pane breaks `~/.pi/agent/agents/` before the file name
/// instead of inside it. A split, not a lookbehind, which Safari 16.2 cannot
/// parse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathPart {
    Text(String),
    /// A separator followed by a break opportunity.
    Separator(String),
}

pub fn path_with_breaks(path: &str) -> Vec<PathPart> {
    let mut parts = Vec::new();
    let mut current = String::new();
    for ch in path.chars() {
        if ch == '/' || ch == '\\' {
            if !current.is_empty() {
                parts.push(PathPart::Text(std::mem::take(&mut current)));
            }
            parts.push(PathPart::Separator(ch.to_string()));
        } else {
            current.push(ch);
        }
    }
    if !current.is_empty() {
        parts.push(PathPart::Text(current));
    }
    parts
}

/// Whether a key in a multiline add box submits it: Cmd/Ctrl+Enter, never a
/// plain Enter (a line break) and never while an input method composes, whose
/// Enter picks a candidate.
pub fn add_source_key_submits(
    key: &str,
    meta_key: bool,
    ctrl_key: bool,
    is_composing: bool,
    key_code: Option<u32>,
) -> bool {
    if key != "Enter" || !(meta_key || ctrl_key) {
        return false;
    }
    // Safari reports a composing Enter as keyCode 229 without isComposing.
    !is_composing && key_code != Some(229)
}

/// The add pane's catalog link parts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddSourceCatalog {
    pub href: String,
    pub label: String,
}

/// The trust notice's button appears only when the caller can act on it, so the
/// panel never offers a button that does nothing.
pub fn trust_notice_action_shown(has_on_trust: bool, has_label: bool) -> bool {
    has_on_trust && has_label
}

/// The notice's class: `config-notice has-action` with an action, `config-notice`
/// without.
pub fn notice_class(has_action: bool) -> &'static str {
    if has_action {
        CONFIG_NOTICE_ACTION_CLASS
    } else {
        CONFIG_NOTICE_CLASS
    }
}

/// The footer summary's class: `config-footer-status-summary`, plus `is-${tone}`
/// for a warning or an error.
pub fn footer_summary_class(tone: &str) -> String {
    if tone == "default" {
        CONFIG_FOOTER_SUMMARY_CLASS.to_string()
    } else {
        format!("{} is-{}", CONFIG_FOOTER_SUMMARY_CLASS, tone)
    }
}

/// With details the summary opens a visible list, so diagnostics are readable on
/// a touch screen instead of hiding in a tooltip.
pub fn footer_status_details_shown(detail_count: usize) -> bool {
    detail_count > 0
}

/// A sidebar row's `aria-current`: `active ? "page" : undefined`.
pub fn sidebar_item_current(active: bool) -> Option<&'static str> {
    if active {
        Some("page")
    } else {
        None
    }
}

/// A row's click opens its detail on a phone, unless the handler called
/// `preventDefault()`.
pub fn sidebar_item_opens_detail(default_prevented: bool) -> bool {
    !default_prevented
}

/// The status dot's class: active, inactive, or neither.
pub fn status_dot_class(active: Option<bool>) -> String {
    match active {
        Some(true) => format!("{} is-active", CONFIG_STATUS_DOT_CLASS),
        Some(false) => format!("{} is-inactive", CONFIG_STATUS_DOT_CLASS),
        None => CONFIG_STATUS_DOT_CLASS.to_string(),
    }
}

/// The list's add button's icon.
pub const LIST_ACTION_ICON_PATH: &str = "M12 5v14M5 12h14";
pub const LIST_ACTION_ICON_SIZE: f64 = 13.0;

/// The detail navigation's default: nothing to open, no title to report.
pub fn no_detail_navigation_open() -> bool {
    false
}

/// The detail navigation reports a title only for the active row.
pub fn detail_title_reported(active: bool, has_ref: bool) -> bool {
    active && has_ref
}

// TODO(untranslated): the JSX of every control, `createContext`/
// `useContext`/`useId`/`useRef`, `ConfigDetailNavigationContext`,
// `useConfigDetailNavigation`, `useReportDetailTitle` and the ref forwarding —
// React rendering and hooks are not translated here.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_ui_matches_source() {
        assert_eq!(SETTINGS_UI_MODULE, "components/SettingsUi.tsx");
        assert_eq!(CONFIG_SPLIT_VIEW_CLASS, "config-split-view");
        assert_eq!(CONFIG_BUTTON_VARIANTS.len(), 3);
        assert_eq!(LIST_ACTION_ICON_SIZE, 13.0);
    }
    #[test]
    fn buttons_and_switches() {
        assert_eq!(
            config_button_class("primary", "small", None),
            "config-button config-button-primary config-button-small"
        );
        assert_eq!(
            config_button_class("secondary", "default", Some("x")),
            "config-button config-button-secondary config-button-default x"
        );
        assert_eq!(
            config_button_class("danger", "default", Some("")),
            "config-button config-button-danger config-button-default"
        );
        let state = config_switch_state(true, false, true);
        assert!(state.checked);
        assert!(state.inactive);
        assert!(!config_switch_state(false, false, false).inactive);
        assert_eq!(config_switch_busy(true), Some(true));
        assert_eq!(config_switch_busy(false), None);
        assert_eq!(config_switch_class(false, false), "config-switch");
        assert_eq!(config_switch_class(true, true), "config-switch is-small is-loading");
        assert!(!config_switch_toggled(true));
        assert!(config_switch_toggled(false));
    }
    #[test]
    fn group_switches() {
        assert!(!group_switch_checked(1, 3, None));
        assert!(group_switch_checked(3, 3, None));
        assert!(!group_switch_checked(0, 0, None));
        assert!(group_switch_checked(1, 3, Some(true)));
        assert_eq!(group_switch_count(2, 5), "2/5");
        assert!(!group_status_shown(&GroupStatus {
            note: None,
            error: None
        }));
        assert!(group_status_shown(&GroupStatus {
            note: Some("n".to_string()),
            error: None
        }));
        assert!(group_status_shown(&GroupStatus {
            note: None,
            error: Some("e".to_string())
        }));
    }
    #[test]
    fn scopes() {
        assert_eq!(scope_tag_class("project"), "config-scope-tag is-project");
        assert_eq!(scope_tag_class("global"), "config-scope-tag");
        assert_eq!(
            scope_switch_reason(Some("needs trust"), true),
            Some("needs trust".to_string())
        );
        assert_eq!(scope_switch_reason(Some("needs trust"), false), None);
        assert_eq!(scope_switch_reason(None, true), None);
        assert_eq!(scope_switch_reason(Some(""), true), None);
        assert_eq!(scope_switch_class(true), "config-scope-switch is-small");
        assert_eq!(scope_switch_class(false), "config-scope-switch");
        assert!(scope_option_pressed("a", "a"));
        assert!(!scope_option_pressed("a", "b"));
        assert!(!scope_option_selects(true));
        assert!(scope_option_selects(false));
    }
    #[test]
    fn paths() {
        assert_eq!(
            path_with_breaks("~/.pi/x"),
            vec![
                PathPart::Text("~".to_string()),
                PathPart::Separator("/".to_string()),
                PathPart::Text(".pi".to_string()),
                PathPart::Separator("/".to_string()),
                PathPart::Text("x".to_string()),
            ]
        );
        assert_eq!(
            path_with_breaks("a\\b"),
            vec![
                PathPart::Text("a".to_string()),
                PathPart::Separator("\\".to_string()),
                PathPart::Text("b".to_string()),
            ]
        );
        assert_eq!(path_with_breaks(""), Vec::new());
        assert_eq!(path_with_breaks("/"), vec![PathPart::Separator("/".to_string())]);
    }
    #[test]
    fn add_source_keys() {
        assert!(add_source_key_submits("Enter", true, false, false, Some(13)));
        assert!(add_source_key_submits("Enter", false, true, false, None));
        assert!(!add_source_key_submits("Enter", false, false, false, Some(13)));
        assert!(!add_source_key_submits("Enter", true, false, true, Some(13)));
        // Safari's composing Enter: keyCode 229 without isComposing.
        assert!(!add_source_key_submits("Enter", true, false, false, Some(229)));
        assert!(!add_source_key_submits("a", true, true, false, Some(65)));
    }
    #[test]
    fn notices_and_footers() {
        assert!(trust_notice_action_shown(true, true));
        assert!(!trust_notice_action_shown(true, false));
        assert!(!trust_notice_action_shown(false, true));
        assert_eq!(notice_class(true), "config-notice has-action");
        assert_eq!(notice_class(false), "config-notice");
        assert_eq!(footer_summary_class("default"), "config-footer-status-summary");
        assert_eq!(
            footer_summary_class("warning"),
            "config-footer-status-summary is-warning"
        );
        assert!(footer_status_details_shown(1));
        assert!(!footer_status_details_shown(0));
    }
    #[test]
    fn rows_and_dots() {
        assert_eq!(sidebar_item_current(true), Some("page"));
        assert_eq!(sidebar_item_current(false), None);
        assert!(sidebar_item_opens_detail(false));
        assert!(!sidebar_item_opens_detail(true));
        assert_eq!(status_dot_class(Some(true)), "config-status-dot is-active");
        assert_eq!(status_dot_class(Some(false)), "config-status-dot is-inactive");
        assert_eq!(status_dot_class(None), "config-status-dot");
        assert!(!no_detail_navigation_open());
        assert!(detail_title_reported(true, true));
        assert!(!detail_title_reported(false, true));
        assert_eq!(LIST_ACTION_ICON_PATH, "M12 5v14M5 12h14");
    }
}
