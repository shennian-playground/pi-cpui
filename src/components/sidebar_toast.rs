//! Translated from pi-web components/SidebarToast.tsx.
//!
//! The session sidebar's one-line toast: "Archived “…”" with Undo and View, or
//! a failed save. One at a time; a new one (a new `id`) replaces the last. It
//! sits at the bottom of the sidebar, inside it (the sidebar root is
//! `position: relative`), not portaled: it belongs to the sidebar and closes
//! with the mobile drawer.
//!
//! TODO(untranslated): SidebarToast/SidebarToastCard the React tree, the
//! `setTimeout` countdown, the `pointerenter`/`focus` handlers, the `:hover`
//! probe and `onBlur`'s related-target check. The toast's data, the pause rule,
//! the countdown's restart conditions, the action ordering and the markup
//! contract are translated.

/// Long enough to read the message and reach Undo.
pub const DEFAULT_TOAST_DURATION_MS: u64 = 10_000;
/// `size={12}` of the dismiss button's `CloseIcon`.
pub const TOAST_CLOSE_ICON_SIZE: f32 = 12.0;
/// The card and its parts.
pub const TOAST_CLASS: &str = "sidebar-toast";
pub const TOAST_MESSAGE_CLASS: &str = "sidebar-toast-message";
pub const TOAST_MESSAGE_HEAD_CLASS: &str = "sidebar-toast-message-head";
pub const TOAST_MESSAGE_TAIL_CLASS: &str = "sidebar-toast-message-tail";
pub const TOAST_BUTTONS_CLASS: &str = "sidebar-toast-buttons";
pub const TOAST_ACTION_CLASS: &str = "sidebar-toast-action";
pub const TOAST_DISMISS_CLASS: &str = "sidebar-toast-dismiss";
/// `has-tail` marks a message that only cuts its head.
pub const TOAST_HAS_TAIL_CLASS: &str = "has-tail";
/// The live region's default class and its attributes.
pub const TOAST_REGION_CLASS: &str = "sidebar-toast-region";
pub const FILES_TOAST_REGION_CLASS: &str = "sidebar-files-toast-region";
pub const TOAST_REGION_ROLE: &str = "status";
pub const TOAST_REGION_LIVE: &str = "polite";

/// `SidebarToastAction`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SidebarToastAction {
    pub id: String,
    pub label: String,
}

/// `SidebarToastData`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SidebarToastData {
    /// A new id replaces the toast on screen.
    pub id: u64,
    pub message: String,
    /// Text after `message` that stays in view when the line is too long: only
    /// `message` is cut.
    pub tail: Option<String>,
    pub actions: Vec<SidebarToastAction>,
    /// Stays until answered or dismissed: a question, not a notice.
    pub sticky: bool,
}

impl SidebarToastData {
    /// A plain notice: no tail, no actions, not sticky.
    pub fn notice(id: u64, message: &str) -> Self {
        SidebarToastData { id, message: message.to_string(), tail: None, actions: Vec::new(), sticky: false }
    }

    /// Whether the message renders as head and tail.
    pub fn has_tail(&self) -> bool {
        self.tail.is_some()
    }

    /// `toast.message + toast.tail`: the whole line, as the tooltip shows it.
    pub fn full_text(&self) -> String {
        match &self.tail {
            Some(tail) => format!("{}{}", self.message, tail),
            None => self.message.clone(),
        }
    }

    /// `className="sidebar-toast-message has-tail"` or plain.
    pub fn message_class(&self) -> &'static str {
        if self.has_tail() {
            "sidebar-toast-message has-tail"
        } else {
            TOAST_MESSAGE_CLASS
        }
    }
}

/// The countdown's state: it pauses while the pointer or the focus is on the
/// card, and a sticky toast never counts down.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ToastTimerState {
    pub hovered: bool,
    pub focused: bool,
}

impl ToastTimerState {
    /// `paused = hovered || focused`.
    pub fn paused(&self) -> bool {
        self.hovered || self.focused
    }

    /// Whether the countdown runs: not paused, and not sticky. It starts over
    /// whenever the pointer or focus leaves.
    pub fn counts_down(&self, sticky: bool) -> bool {
        !self.paused() && !sticky
    }

    /// `onPointerEnter`: only a mouse pauses the countdown — a tap would leave
    /// the toast "hovered" until the next tap elsewhere.
    pub fn pointer_enter(&mut self, pointer_type: &str) {
        if pointer_type == "mouse" {
            self.hovered = true;
        }
    }

    pub fn pointer_leave(&mut self) {
        self.hovered = false;
    }

    pub fn focus(&mut self) {
        self.focused = true;
    }

