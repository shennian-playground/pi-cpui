//! Translated from pi-web components/TabBar.tsx (tab bar core).
//!
//! The strip of open file, terminal, agent, side-chat and extension tabs: select,
//! close, reorder by drag, and move between them with the arrow keys.

/// The component's name.
pub const TAB_BAR_COMPONENT: &str = "TabBar";

/// The i18n keys the bar renders.
pub const TAB_KEY_TERMINAL_LABEL: &str = "terminal.tabLabel";
pub const TAB_KEY_SUBAGENT_LABEL: &str = "subagent.tabLabel";
pub const TAB_KEY_SIDE_CHAT_LABEL: &str = "sideChat.tabLabel";
pub const TAB_KEY_TERMINAL_CLOSE: &str = "terminal.close";
pub const TAB_KEY_CLOSE: &str = "i18n.close";

/// A tab's kind; no kind is a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabKind {
    File,
    Terminal,
    Agent,
    Side,
    Extension,
}

/// The tab's accessible name: a terminal, an agent and a side chat name their
/// kind, a file and an extension are their own label.
pub fn tab_aria_label(kind: TabKind, label: &str) -> TabLabel {
    match kind {
        TabKind::Terminal => TabLabel {
            key: TAB_KEY_TERMINAL_LABEL,
            name: Some(label.to_string()),
        },
        TabKind::Agent => TabLabel {
            key: TAB_KEY_SUBAGENT_LABEL,
            name: Some(label.to_string()),
        },
        TabKind::Side => TabLabel {
            key: TAB_KEY_SIDE_CHAT_LABEL,
            name: None,
        },
        TabKind::File | TabKind::Extension => TabLabel {
            key: "",
            name: Some(label.to_string()),
        },
    }
}

/// An i18n key with its optional `{ name }` parameter, or literal text when the
/// key is empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabLabel {
    pub key: &'static str,
    pub name: Option<String>,
}

/// The close button's title key: a terminal closes with `terminal.close`, every
/// other tab with `i18n.close`.
pub fn tab_close_key(kind: TabKind) -> &'static str {
    if kind == TabKind::Terminal {
        TAB_KEY_TERMINAL_CLOSE
    } else {
        TAB_KEY_CLOSE
    }
}

/// The close button's accessible name: `${t(...)} ${tab.label}`.
pub fn tab_close_aria_label(close_label: &str, tab_label: &str) -> String {
    format!("{} {}", close_label, tab_label)
}

/// `tabIndex={isActive || (!activeTabId && tabs[0].id === tab.id) ? 0 : -1}` —
/// exactly one tab is reachable with Tab.
pub fn tab_tab_index(is_active: bool, has_active_tab: bool, is_first: bool) -> i32 {
    if is_active || (!has_active_tab && is_first) {
        0
    } else {
        -1
    }
}

/// What a key on a tab does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabKeyAction {
    /// The key was not for the strip (the event came from a child).
    Ignore,
    /// Enter or Space: select this tab.
    Select,
    /// An arrow, Home or End: select the computed index.
    Move,
}

/// The key's action, plus the index it moves to.
pub fn tab_key_action(key: &str, index: usize, len: usize) -> (TabKeyAction, usize) {
    if key == "Enter" || key == " " {
        return (TabKeyAction::Select, index);
    }
    if key == "Home" {
        return (TabKeyAction::Move, 0);
    }
    if key == "End" {
        return (TabKeyAction::Move, len.saturating_sub(1));
    }
    if key == "ArrowLeft" || key == "ArrowRight" {
        let step: isize = if key == "ArrowRight" { 1 } else { -1 };
        let len = len as isize;
        if len == 0 {
            return (TabKeyAction::Move, 0);
        }
        let next = (index as isize + step + len) % len;
        return (TabKeyAction::Move, next as usize);
    }
    (TabKeyAction::Ignore, index)
}

/// `event.target !== event.currentTarget` — a key typed into the close button is
/// the button's, not the tab's.
pub fn tab_key_owns_event(target_is_tab: bool) -> bool {
    target_is_tab
}

/// Where a drag lands: `clientX >= rect.left + rect.width / 2` drops after the
/// tab, anything else before it.
pub fn tab_drop_after(client_x: f64, rect_left: f64, rect_width: f64) -> bool {
    client_x >= rect_left + rect_width / 2.0
}

/// A drag only counts when it started on another tab.
pub fn tab_drag_targets(dragged: Option<&str>, target: &str) -> bool {
    match dragged {
        Some(dragged) => dragged != target,
        None => false,
    }
}

/// `onDrop` re-reads the drop side from the pointer, then clears the drag.
pub fn tab_drop_reorder(
    dragged: Option<&str>,
    target: &str,
    client_x: f64,
    rect_left: f64,
    rect_width: f64,
) -> Option<(String, String, bool)> {
    if !tab_drag_targets(dragged, target) {
        return None;
    }
    Some((
        dragged?.to_string(),
        target.to_string(),
        tab_drop_after(client_x, rect_left, rect_width),
    ))
}

