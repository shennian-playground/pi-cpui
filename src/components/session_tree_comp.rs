//! Translated from pi-web components/SessionTree.tsx (tree core).
//!
//! The sidebar's session tree: virtualised rows, their titles, the rename and
//! delete confirmations, the activity badge, and the drag payload that quotes a
//! session in the composer.

/// The component's name.
pub const SESSION_TREE_COMPONENT: &str = "SessionTree";

/// Rows rendered beyond each edge of the viewport.
pub const OVERSCAN_PX: f64 = 240.0;

/// How often relative times ("5m") move on while nothing else re-renders.
pub const CLOCK_TICK_MS: u64 = 60_000;

/// Code points of a first message kept as a row's title: a name, not a whole
/// message.
pub const ROW_TITLE_MAX: usize = 50;

/// Code points of a title in the delete confirmation.
pub const DELETE_TITLE_MAX: usize = 22;

/// `sessionDisplayTitle`'s id prefix: `session.id.slice(0, 12)`.
pub const SESSION_TITLE_ID_PREFIX: usize = 12;

/// A session's display title: its stored name, else its first message (an
/// SDK-expanded `<skill>` block collapsed back to the `/skill:name` command the
/// user typed, as MessageView shows it), else its id.
pub fn session_display_title(name: Option<&str>, first_message: &str, id: &str) -> String {
    if let Some(name) = name {
        if !name.is_empty() {
            return name.to_string();
        }
    }
    if !first_message.is_empty() {
        return first_message.to_string();
    }
    id.chars().take(SESSION_TITLE_ID_PREFIX).collect()
}

/// `sessionRowTitle(session)`: the stored name as it is, else the display title
/// cut to `ROW_TITLE_MAX` code points, never through an emoji.
pub fn session_row_title(name: Option<&str>, first_message: &str, id: &str) -> String {
    if let Some(name) = name {
        if !name.is_empty() {
            return name.to_string();
        }
    }
    let title = session_display_title(None, first_message, id);
    title.chars().take(ROW_TITLE_MAX).collect()
}

/// `isImeKey(event)`: `event.nativeEvent.isComposing || event.keyCode === 229` —
/// an IME's Enter commits the composition, it does not end the rename.
pub fn is_ime_key(is_composing: bool, key_code: u32) -> bool {
    is_composing || key_code == 229
}

/// The menu's anchor: the row's rect, aligned to its end.
pub fn anchor_align() -> &'static str {
    "end"
}

/// `rowStyle(top, height)`.
pub fn row_style(top: f64, height: f64) -> (f64, f64) {
    (top, height)
}

/// The drag's MIME type: the row writes it under our own type, so the drop tells
/// it apart from a file, and a link dragged in from another app never looks like
/// one.
pub const SESSION_DRAG_MIME: &str = "application/x-pi-web-session";

/// `dataTransfer.effectAllowed = "copy"` — the row is copied into the composer,
/// not moved.
pub const SESSION_DRAG_EFFECT: &str = "copy";

/// The plain-text copy for any other drop target (an editor, a terminal).
pub const SESSION_DRAG_TEXT_MIME: &str = "text/plain";

/// The drag payload: `JSON.stringify({ id, title, cwd: cwd ?? "", modified:
/// modified ?? "" })` — what the chip needs, nothing that could go stale.
pub fn session_drag_data(
    id: &str,
    title: &str,
    cwd: Option<&str>,
    modified: Option<&str>,
) -> String {
    format!(
        "{{\"id\":{},\"title\":{},\"cwd\":{},\"modified\":{}}}",
        json_string(id),
        json_string(title),
        json_string(cwd.unwrap_or("")),
        json_string(modified.unwrap_or(""))
    )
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

/// The drag's title: `root.name || root.firstMessage || root.id`.
pub fn session_drag_title(name: Option<&str>, first_message: &str, id: &str) -> String {
    match name {
        Some(name) if !name.is_empty() => name.to_string(),
        _ if !first_message.is_empty() => first_message.to_string(),
        _ => id.to_string(),
    }
}

/// A drag needs a `dataTransfer`.
pub fn session_drag_allowed(has_data_transfer: bool) -> bool {
    has_data_transfer
}

/// The recent sections' labels.
pub const RECENT_SECTION_LABELS: [(&str, &str); 4] = [
    ("today", "sidebar.recentToday"),
    ("yesterday", "sidebar.recentYesterday"),
    ("week", "sidebar.recentWeek"),
    ("earlier", "sidebar.recentEarlier"),
];

pub fn recent_section_label(section: &str) -> Option<&'static str> {
    RECENT_SECTION_LABELS
        .iter()
        .find(|(key, _)| *key == section)
        .map(|(_, label)| *label)
}

/// The activity badge's keys.
pub const ACTIVITY_KEY_RUNNING: &str = "sidebar.agentRunning";
pub const ACTIVITY_KEY_AWAITING: &str = "sidebar.agentAwaitingInput";
pub const ACTIVITY_KEY_UNREAD: &str = "sidebar.newSessionActivity";