    /// `onBlur`: focus stays while it moved inside the card.
    pub fn blur(&mut self, focus_stays_inside: bool) {
        if !focus_stays_inside {
            self.focused = false;
        }
    }
}

/// The card's class: `className="sidebar-toast"`.
pub fn toast_class_name() -> &'static str {
    TOAST_CLASS
}

/// The region's class: the caller's own, else `sidebar-toast-region`.
pub fn toast_region_class_name<'a>(custom: Option<&'a str>) -> &'a str {
    match custom {
        Some(custom) if !custom.is_empty() => custom,
        _ => TOAST_REGION_CLASS,
    }
}

/// What an action button's click does: the toast is dismissed first, so a toast
/// the action shows itself (a failed Undo) replaces this one instead of being
/// dismissed with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToastActionClick {
    pub dismiss_first: bool,
}

pub fn toast_action_click() -> ToastActionClick {
    ToastActionClick { dismiss_first: true }
}

/// The live region stays on the page while empty, so a screen reader is
/// already watching it when a toast appears.
pub fn toast_region_renders(has_toast: bool) -> bool {
    let _ = has_toast;
    true
}

/// Whether a card renders for the toast: `toast ? <Card/> : null`.
pub fn toast_card_renders(toast: Option<&SidebarToastData>) -> bool {
    toast.is_some()
}

/// The region's attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToastRegionAttributes {
    pub role: &'static str,
    pub aria_live: &'static str,
}

pub fn toast_region_attributes() -> ToastRegionAttributes {
    ToastRegionAttributes { role: TOAST_REGION_ROLE, aria_live: TOAST_REGION_LIVE }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sidebar_toast_matches_source() {
        assert_eq!(DEFAULT_TOAST_DURATION_MS, 10_000);
        assert_eq!(TOAST_CLOSE_ICON_SIZE, 12.0);
        assert_eq!(TOAST_CLASS, "sidebar-toast");
        assert_eq!(TOAST_REGION_CLASS, "sidebar-toast-region");
        assert_eq!(FILES_TOAST_REGION_CLASS, "sidebar-files-toast-region");
    }

    #[test]
    fn region_and_card_render_rules() {
        let attributes = toast_region_attributes();
        assert_eq!(attributes.role, "status");
        assert_eq!(attributes.aria_live, "polite");
        assert!(toast_region_renders(false));
        assert!(!toast_card_renders(None));
        let toast = SidebarToastData::notice(1, "Archived");
        assert!(toast_card_renders(Some(&toast)));
        assert_eq!(toast_region_class_name(None), "sidebar-toast-region");
        assert_eq!(toast_region_class_name(Some("sidebar-files-toast-region")), "sidebar-files-toast-region");
    }

    #[test]
    fn message_and_tail() {
        let plain = SidebarToastData::notice(1, "Archived");
        assert_eq!(plain.message_class(), "sidebar-toast-message");
        assert_eq!(plain.full_text(), "Archived");
        assert!(!plain.has_tail());

        let forked = SidebarToastData {
            tail: Some(" · 3f9a”".to_string()),
            ..SidebarToastData::notice(2, "Forked “PR#1030 状态…")
        };
        assert!(forked.has_tail());
        assert_eq!(forked.message_class(), "sidebar-toast-message has-tail");
        assert_eq!(forked.full_text(), "Forked “PR#1030 状态… · 3f9a”");
    }

    #[test]
    fn countdown_pauses_on_hover_or_focus_and_never_runs_when_sticky() {
        let mut state = ToastTimerState::default();
        assert!(state.counts_down(false));
        assert!(!state.paused());
        state.pointer_enter("mouse");
        assert!(state.paused());
        assert!(!state.counts_down(false));
        state.pointer_leave();
        assert!(!state.paused());
        state.focus();
        assert!(state.paused());
        // Focus moving inside the card keeps it paused.
        state.blur(true);
        assert!(state.paused());
        state.blur(false);
        assert!(!state.paused());
        // A touch does not pause it.
        state.pointer_enter("touch");
        assert!(!state.hovered);
        assert!(!state.counts_down(true));
        assert!(state.counts_down(false));
    }

    #[test]
    fn actions_dismiss_first() {
        assert!(toast_action_click().dismiss_first);
        let toast = SidebarToastData {
            actions: vec![
                SidebarToastAction { id: "undo".into(), label: "Undo".into() },
                SidebarToastAction { id: "view".into(), label: "View".into() },
            ],
            ..SidebarToastData::notice(3, "Archived")
        };
        assert_eq!(toast.actions.len(), 2);
        assert_eq!(toast.actions[0].label, "Undo");
        assert_eq!(toast.actions[1].id, "view");
    }
}
