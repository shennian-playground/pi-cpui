//! Translated from pi-web lib/top-panel-dismiss.ts, function by function: how
//! the top bar's panels (agents, branches, system prompt, tools, session info,
//! debug) close without their button — Escape for each of them, a press outside
//! the bar for all but Debug. `TopPanel` is the six names; `closesOnOutsidePress`
//! — `panel !== "debug"` (the Debug panel is there to watch the chat while it is
//! used and stays open across a session switch, so only its button or Escape
//! closes it); `isPressOutside(event, topBar)` — `topBar !== null &&
//! !event.composedPath().includes(topBar)`; `shouldCloseTopPanelOnEscape(event,
//! dialogOpen)` — `key === "Escape" && !defaultPrevented && !cancelBubble &&
//! !isComposing && keyCode !== 229 && !dialogOpen` (not taken by something
//! nearer — a menu, ChatInput stopping a run: preventDefault, the sidebar's
//! search clearing itself: stopPropagation — not an IME's, and not while a
//! dialog is open; taking it keeps the window's Stop shortcut from also
//! stopping the run); `createTopPanelEscapeListener(doc, topBar, onClose)` —
//! returns the listener that, when the rule allows it, calls `preventDefault()`
//! and then `onClose(Boolean(active && topBar()?.contains(active)))` — whether
//! focus was inside the top bar, whose panel leaves the page with it (the
//! caller then gives focus back to the panel's button); focus anywhere else
//! stays where it is.
//!
//! TODO(untranslated): the DOM (`document`, `composedPath()`,
//! `querySelector('[aria-modal="true"]')`, `activeElement`, `contains`) — the
//! browser; the rules and the focus decision are here.

pub const MODULE: &str = "lib/top-panel-dismiss.ts";

/// The six panels the top bar can open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TopPanel {
    Agents,
    Branches,
    System,
    Tools,
    Session,
    Debug,
}

impl TopPanel {
    pub fn all() -> [TopPanel; 6] {
        [
            TopPanel::Agents,
            TopPanel::Branches,
            TopPanel::System,
            TopPanel::Tools,
            TopPanel::Session,
            TopPanel::Debug,
        ]
    }

    pub fn as_str(self) -> &'static str {
        match self {
            TopPanel::Agents => "agents",
            TopPanel::Branches => "branches",
            TopPanel::System => "system",
            TopPanel::Tools => "tools",
            TopPanel::Session => "session",
            TopPanel::Debug => "debug",
        }
    }
}

/// The selector a dialog in the page is found by.
pub const DIALOG_SELECTOR: &str = "[aria-modal=\"true\"]";
/// The IME keyCode that must not close a panel.
pub const IME_PROCESS_KEY_CODE: u32 = 229;

/// `closesOnOutsidePress(panel)`: every panel but Debug closes on a press
/// outside the top bar.
pub fn closes_on_outside_press(panel: TopPanel) -> bool {
    panel != TopPanel::Debug
}

/// `isPressOutside(event, topBar)`: the press's composed path does not include
/// the top bar (and a top bar exists).
pub fn is_press_outside(composed_path: &[&str], top_bar_id: Option<&str>) -> bool {
    let Some(top_bar) = top_bar_id else {
        return false;
    };
    !composed_path.contains(&top_bar)
}

/// The event fields `shouldCloseTopPanelOnEscape` reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EscapeEvent {
    pub key: String,
    pub default_prevented: bool,
    /// Set once a handler stopped it: React's handlers run from `document` too,
    /// before the panel's.
    pub cancel_bubble: bool,
    pub is_composing: bool,
    pub key_code: Option<u32>,
}

impl EscapeEvent {
    pub fn escape() -> Self {
        EscapeEvent {
            key: "Escape".to_string(),
            default_prevented: false,
            cancel_bubble: false,
            is_composing: false,
            key_code: Some(27),
        }
    }
}