/// The badge's classes.
pub const ACTIVITY_SUMMARY_CLASS: &str = "session-tree-summary";
pub const ACTIVITY_RUNNING_CLASS: &str = "session-tree-summary-running";
pub const ACTIVITY_AWAITING_CLASS: &str = "session-tree-summary-awaiting";
pub const ACTIVITY_UNREAD_CLASS: &str = "session-tree-summary-unread";
pub const ACTIVITY_DOT_AWAITING_CLASS: &str = "session-tree-summary-dot is-awaiting";
pub const ACTIVITY_DOT_CLASS: &str = "session-tree-summary-dot";

/// Spinner + count, amber dot + count (awaiting input) and dot + count; the
/// label carries the count for screen readers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActivitySummary {
    pub running: u32,
    pub awaiting: u32,
    pub unread: u32,
}

/// `running === 0 && awaiting === 0 && unread === 0` renders nothing.
pub fn activity_summary_shown(summary: ActivitySummary) -> bool {
    !(summary.running == 0 && summary.awaiting == 0 && summary.unread == 0)
}

/// `aria-label={`${label} (${count})`}`.
pub fn activity_aria_label(label: &str, count: u32) -> String {
    format!("{} ({})", label, count)
}

/// A badge part is shown only when its count is above zero.
pub fn activity_part_shown(count: u32) -> bool {
    count > 0
}

/// The rename input's state machine: Enter commits, Escape cancels, and the blur
/// that follows when the input goes away must not commit a second time (or after
/// a cancel).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenameKeyAction {
    /// An IME key: the composition decides.
    Ignore,
    Commit,
    Cancel,
    Other,
}

pub fn rename_key_action(
    key: &str,
    is_composing: bool,
    key_code: u32,
    already_done: bool,
) -> RenameKeyAction {
    if is_ime_key(is_composing, key_code) {
        return RenameKeyAction::Ignore;
    }
    if key == "Enter" {
        return if already_done {
            RenameKeyAction::Ignore
        } else {
            RenameKeyAction::Commit
        };
    }
    if key == "Escape" {
        return if already_done {
            RenameKeyAction::Ignore
        } else {
            RenameKeyAction::Cancel
        };
    }
    RenameKeyAction::Other
}

/// `commit`: `if (doneRef.current) return; doneRef.current = true; onCommit(text)`.
pub fn rename_commit_allowed(already_done: bool) -> bool {
    !already_done
}

/// The rename input's class.
pub const RENAME_INPUT_CLASS: &str = "session-tree-rename";

/// The delete confirmation's classes and its focus rule.
pub const CONFIRM_TEXT_CLASS: &str = "session-tree-confirm-text";
pub const CONFIRM_DELETE_CLASS: &str = "session-tree-confirm-delete";
pub const CONFIRM_CANCEL_CLASS: &str = "session-tree-confirm-cancel";

/// Opened from a menu, focus has nowhere to be (the menu and the row's ⋯ are
/// gone): put it on the safe choice so the keyboard can answer.
pub fn delete_confirm_focuses_cancel(active_is_none: bool, active_is_body: bool) -> bool {
    active_is_none || active_is_body
}

/// The confirmation's label: the title cut to `DELETE_TITLE_MAX` code points.
pub fn delete_confirm_title(title: &str) -> String {
    title.chars().take(DELETE_TITLE_MAX).collect()
}

/// The row's menu button's classes.
pub const ROW_MENU_BUTTON_CLASS: &str = "session-tree-menu-button";

/// The tree's virtual window: rows beyond each edge of the viewport are drawn,
/// so a scroll has something to show before the next render.
pub fn overscan_bounds(scroll_top: f64, viewport_height: f64) -> (f64, f64) {
    (
        scroll_top - OVERSCAN_PX,
        scroll_top + viewport_height + OVERSCAN_PX,
    )
}

