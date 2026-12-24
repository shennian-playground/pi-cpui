//! Translated from pi-web components/MobileMinimap.tsx.
//!
//! A phone's full-screen minimap. The desktop minimap is a hover/drag rail; a
//! finger gets the same preview list in a screen-sized panel.
//!
//! TODO(untranslated): MobileMinimap the React tree, `createPortal`,
//! `useLayoutEffect` focus handling (`focusModalPanel`,
//! `listenForStackedDialogEscape`, `useBackToClose`) and the DOM scroll calls.
//! What is translated: the panel's markup contract (ids, classes, roles, the
//! close icon), the centring maths, and every decision — when the panel
//! renders, and that each way of picking a turn closes it.

use crate::lib::lib_i18n_messages_en::message;

/// `size={16}` of the close icon.
pub const MOBILE_MINIMAP_ICON_SIZE: f32 = 16.0;
/// `viewBox="0 0 24 24"` and `strokeWidth="2"`.
pub const MOBILE_MINIMAP_ICON_VIEWBOX: f32 = 24.0;
pub const MOBILE_MINIMAP_ICON_STROKE: f32 = 2.0;
/// The two lines of the close icon: (x1, y1, x2, y2).
pub const MOBILE_MINIMAP_CLOSE_LINES: [(f32, f32, f32, f32); 2] = [(5.0, 5.0, 19.0, 19.0), (19.0, 5.0, 5.0, 19.0)];
/// `id="chat-minimap-panel"`.
pub const MOBILE_MINIMAP_PANEL_ID: &str = "chat-minimap-panel";
/// The panel's class and its parts (`MobileMinimap.module.css`).
pub const MOBILE_MINIMAP_PANEL_CLASS: &str = "panel";
pub const MOBILE_MINIMAP_HEADER_CLASS: &str = "header";
pub const MOBILE_MINIMAP_TITLE_CLASS: &str = "title";
pub const MOBILE_MINIMAP_CLOSE_CLASS: &str = "close";
pub const MOBILE_MINIMAP_BODY_CLASS: &str = "body";
/// `role="dialog" aria-modal="true" tabIndex={-1}`.
pub const MOBILE_MINIMAP_ROLE: &str = "dialog";
pub const MOBILE_MINIMAP_ARIA_MODAL: &str = "true";
pub const MOBILE_MINIMAP_TAB_INDEX: i32 = -1;
/// The panel's title and close labels.
pub const MOBILE_MINIMAP_TITLE_KEY: &str = "chatMinimap.title";
pub const MOBILE_MINIMAP_CLOSE_KEY: &str = "chatMinimap.close";
/// The empty list's label.
pub const MOBILE_MINIMAP_EMPTY_KEY: &str = "chatMinimap.empty";

/// `chatMinimap.title`, the dialog's accessible name and its heading.
pub fn mobile_minimap_title() -> &'static str {
    message(MOBILE_MINIMAP_TITLE_KEY).unwrap_or(MOBILE_MINIMAP_TITLE_KEY)
}

/// `chatMinimap.close`.
pub fn mobile_minimap_close_label() -> &'static str {
    message(MOBILE_MINIMAP_CLOSE_KEY).unwrap_or(MOBILE_MINIMAP_CLOSE_KEY)
}

/// `chatMinimap.empty`.
pub fn mobile_minimap_empty_label() -> &'static str {
    message(MOBILE_MINIMAP_EMPTY_KEY).unwrap_or(MOBILE_MINIMAP_EMPTY_KEY)
}

/// `item.offsetTop - (body.clientHeight - item.offsetHeight) / 2`, never above
/// the top: the turn the reader is on starts centred, like the hover preview's
/// auto-centering.
pub fn mobile_minimap_center_scroll_top(item_offset_top: f64, body_client_height: f64, item_offset_height: f64) -> f64 {
    (item_offset_top - (body_client_height - item_offset_height) / 2.0).max(0.0)
}

