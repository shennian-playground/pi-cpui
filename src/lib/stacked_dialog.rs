//! Translated from pi-web lib/stacked-dialog.ts, function by function: Escape
//! and focus for dialogs that can open above another one (such as the trust
//! dialog opened from Settings > MCP). A dialog above takes an Escape in the
//! capture phase on `document`, which runs before every bubble-phase listener
//! (the focused element's, Settings' own and the window-level Escape that stops
//! a running agent), and stops it there, so one Escape closes only the topmost
//! dialog.
//! `cancelsComposition(event)` — `isComposing || keyCode === 229` (an Escape
//! that cancels an input method's composition is kept by the IME);
//! `listenForStackedDialogEscape(target, onEscape)` — on an Escape:
//! `stopPropagation()` always, and unless it cancels a composition
//! `preventDefault()` then `onEscape()` (capture phase; returns the cleanup);
//! `listenForPanelEscape` — a panel that closes on Escape (Settings): the
//! bubble phase, ignored when `defaultPrevented` or a composition is being
//! cancelled, else `preventDefault()` and `onEscape()`; `openStackedDialog(doc,
//! dialog, onEscape)` — remembers the opener (the active element), focuses the
//! dialog (`preventScroll: true`), listens for Escape; the cleanup stops
//! listening and gives focus back to the opener when it is still connected
//! (`isConnected`) and focusable; `entersText(element)` — content-editable,
//! `TEXTAREA`, or an `INPUT` whose type (default `text`) is not one of
//! `button, checkbox, color, file, hidden, image, radio, range, reset, submit`;
//! `focusModalPanel(doc, panel, { restoreTextEntry })` — the opener is the
//! active element when it is not `body` and not inside the panel; a panel not
//! already holding focus is focused; the cleanup returns focus to the opener
//! only when it is connected, when `restoreTextEntry` is not false or the
//! opener is not a text element, and when focus is still the panel's or fell to
//! the page; `focusIfLost(doc, target)` — focuses the target only when the
//! active element is `body` (or missing), answering whether it moved focus;
//! `focusAfterChange(doc, control, fallback)` — no control → false; else
//! `focusIfLost` with the control when it is connected and not disabled, else
//! the fallback.
//!
//! TODO(untranslated): the DOM (`addEventListener`, `document`, `Element`,
//! `focus({ preventScroll: true })`) — the browser; every decision and the
//! listener phases are here, over a small `DocumentState` stand-in.

pub const MODULE: &str = "lib/stacked-dialog.ts";

/// `keyCode` of an IME composition's Escape in Safari.
pub const IME_PROCESS_KEY_CODE: u32 = 229;

/// The key event fields the listeners read, plus the observable effects.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeyEventState {
    pub key: String,
    pub is_composing: bool,
    pub key_code: Option<u32>,
    pub default_prevented: bool,
    /// `stopPropagation()` was called.
    pub propagation_stopped: bool,
}

impl KeyEventState {
    pub fn escape() -> Self {
        KeyEventState {
            key: "Escape".to_string(),
            key_code: Some(27),
            ..Default::default()
        }
    }
}

/// `cancelsComposition(event)`.
pub fn cancels_composition(event: &KeyEventState) -> bool {
    event.is_composing || event.key_code == Some(IME_PROCESS_KEY_CODE)
}

/// The effect of the stacked-dialog Escape listener: it always takes the
/// Escape (`stopPropagation`); returns whether the dialog closed.
pub fn stacked_dialog_escape_handle(event: &mut KeyEventState) -> bool {
    if event.key != "Escape" {
        return false;
    }
    // Nothing below the dialog reacts to it, whatever it is for.
    event.propagation_stopped = true;
    if cancels_composition(event) {
        return false;
    }
    event.default_prevented = true;
    true
}

/// The effect of the panel Escape listener: the bubble phase, only when
/// nothing nearer handled it and no composition is being cancelled.
pub fn panel_escape_handle(event: &mut KeyEventState) -> bool {
    if event.key != "Escape" || event.default_prevented || cancels_composition(event) {
        return false;
    }
    event.default_prevented = true;
    true
}

/// The listener registration a target keeps: whether a capture-phase keydown
/// listener is attached.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ListenerRegistration {
    pub capture_listeners: usize,
    pub bubble_listeners: usize,
}