/// `onDragLeave` keeps the target while the pointer moved onto a child.
pub fn tab_drag_leave_clears(target_inside: bool) -> bool {
    !target_inside
}

/// `onMouseDown` on the middle button does not start a text selection.
pub fn tab_middle_button_prevent_default(button: i32) -> bool {
    button == 1
}

/// `onAuxClick`: the middle button closes, unless the tab is already closing.
pub fn tab_middle_click_closes(button: i32, closing: bool) -> bool {
    button == 1 && !closing
}

/// The drag data's MIME type and effect.
pub const TAB_DRAG_MIME: &str = "text/plain";
pub const TAB_DRAG_EFFECT: &str = "move";
pub const TAB_DROP_EFFECT: &str = "move";

/// The strip's class and role.
pub const TAB_BAR_CLASS: &str = "tabbar-scroll";
pub const TAB_BAR_ROLE: &str = "tablist";

/// The strip's fixed layout: the scrollbar is hidden (globals.css), so the bar
/// keeps `--top-bar-height` rather than having that height taken out of it
/// (#1225).
pub const TAB_BAR_HEIGHT: &str = "var(--top-bar-height)";
pub const TAB_BAR_BACKGROUND: &str = "var(--bg-panel)";
pub const TAB_BAR_OVERFLOW_X: &str = "auto";
pub const TAB_BAR_OVERFLOW_Y: &str = "hidden";

/// A tab's fixed layout.
pub const TAB_GAP: f32 = 6.0;
pub const TAB_PADDING_LEFT: f32 = 12.0;
pub const TAB_PADDING_RIGHT: f32 = 6.0;
pub const TAB_BORDER_RIGHT: &str = "1px solid var(--border)";
pub const TAB_FONT_SIZE: f32 = 12.0;
pub const TAB_MAX_WIDTH: f32 = 180.0;
pub const TAB_MIN_WIDTH: f32 = 80.0;
pub const TAB_ACTIVE_WEIGHT: u32 = 500;
pub const TAB_IDLE_WEIGHT: u32 = 400;
pub const TAB_ICON_SIZE: f32 = 13.0;
pub const TAB_ICON_ACTIVE_OPACITY: f32 = 1.0;
pub const TAB_ICON_IDLE_OPACITY: f32 = 0.7;

/// The drop indicator: `inset ${after ? "-2px" : "2px"} 0 var(--accent)`.
pub fn tab_drop_shadow(after: bool) -> String {
    format!(
        "inset {} 0 var(--accent)",
        if after { "-2px" } else { "2px" }
    )
}

/// The close button's fixed layout.
pub const TAB_CLOSE_SIZE: f32 = 24.0;
pub const TAB_CLOSE_RADIUS: f32 = 4.0;
pub const TAB_CLOSE_ICON_SIZE: f32 = 11.0;
pub const TAB_CLOSE_STROKE_WIDTH: f32 = 1.8;

/// The close button's colours.
pub const TAB_CLOSE_HOVER_BACKGROUND: &str = "var(--bg-hover)";
pub const TAB_CLOSE_IDLE_BACKGROUND: &str = "transparent";
pub const TAB_CLOSE_HOVER_COLOR: &str = "var(--text)";
pub const TAB_CLOSE_IDLE_COLOR: &str = "var(--text-dim)";

/// The icons a terminal, agent, side-chat and extension tab draw instead of a
/// file icon.
pub const TAB_TERMINAL_ICON_POLYLINE: &str = "4 17 10 11 4 5";
pub const TAB_TERMINAL_ICON_LINE: (f32, f32, f32, f32) = (12.0, 19.0, 20.0, 19.0);
pub const TAB_AGENT_ICON_RECT: (f32, f32, f32, f32, f32) = (5.0, 7.0, 14.0, 11.0, 2.0);
pub const TAB_AGENT_ICON_PATH: &str = "M9 11h.01M15 11h.01M9 15h6M12 7V4M10 4h4";
pub const TAB_SIDE_ICON_PATH: &str =
    "M21 12a8 8 0 0 1-8 8H5.5a2 2 0 0 1-1.4-3.4A8 8 0 1 1 21 12z";
pub const TAB_EXTENSION_ICON_PATH: &str =
    "M10 3h4v3a2 2 0 1 0 4 0V3h3v7h-3a2 2 0 1 0 0 4h3v7h-7v-3a2 2 0 1 0-4 0v3H3v-7h3a2 2 0 1 0 0-4H3V3h7z";
pub const TAB_ICON_STROKE_WIDTH: f32 = 2.0;