// TODO(untranslated): the JSX trees (`SessionTree`, `SessionRowView`,
// `GroupRowView`, `PlainRowView`, `ArchiveGroupRowView`), `memo`, the
// virtualiser's measurement, `SidebarMenu`/`SidebarIcons`, the reveal and drag
// handlers, `sessionDisplayTitle`/`shortenToCodePoints`
// (lib/session-fork-name), `skillExpansionToCommand`,
// `sessionDragData`/`readSessionDrag` (lib/session-drag) and the `t` function —
// React rendering and DOM measurement are not translated here.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_tree_matches_source() {
        assert_eq!(SESSION_TREE_COMPONENT, "SessionTree");
        assert_eq!(OVERSCAN_PX, 240.0);
        assert_eq!(CLOCK_TICK_MS, 60_000);
        assert_eq!(ROW_TITLE_MAX, 50);
        assert_eq!(DELETE_TITLE_MAX, 22);
    }
    #[test]
    fn titles() {
        assert_eq!(session_display_title(Some("named"), "first", "id"), "named");
        assert_eq!(session_display_title(Some(""), "first", "id"), "first");
        assert_eq!(session_display_title(None, "first", "id"), "first");
        assert_eq!(
            session_display_title(None, "", "0123456789abcdef"),
            "0123456789ab"
        );
        assert_eq!(session_row_title(Some("named"), "first", "id"), "named");
        let long = "x".repeat(80);
        assert_eq!(session_row_title(None, &long, "id").chars().count(), 50);
        // A name is not cut.
        let long_name = "n".repeat(80);
        assert_eq!(session_row_title(Some(&long_name), "", "id").chars().count(), 80);
    }
    #[test]
    fn ime_and_keys() {
        assert!(is_ime_key(true, 0));
        assert!(is_ime_key(false, 229));
        assert!(!is_ime_key(false, 13));
        assert_eq!(
            rename_key_action("Enter", true, 0, false),
            RenameKeyAction::Ignore
        );
        assert_eq!(
            rename_key_action("Enter", false, 13, false),
            RenameKeyAction::Commit
        );
        assert_eq!(
            rename_key_action("Enter", false, 13, true),
            RenameKeyAction::Ignore
        );
        assert_eq!(
            rename_key_action("Escape", false, 27, false),
            RenameKeyAction::Cancel
        );
        assert_eq!(
            rename_key_action("Escape", false, 27, true),
            RenameKeyAction::Ignore
        );
        assert_eq!(rename_key_action("a", false, 65, false), RenameKeyAction::Other);
        assert!(rename_commit_allowed(false));
        assert!(!rename_commit_allowed(true));
        assert_eq!(RENAME_INPUT_CLASS, "session-tree-rename");
    }
    #[test]
    fn drag_payload() {
        assert_eq!(SESSION_DRAG_MIME, "application/x-pi-web-session");
        assert_eq!(SESSION_DRAG_EFFECT, "copy");
        assert_eq!(
            session_drag_data("s1", "Chat", Some("/w"), Some("2024-01-01T00:00:00Z")),
            "{\"id\":\"s1\",\"title\":\"Chat\",\"cwd\":\"/w\",\"modified\":\"2024-01-01T00:00:00Z\"}"
        );
        assert_eq!(
            session_drag_data("s1", "Chat", None, None),
            "{\"id\":\"s1\",\"title\":\"Chat\",\"cwd\":\"\",\"modified\":\"\"}"
        );
        assert_eq!(
            session_drag_data("s", "a\"b", None, None),
            "{\"id\":\"s\",\"title\":\"a\\\"b\",\"cwd\":\"\",\"modified\":\"\"}"
        );
        assert_eq!(session_drag_title(Some("n"), "f", "i"), "n");
        assert_eq!(session_drag_title(None, "f", "i"), "f");
        assert_eq!(session_drag_title(None, "", "i"), "i");
        assert!(session_drag_allowed(true));
        assert!(!session_drag_allowed(false));
    }
    #[test]
    fn activity() {
        assert!(!activity_summary_shown(ActivitySummary {
            running: 0,
            awaiting: 0,
            unread: 0
        }));
        assert!(activity_summary_shown(ActivitySummary {
            running: 0,
            awaiting: 0,
            unread: 1
        }));
        assert!(activity_summary_shown(ActivitySummary {
            running: 1,
            awaiting: 0,
            unread: 0
        }));
        assert_eq!(activity_aria_label("Running", 2), "Running (2)");
        assert!(!activity_part_shown(0));
        assert!(activity_part_shown(1));
        assert_eq!(ACTIVITY_AWAITING_CLASS, "session-tree-summary-awaiting");
        assert_eq!(ACTIVITY_DOT_AWAITING_CLASS, "session-tree-summary-dot is-awaiting");
        assert_eq!(ACTIVITY_KEY_UNREAD, "sidebar.newSessionActivity");
    }
    #[test]
    fn recent_sections_and_rows() {
        assert_eq!(recent_section_label("today"), Some("sidebar.recentToday"));
        assert_eq!(recent_section_label("earlier"), Some("sidebar.recentEarlier"));
        assert_eq!(recent_section_label("later"), None);
        assert_eq!(recent_section_label("week"), Some("sidebar.recentWeek"));
        assert_eq!(anchor_align(), "end");
        assert_eq!(row_style(10.0, 20.0), (10.0, 20.0));
        assert_eq!(overscan_bounds(0.0, 100.0), (-240.0, 340.0));
        assert_eq!(overscan_bounds(1000.0, 500.0), (760.0, 1740.0));
    }
    #[test]
    fn delete_confirmation() {
        assert!(delete_confirm_focuses_cancel(true, false));
        assert!(delete_confirm_focuses_cancel(false, true));
        assert!(!delete_confirm_focuses_cancel(false, false));
        let title = "a".repeat(30);
        assert_eq!(delete_confirm_title(&title).chars().count(), 22);
        assert_eq!(delete_confirm_title("short"), "short");
        assert_eq!(CONFIRM_CANCEL_CLASS, "session-tree-confirm-cancel");
        assert_eq!(CONFIRM_DELETE_CLASS, "session-tree-confirm-delete");
        assert_eq!(CONFIRM_TEXT_CLASS, "session-tree-confirm-text");
    }
}