/// `listenForStackedDialogEscape`'s registration: one capture listener, and
/// the cleanup removes it.
pub fn listen_for_stacked_dialog_escape(registration: &mut ListenerRegistration) -> impl FnOnce(&mut ListenerRegistration) {
    registration.capture_listeners += 1;
    |registration: &mut ListenerRegistration| {
        registration.capture_listeners = registration.capture_listeners.saturating_sub(1);
    }
}

/// `listenForPanelEscape`'s registration: one bubble listener, and the cleanup
/// removes it.
pub fn listen_for_panel_escape(registration: &mut ListenerRegistration) -> impl FnOnce(&mut ListenerRegistration) {
    registration.bubble_listeners += 1;
    |registration: &mut ListenerRegistration| {
        registration.bubble_listeners = registration.bubble_listeners.saturating_sub(1);
    }
}

/// A focusable element stand-in.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ElementState {
    pub id: String,
    pub connected: bool,
    pub tag_name: Option<String>,
    pub content_editable: bool,
    pub input_type: Option<String>,
    pub disabled: bool,
    /// Ids of the elements this one contains.
    pub contains: Vec<String>,
    /// Whether focus moved to it (`focus()` called).
    pub focused: bool,
    /// Whether `focus` exists at all (a plain object may not be focusable).
    pub focusable: bool,
}

impl ElementState {
    pub fn new(id: &str) -> Self {
        ElementState {
            id: id.to_string(),
            connected: true,
            ..Default::default()
        }
    }
}

/// The part of `document` the functions read, with its elements.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DocumentState {
    pub elements: Vec<ElementState>,
    pub active_element: Option<String>,
    pub body: Option<String>,
}

impl DocumentState {
    pub fn element(&self, id: &str) -> Option<&ElementState> {
        self.elements.iter().find(|element| element.id == id)
    }

    pub fn element_mut(&mut self, id: &str) -> Option<&mut ElementState> {
        self.elements.iter_mut().find(|element| element.id == id)
    }

    /// `element.focus()`: the active element becomes this one when it is
    /// connected and focusable.
    pub fn focus(&mut self, id: &str) {
        let can_focus = self
            .element(id)
            .map(|element| element.connected && element.focusable)
            .unwrap_or(false);
        if can_focus {
            if let Some(element) = self.element_mut(id) {
                element.focused = true;
            }
            self.active_element = Some(id.to_string());
        }
    }

    /// `panel.contains(other)`.
    pub fn contains(&self, panel: Option<&str>, other: Option<&str>) -> bool {
        match (panel, other) {
            (Some(panel), Some(other)) => self
                .element(panel)
                .map(|element| element.contains.iter().any(|id| id == other))
                .unwrap_or(false),
            _ => false,
        }
    }

    fn is_body(&self, id: Option<&str>) -> bool {
        match (id, &self.body) {
            (Some(id), Some(body)) => id == body,
            _ => false,
        }
    }
}

/// `entersText(element)`: whether focusing it raises a software keyboard (a
/// text field).
pub fn enters_text(element: &ElementState) -> bool {
    if element.content_editable {
        return true;
    }
    let tag = element
        .tag_name
        .as_ref()
        .map(|tag| tag.to_uppercase())
        .unwrap_or_default();
    if tag == "TEXTAREA" {
        return true;
    }
    if tag != "INPUT" {
        return false;
    }
    let kind = element
        .input_type
        .as_deref()
        .unwrap_or("text")
        .to_lowercase();
    ![
        "button", "checkbox", "color", "file", "hidden", "image", "radio", "range", "reset",
        "submit",
    ]
    .contains(&kind.as_str())
}

/// What `openStackedDialog` needs to restore focus: the opener and whether its
/// `focus` function exists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StackedDialogCleanup {
    pub opener: Option<String>,
    pub dialog_focused: bool,
}

/// `openStackedDialog(doc, dialog, onEscape)`: focus moves to the dialog and
/// the cleanup returns it to the opener when it is still connected and
/// focusable.
pub fn open_stacked_dialog(doc: &mut DocumentState, dialog: Option<&str>) -> StackedDialogCleanup {
    let opener = doc.active_element.clone();
    if let Some(dialog) = dialog {
        doc.focus(dialog);
    }
    StackedDialogCleanup {
        opener,
        dialog_focused: dialog.is_some(),
    }
}