// TODO(untranslated): the JSX tree, `useHorizontalStrip`
// (hooks/useHorizontalStrip), the drag and drop handlers, `getFileIcon`
// (components/FileIcons) and `useState`/`useRef` — DOM events and React
// rendering are not translated here.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tab_bar_matches_source() {
        assert_eq!(TAB_BAR_COMPONENT, "TabBar");
        assert_eq!(TAB_BAR_CLASS, "tabbar-scroll");
        assert_eq!(TAB_BAR_ROLE, "tablist");
    }
    #[test]
    fn labels() {
        assert_eq!(tab_aria_label(TabKind::Terminal, "zsh").key, "terminal.tabLabel");
        assert_eq!(tab_aria_label(TabKind::Terminal, "zsh").name.as_deref(), Some("zsh"));
        assert_eq!(tab_aria_label(TabKind::Agent, "worker").key, "subagent.tabLabel");
        assert_eq!(tab_aria_label(TabKind::Side, "x"), TabLabel {
            key: "sideChat.tabLabel",
            name: None,
        });
        assert_eq!(tab_aria_label(TabKind::File, "main.rs").key, "");
        assert_eq!(tab_aria_label(TabKind::File, "main.rs").name.as_deref(), Some("main.rs"));
        assert_eq!(tab_aria_label(TabKind::Extension, "x").key, "");
        assert_eq!(tab_close_key(TabKind::Terminal), "terminal.close");
        assert_eq!(tab_close_key(TabKind::File), "i18n.close");
        assert_eq!(tab_close_aria_label("Close", "a.txt"), "Close a.txt");
    }
    #[test]
    fn roving_tab_index() {
        assert_eq!(tab_tab_index(true, true, false), 0);
        assert_eq!(tab_tab_index(false, true, true), -1);
        assert_eq!(tab_tab_index(false, false, true), 0);
        assert_eq!(tab_tab_index(false, false, false), -1);
    }
    #[test]
    fn keys_move_between_tabs() {
        assert_eq!(tab_key_action("Enter", 1, 3), (TabKeyAction::Select, 1));
        assert_eq!(tab_key_action(" ", 1, 3), (TabKeyAction::Select, 1));
        assert_eq!(tab_key_action("Home", 2, 3), (TabKeyAction::Move, 0));
        assert_eq!(tab_key_action("End", 0, 3), (TabKeyAction::Move, 2));
        assert_eq!(tab_key_action("ArrowRight", 2, 3), (TabKeyAction::Move, 0));
        assert_eq!(tab_key_action("ArrowLeft", 0, 3), (TabKeyAction::Move, 2));
        assert_eq!(tab_key_action("a", 1, 3), (TabKeyAction::Ignore, 1));
        assert_eq!(tab_key_action("ArrowRight", 0, 0), (TabKeyAction::Move, 0));
        assert!(tab_key_owns_event(true));
        assert!(!tab_key_owns_event(false));
    }
    #[test]
    fn drag_and_drop() {
        assert!(!tab_drop_after(49.0, 0.0, 100.0));
        assert!(tab_drop_after(50.0, 0.0, 100.0));
        assert!(tab_drag_targets(Some("a"), "b"));
        assert!(!tab_drag_targets(Some("a"), "a"));
        assert!(!tab_drag_targets(None, "a"));
        assert_eq!(
            tab_drop_reorder(Some("a"), "b", 90.0, 0.0, 100.0),
            Some(("a".to_string(), "b".to_string(), true))
        );
        assert_eq!(tab_drop_reorder(Some("a"), "a", 90.0, 0.0, 100.0), None);
        assert_eq!(tab_drop_reorder(None, "b", 90.0, 0.0, 100.0), None);
        assert!(tab_drag_leave_clears(false));
        assert!(!tab_drag_leave_clears(true));
        assert_eq!(tab_drop_shadow(true), "inset -2px 0 var(--accent)");
        assert_eq!(tab_drop_shadow(false), "inset 2px 0 var(--accent)");
        assert_eq!(TAB_DRAG_MIME, "text/plain");
        assert_eq!(TAB_DRAG_EFFECT, "move");
    }
    #[test]
    fn mouse_buttons() {
        assert!(tab_middle_button_prevent_default(1));
        assert!(!tab_middle_button_prevent_default(0));
        assert!(tab_middle_click_closes(1, false));
        assert!(!tab_middle_click_closes(1, true));
        assert!(!tab_middle_click_closes(0, false));
    }
    #[test]
    fn layout_numbers() {
        assert_eq!(TAB_GAP, 6.0);
        assert_eq!(TAB_PADDING_LEFT, 12.0);
        assert_eq!(TAB_PADDING_RIGHT, 6.0);
        assert_eq!(TAB_FONT_SIZE, 12.0);
        assert_eq!(TAB_MAX_WIDTH, 180.0);
        assert_eq!(TAB_MIN_WIDTH, 80.0);
        assert_eq!(TAB_ICON_SIZE, 13.0);
        assert_eq!(TAB_CLOSE_SIZE, 24.0);
        assert_eq!(TAB_CLOSE_RADIUS, 4.0);
        assert_eq!(TAB_CLOSE_ICON_SIZE, 11.0);
        assert_eq!(TAB_BAR_HEIGHT, "var(--top-bar-height)");
        assert_eq!(TAB_BAR_OVERFLOW_Y, "hidden");
        assert_eq!(TAB_ACTIVE_WEIGHT, 500);
        assert_eq!(TAB_IDLE_WEIGHT, 400);
        assert_eq!(TAB_ICON_IDLE_OPACITY, 0.7);
    }
}