/// Whether the panel renders: `if (!open || !portalTarget) return null`.
pub fn mobile_minimap_renders(open: bool, portal_target_ready: bool) -> bool {
    open && portal_target_ready
}

/// What picking a turn does: every choice scrolls the chat and then closes the
/// panel, so a finger is not left under a full-screen list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MobileMinimapChoice {
    /// The chat's top sentinel pages the older history in.
    Earlier,
    Turn { index: usize },
    Assistant { index: usize, assistant_index: usize },
    Heading { index: usize, assistant_index: usize, heading_index: usize },
}

impl MobileMinimapChoice {
    /// `onClose()` after the scroll: always, for every choice.
    pub fn closes_panel(self) -> bool {
        true
    }

    /// `behavior: "smooth"` for the turn scroll, `"smooth"` for the earlier
    /// one; the assistant and heading jumps let the hook decide.
    pub fn scroll_behavior(self) -> &'static str {
        match self {
            MobileMinimapChoice::Earlier | MobileMinimapChoice::Turn { .. } => "smooth",
            MobileMinimapChoice::Assistant { .. } | MobileMinimapChoice::Heading { .. } => "auto",
        }
    }

    /// The `[data-turn-index="…"]` the panel centres on.
    pub fn centered_turn(self) -> Option<usize> {
        match self {
            MobileMinimapChoice::Turn { index }
            | MobileMinimapChoice::Assistant { index, .. }
            | MobileMinimapChoice::Heading { index, .. } => Some(index),
            MobileMinimapChoice::Earlier => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mobile_minimap_matches_source() {
        assert_eq!(MOBILE_MINIMAP_ICON_SIZE, 16.0);
        assert_eq!(MOBILE_MINIMAP_PANEL_ID, "chat-minimap-panel");
        assert_eq!(MOBILE_MINIMAP_ROLE, "dialog");
        assert_eq!(MOBILE_MINIMAP_TAB_INDEX, -1);
        assert_eq!(MOBILE_MINIMAP_CLOSE_LINES[0], (5.0, 5.0, 19.0, 19.0));
    }

    #[test]
    fn center_rule_matches_source() {
        assert_eq!(mobile_minimap_center_scroll_top(500.0, 600.0, 100.0), 250.0);
        assert_eq!(mobile_minimap_center_scroll_top(100.0, 600.0, 100.0), 0.0);
    }

    #[test]
    fn panel_renders_only_when_open_and_portalled() {
        assert!(!mobile_minimap_renders(false, true));
        assert!(!mobile_minimap_renders(true, false));
        assert!(mobile_minimap_renders(true, true));
    }

    #[test]
    fn labels_come_from_the_message_table() {
        assert_eq!(mobile_minimap_title(), "Contents");
        assert_eq!(mobile_minimap_close_label(), "Close contents");
        assert_eq!(mobile_minimap_empty_label(), "No turns yet");
    }

    #[test]
    fn every_choice_closes_the_panel() {
        let choices = [
            MobileMinimapChoice::Earlier,
            MobileMinimapChoice::Turn { index: 2 },
            MobileMinimapChoice::Assistant { index: 2, assistant_index: 0 },
            MobileMinimapChoice::Heading { index: 2, assistant_index: 0, heading_index: 1 },
        ];
        for choice in choices {
            assert!(choice.closes_panel());
        }
        assert_eq!(MobileMinimapChoice::Earlier.scroll_behavior(), "smooth");
        assert_eq!(MobileMinimapChoice::Turn { index: 0 }.scroll_behavior(), "smooth");
        assert_eq!(MobileMinimapChoice::Earlier.centered_turn(), None);
        assert_eq!(MobileMinimapChoice::Turn { index: 3 }.centered_turn(), Some(3));
        assert_eq!(MobileMinimapChoice::Heading { index: 1, assistant_index: 2, heading_index: 3 }.centered_turn(), Some(1));
    }
}