/// The cleanup `openStackedDialog` returns.
pub fn close_stacked_dialog(doc: &mut DocumentState, cleanup: &StackedDialogCleanup) {
    let Some(opener) = &cleanup.opener else {
        return;
    };
    let connected = doc
        .element(opener)
        .map(|element| element.connected)
        .unwrap_or(false);
    if !connected {
        return;
    }
    // `typeof focusable.focus === "function"`: a detached or non-focusable
    // opener is left alone.
    doc.focus(opener);
}

/// `focusModalPanel(doc, panel, restoreTextEntry)`: the opener outside the
/// panel is remembered, the panel focused when nothing inside has focus, and
/// the cleanup gives focus back only when it is still on the panel or fell to
/// the page, and (with `restoreTextEntry: false`) the opener is not a text
/// element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModalPanelCleanup {
    pub opener: Option<String>,
    pub panel: Option<String>,
    pub restore_text_entry: bool,
}

pub fn focus_modal_panel(
    doc: &mut DocumentState,
    panel: Option<&str>,
    restore_text_entry: bool,
) -> ModalPanelCleanup {
    let active = doc.active_element.clone();
    let inside = doc.contains(panel, active.as_deref());
    let opener = match &active {
        Some(active)
            if !doc.is_body(Some(active)) && !inside && active != panel.unwrap_or("") =>
        {
            Some(active.clone())
        }
        _ => None,
    };
    if let Some(panel) = panel {
        if !inside {
            doc.focus(panel);
            if doc.active_element.as_deref() != Some(panel) && doc.element(panel).is_some() {
                doc.active_element = Some(panel.to_string());
                if let Some(element) = doc.element_mut(panel) {
                    element.focused = true;
                }
            }
        }
    }
    ModalPanelCleanup {
        opener,
        panel: panel.map(str::to_string),
        restore_text_entry,
    }
}

/// The cleanup `focusModalPanel` returns.
pub fn close_modal_panel(doc: &mut DocumentState, cleanup: &ModalPanelCleanup) {
    let Some(opener) = &cleanup.opener else {
        return;
    };
    let opener_state = match doc.element(opener) {
        Some(state) if state.connected => state.clone(),
        _ => return,
    };
    if !cleanup.restore_text_entry && enters_text(&opener_state) {
        return;
    }
    let now = doc.active_element.clone();
    let now_is_body = now.is_none() || doc.is_body(now.as_deref());
    let now_is_panel = now.is_some() && now == cleanup.panel;
    if !now_is_body && !now_is_panel && !doc.contains(cleanup.panel.as_deref(), now.as_deref()) {
        return;
    }
    doc.focus(opener);
}

/// `focusIfLost(doc, target)`: focuses the target only when the active element
/// is `body` (or nowhere); answers whether it moved focus.
pub fn focus_if_lost(doc: &mut DocumentState, target: Option<&str>) -> bool {
    let Some(target) = target else {
        return false;
    };
    let active = doc.active_element.clone();
    if let Some(active) = &active {
        if !doc.is_body(Some(active)) {
            return false;
        }
    }
    let before = doc.active_element.clone();
    doc.focus(target);
    doc.active_element != before
}