/// `shouldCloseTopPanelOnEscape(event, dialogOpen)`.
pub fn should_close_top_panel_on_escape(event: &EscapeEvent, dialog_open: bool) -> bool {
    event.key == "Escape"
        && !event.default_prevented
        && !event.cancel_bubble
        && !event.is_composing
        && event.key_code != Some(IME_PROCESS_KEY_CODE)
        && !dialog_open
}

/// What the Escape listener does: `None` when the event is not taken, else
/// `Some(restore_focus)` — whether focus was inside the top bar.
pub fn top_panel_escape_action(
    event: &EscapeEvent,
    dialog_open: bool,
    active_element: Option<&str>,
    top_bar_contains: &dyn Fn(&str) -> bool,
) -> Option<bool> {
    if !should_close_top_panel_on_escape(event, dialog_open) {
        return None;
    }
    let restore_focus = match active_element {
        Some(active) => top_bar_contains(active),
        None => false,
    };
    Some(restore_focus)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panel_names_match_source() {
        assert_eq!(TopPanel::all().len(), 6);
        assert_eq!(TopPanel::Debug.as_str(), "debug");
        assert_eq!(TopPanel::Agents.as_str(), "agents");
        assert_eq!(DIALOG_SELECTOR, "[aria-modal=\"true\"]");
        assert_eq!(IME_PROCESS_KEY_CODE, 229);
    }

    #[test]
    fn only_debug_stays_open_on_an_outside_press() {
        assert!(!closes_on_outside_press(TopPanel::Debug));
        for panel in TopPanel::all() {
            if panel != TopPanel::Debug {
                assert!(closes_on_outside_press(panel));
            }
        }
    }

    #[test]
    fn the_outside_press_check_matches_source() {
        // The path does not include the top bar: outside.
        assert!(is_press_outside(&["div", "main"], Some("topbar")));
        // The path includes the top bar: inside.
        assert!(!is_press_outside(&["div", "topbar", "button"], Some("topbar")));
        // No top bar at all: not outside.
        assert!(!is_press_outside(&["div"], None));
    }

    #[test]
    fn escape_rules_match_source() {
        assert!(should_close_top_panel_on_escape(&EscapeEvent::escape(), false));
        // Not an Escape.
        let mut event = EscapeEvent::escape();
        event.key = "Enter".into();
        assert!(!should_close_top_panel_on_escape(&event, false));
        // Taken by something nearer.
        let mut event = EscapeEvent::escape();
        event.default_prevented = true;
        assert!(!should_close_top_panel_on_escape(&event, false));
        let mut event = EscapeEvent::escape();
        event.cancel_bubble = true;
        assert!(!should_close_top_panel_on_escape(&event, false));
        // An IME's.
        let mut event = EscapeEvent::escape();
        event.is_composing = true;
        assert!(!should_close_top_panel_on_escape(&event, false));
        let mut event = EscapeEvent::escape();
        event.key_code = Some(229);
        assert!(!should_close_top_panel_on_escape(&event, false));
        // A dialog is open over the page.
        assert!(!should_close_top_panel_on_escape(&EscapeEvent::escape(), true));
        // No keyCode at all is fine.
        let mut event = EscapeEvent::escape();
        event.key_code = None;
        assert!(should_close_top_panel_on_escape(&event, false));
    }

    #[test]
    fn the_listener_restores_focus_only_from_inside_the_bar() {
        let inside = |element: &str| element.starts_with("topbar");
        // Focus inside the top bar: restore.
        assert_eq!(
            top_panel_escape_action(
                &EscapeEvent::escape(),
                false,
                Some("topbar-button"),
                &inside
            ),
            Some(true)
        );
        // Focus elsewhere (the composer): no restore.
        assert_eq!(
            top_panel_escape_action(
                &EscapeEvent::escape(),
                false,
                Some("composer"),
                &inside
            ),
            Some(false)
        );
        // No active element: no restore.
        assert_eq!(
            top_panel_escape_action(&EscapeEvent::escape(), false, None, &inside),
            Some(false)
        );
        // A dialog blocks it: nothing at all.
        assert_eq!(
            top_panel_escape_action(&EscapeEvent::escape(), true, Some("topbar"), &inside),
            None
        );
    }
}