/// The control a change was started from, and the focus target rule of
/// `focusAfterChange`.
pub fn focus_after_change(
    doc: &mut DocumentState,
    control: Option<&str>,
    fallback: Option<&str>,
) -> bool {
    let Some(control) = control else {
        return false;
    };
    let usable = doc
        .element(control)
        .map(|element| element.connected && !element.disabled)
        .unwrap_or(false);
    let target = if usable { Some(control) } else { fallback };
    focus_if_lost(doc, target)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn document() -> DocumentState {
        let mut body = ElementState::new("body");
        body.tag_name = Some("BODY".into());
        let mut panel = ElementState::new("panel");
        panel.contains = vec!["panel-field".into()];
        let mut opener = ElementState::new("opener");
        opener.focusable = true;
        let mut dialog = ElementState::new("dialog");
        dialog.focusable = true;
        DocumentState {
            elements: vec![
                body,
                panel,
                ElementState {
                    id: "panel-field".into(),
                    connected: true,
                    focusable: true,
                    ..Default::default()
                },
                opener,
                dialog,
            ],
            active_element: Some("opener".into()),
            body: Some("body".into()),
        }
    }

    #[test]
    fn the_ime_key_code_matches_source() {
        assert_eq!(IME_PROCESS_KEY_CODE, 229);
        assert!(cancels_composition(&KeyEventState {
            is_composing: true,
            ..Default::default()
        }));
        assert!(cancels_composition(&KeyEventState {
            key_code: Some(229),
            ..Default::default()
        }));
        assert!(!cancels_composition(&KeyEventState::escape()));
    }

    #[test]
    fn the_stacked_dialog_escape_stops_always_and_closes_except_for_ime() {
        // A plain Escape: taken, stopped, prevented and closing.
        let mut event = KeyEventState::escape();
        assert!(stacked_dialog_escape_handle(&mut event));
        assert!(event.propagation_stopped);
        assert!(event.default_prevented);
        // Another key: nothing.
        let mut event = KeyEventState {
            key: "Enter".into(),
            ..Default::default()
        };
        assert!(!stacked_dialog_escape_handle(&mut event));
        assert!(!event.propagation_stopped);
        // An IME Escape: stopped, but not prevented and not closing.
        let mut event = KeyEventState {
            is_composing: true,
            ..KeyEventState::escape()
        };
        assert!(!stacked_dialog_escape_handle(&mut event));
        assert!(event.propagation_stopped);
        assert!(!event.default_prevented);
    }

    #[test]
    fn the_panel_escape_respects_earlier_handlers_and_ime() {
        let mut event = KeyEventState::escape();
        assert!(panel_escape_handle(&mut event));
        assert!(event.default_prevented);
        // Already prevented by a nearer menu: ignored.
        let mut event = KeyEventState {
            default_prevented: true,
            ..KeyEventState::escape()
        };
        assert!(!panel_escape_handle(&mut event));
        // An IME composition escape: left to the input method.
        let mut event = KeyEventState {
            is_composing: true,
            ..KeyEventState::escape()
        };
        assert!(!panel_escape_handle(&mut event));
        // Not an Escape: ignored.
        let mut event = KeyEventState {
            key: "a".into(),
            ..Default::default()
        };
        assert!(!panel_escape_handle(&mut event));
    }

    #[test]
    fn the_listener_registrations_match_source() {
        let mut registration = ListenerRegistration::default();
        let cleanup = listen_for_stacked_dialog_escape(&mut registration);
        assert_eq!(registration.capture_listeners, 1);
        assert_eq!(registration.bubble_listeners, 0);
        cleanup(&mut registration);
        assert_eq!(registration.capture_listeners, 0);

        let cleanup = listen_for_panel_escape(&mut registration);
        assert_eq!(registration.bubble_listeners, 1);
        cleanup(&mut registration);
        assert_eq!(registration.bubble_listeners, 0);
    }

    #[test]
    fn opening_and_closing_a_stacked_dialog_restores_focus() {
        let mut doc = document();
        let cleanup = open_stacked_dialog(&mut doc, Some("dialog"));
        // Focus moved to the dialog; the opener was remembered.
        assert_eq!(doc.active_element.as_deref(), Some("dialog"));
        assert_eq!(cleanup.opener.as_deref(), Some("opener"));
        // Closing returns focus to the opener.
        close_stacked_dialog(&mut doc, &cleanup);
        assert_eq!(doc.active_element.as_deref(), Some("opener"));
    }

    #[test]
    fn a_detached_opener_is_left_alone() {
        let mut doc = document();
        let cleanup = open_stacked_dialog(&mut doc, Some("dialog"));
        // The opener went away while the dialog was open.
        doc.element_mut("opener").unwrap().connected = false;
        let active_before = doc.active_element.clone();
        close_stacked_dialog(&mut doc, &cleanup);
        assert_eq!(doc.active_element, active_before);
    }

    #[test]
    fn the_modal_panel_focus_rule_matches_source() {
        // Focus outside the panel: the panel takes it, and the cleanup returns
        // it when focus is still on the panel.
        let mut doc = document();
        let cleanup = focus_modal_panel(&mut doc, Some("panel"), true);
        assert_eq!(doc.active_element.as_deref(), Some("panel"));
        assert_eq!(cleanup.opener.as_deref(), Some("opener"));
        close_modal_panel(&mut doc, &cleanup);
        assert_eq!(doc.active_element.as_deref(), Some("opener"));

        // Focus already inside the panel: no opener remembered, no focus move.
        let mut doc = document();
        doc.active_element = Some("panel-field".into());
        let cleanup = focus_modal_panel(&mut doc, Some("panel"), true);
        assert_eq!(doc.active_element.as_deref(), Some("panel-field"));
        assert_eq!(cleanup.opener, None);
    }

    #[test]
    fn the_modal_panel_cleanup_leaves_user_focus_and_respects_coarse_pointer() {
        // Focus the user put elsewhere (not the panel, not the body) stays.
        let mut doc = document();
        let cleanup = focus_modal_panel(&mut doc, Some("panel"), true);
        doc.active_element = Some("dialog".into());
        close_modal_panel(&mut doc, &cleanup);
        assert_eq!(doc.active_element.as_deref(), Some("dialog"));

        // With restoreTextEntry false, a text opener is left alone.
        let mut doc = document();
        let mut input = ElementState::new("composer");
        input.focusable = true;
        input.tag_name = Some("TEXTAREA".into());
        doc.elements.push(input);
        doc.active_element = Some("composer".into());
        let cleanup = focus_modal_panel(&mut doc, Some("panel"), false);
        close_modal_panel(&mut doc, &cleanup);
        assert_eq!(doc.active_element.as_deref(), Some("panel"));
    }

    #[test]
    fn the_text_element_rule_matches_source() {
        let mut element = ElementState::new("e");
        element.tag_name = Some("TEXTAREA".into());
        assert!(enters_text(&element));
        element.tag_name = Some("INPUT".into());
        // An input defaults to text.
        assert!(enters_text(&element));
        element.input_type = Some("password".into());
        assert!(enters_text(&element));
        // The excluded types do not raise a keyboard.
        for kind in [
            "button", "checkbox", "color", "file", "hidden", "image", "radio", "range", "reset",
            "submit",
        ] {
            element.input_type = Some(kind.to_string());
            assert!(!enters_text(&element), "{kind} is not a text field");
        }
        // Content editable counts.
        let mut element = ElementState::new("e");
        element.content_editable = true;
        assert!(enters_text(&element));
        // A plain DIV does not.
        let mut element = ElementState::new("e");
        element.tag_name = Some("DIV".into());
        assert!(!enters_text(&element));
    }

    #[test]
    fn the_focus_if_lost_rule_matches_source() {
        let mut doc = document();
        // Focus is on the opener (not body): nothing moves.
        assert!(!focus_if_lost(&mut doc, Some("dialog")));
        assert_eq!(doc.active_element.as_deref(), Some("opener"));
        // Focus fell to the body: the target takes it.
        doc.active_element = Some("body".into());
        assert!(focus_if_lost(&mut doc, Some("dialog")));
        assert_eq!(doc.active_element.as_deref(), Some("dialog"));
        // No target: false.
        assert!(!focus_if_lost(&mut doc, None));
    }

    #[test]
    fn the_focus_after_change_rule_matches_source() {
        // The control is still connected and enabled: focus goes back to it.
        let mut doc = document();
        doc.active_element = Some("body".into());
        let mut control = ElementState::new("control");
        control.focusable = true;
        doc.elements.push(control);
        assert!(focus_after_change(&mut doc, Some("control"), Some("dialog")));
        assert_eq!(doc.active_element.as_deref(), Some("control"));

        // The control is disabled still: the fallback takes the focus.
        let mut doc = document();
        doc.active_element = Some("body".into());
        let mut control = ElementState::new("control");
        control.focusable = true;
        control.disabled = true;
        doc.elements.push(control);
        assert!(focus_after_change(&mut doc, Some("control"), Some("dialog")));
        assert_eq!(doc.active_element.as_deref(), Some("dialog"));

        // A control that left the page: the fallback.
        let mut doc = document();
        doc.active_element = Some("body".into());
        let mut control = ElementState::new("control");
        control.focusable = true;
        control.connected = false;
        doc.elements.push(control);
        assert!(focus_after_change(&mut doc, Some("control"), Some("dialog")));
        assert_eq!(doc.active_element.as_deref(), Some("dialog"));

        // No control at all: nothing moves.
        let mut doc = document();
        doc.active_element = Some("body".into());
        assert!(!focus_after_change(&mut doc, None, Some("dialog")));
        assert_eq!(doc.active_element.as_deref(), Some("body"));
    }
}
