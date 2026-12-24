//! Translated from pi-web components/QuoteSelectionPopover.tsx (popover core),
//! with lib/quoted-selection.ts's pure helpers it builds on.
//!
//! The selected-text popover (Settings › General). Its state lives here, not in
//! ChatWindow: a selection made or cleared re-renders this popover alone, never
//! the transcript, whose render grows with every loaded turn.

/// The component's name.
pub const QUOTE_SELECTION_POPOVER_COMPONENT: &str = "QuoteSelectionPopover";

/// `buildQuotedSelection(text)` — every line quoted, then a blank line.
pub fn build_quoted_selection(text: &str) -> String {
    let quote = text
        .trim()
        .split('\n')
        .map(|line| format!("> {}", line))
        .collect::<Vec<String>>()
        .join("\n");
    format!("{}\n\n", quote)
}

/// `quoteSeparator(before)` — what goes before a quote inserted after `before`,
/// so the quote starts a paragraph of its own.
pub fn quote_separator(before: &str) -> &'static str {
    if before.trim().is_empty() || before.ends_with("\n\n") {
        ""
    } else if before.ends_with('\n') {
        "\n"
    } else {
        "\n\n"
    }
}

/// `isQuoteKey(event)`: `q`/`Q` without Ctrl, Meta, Alt or repeat, and not typed
/// into a field.
pub fn is_quote_key(
    key: &str,
    ctrl: bool,
    meta: bool,
    alt: bool,
    repeat: bool,
    target_is_editable: bool,
) -> bool {
    if key != "q" && key != "Q" {
        return false;
    }
    if ctrl || meta || alt || repeat {
        return false;
    }
    !target_is_editable
}

/// What a pointer-up in the transcript offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuoteCapture {
    /// The popover shows this text.
    Offer,
    /// Nothing is offered, so any open popover closes.
    Close,
}

/// `root.contains(event.target)`.
pub fn quote_pointer_inside(root_contains_target: bool) -> bool {
    root_contains_target
}

/// The capture rule: the pointer is inside the transcript, the selection is not
/// collapsed, its common ancestor is inside the transcript too, and its text is
/// not blank.
pub fn quote_capture_decision(
    root_contains_target: bool,
    has_selection: bool,
    collapsed: bool,
    range_inside_root: bool,
    text_blank: bool,
) -> QuoteCapture {
    if !root_contains_target {
        return QuoteCapture::Close;
    }
    if !has_selection || collapsed || !range_inside_root {
        return QuoteCapture::Close;
    }
    if text_blank {
        return QuoteCapture::Close;
    }
    QuoteCapture::Offer
}

/// The offset the popover starts at:
/// `top = Math.min(innerHeight - 44, rect.bottom + 8)`,
/// `left = Math.max(64, Math.min(innerWidth - 64, rect.left + rect.width / 2))`.
pub fn quote_popover_position(
    inner_width: f64,
    inner_height: f64,
    rect_left: f64,
    rect_width: f64,
    rect_bottom: f64,
) -> (f64, f64) {
    let top = (inner_height - 44.0).min(rect_bottom + 8.0);
    let left = 64.0f64.max((inner_width - 64.0).min(rect_left + rect_width / 2.0));
    (top, left)
}

/// The bottom margin the popover keeps from the viewport edge.
pub const QUOTE_VIEWPORT_MARGIN: f64 = 8.0;

/// The `top` offset used when the transcript is measured.
pub const QUOTE_CAPTURE_OFFSET: f64 = 8.0;

/// The minimum `left` before clamping.
pub const QUOTE_LEFT_MARGIN: f64 = 64.0;

/// The height the popover keeps clear at the bottom of the transcript.
pub const QUOTE_BOTTOM_RESERVE: f64 = 44.0;

/// The layout clamp once the popover has a measured size: keep it inside the
/// visual viewport with an 8px margin on every side.
pub fn quote_popover_clamped_top(
    wanted_top: f64,
    viewport_top: f64,
    viewport_height: f64,
    popover_height: f64,
) -> f64 {
    (viewport_top + QUOTE_VIEWPORT_MARGIN).max(
        wanted_top.min(viewport_top + viewport_height - popover_height - QUOTE_VIEWPORT_MARGIN),
    )
}

/// The horizontal half: centred on the selection, clamped into the viewport.
pub fn quote_popover_clamped_left(
    wanted_left: f64,
    viewport_left: f64,
    viewport_width: f64,
    popover_width: f64,
) -> f64 {
    (viewport_left + QUOTE_VIEWPORT_MARGIN).max(
        (wanted_left - popover_width / 2.0)
            .min(viewport_left + viewport_width - popover_width - QUOTE_VIEWPORT_MARGIN),
    )
}

/// A keydown while a selection is offered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuoteKeyAction {
    /// `event.isComposing` — leave it to the input method.
    Ignore,
    /// `isQuoteKey` while the side-chat input is closed: quote here.
    Quote,
    /// `isQuoteKey` while the side-chat input is open: leave it alone.
    IgnoreQuote,
    /// `Escape`: close, unless a submission is running.
    Close,
    /// `Escape` while submitting: do nothing.
    IgnoreEscape,
    /// Any other key.
    Other,
}

pub fn quote_key_action(
    key: &str,
    is_composing: bool,
    is_quote_key: bool,
    quote_input_open: bool,
    submitting: bool,
) -> QuoteKeyAction {
    if is_composing {
        return QuoteKeyAction::Ignore;
    }
    if is_quote_key {
        if quote_input_open {
            return QuoteKeyAction::IgnoreQuote;
        }
        return QuoteKeyAction::Quote;
    }
    if key != "Escape" {
        return QuoteKeyAction::Other;
    }
    if !submitting {
        QuoteKeyAction::Close
    } else {
        QuoteKeyAction::IgnoreEscape
    }
}

/// `if (!quoteInputOpen && !quotePopoverRef.current?.contains(event.target)) close`.
pub fn quote_pointerdown_closes(quote_input_open: bool, popover_contains_target: bool) -> bool {
    !quote_input_open && !popover_contains_target
}

/// `quoteSelectionHere()`: `insertQuote(buildQuotedSelection(text))`, then
/// close. `removeAllRanges()` is deliberately not called afterwards — inserting
/// focuses the composer, and that focus already collapses the selection; calling
/// it also clears the composer's own selection and drops its caret to offset 0
/// (#1319).
pub fn quote_insert_text(text: &str) -> String {
    build_quoted_selection(text)
}

/// The side-chat ask's guard: `!startSideChat || quoteSubmitting ||
/// !prompt.trim() || !quotedSelection` returns without doing anything.
pub fn quote_side_chat_allowed(
    has_start_side_chat: bool,
    submitting: bool,
    prompt: &str,
    has_quoted_selection: bool,
) -> bool {
    has_start_side_chat && !submitting && !prompt.trim().is_empty() && has_quoted_selection
}

/// What the ask produced.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuoteAskOutcome {
    /// No refusal: the side chat started, so the popover closes.
    Close,
    /// A refusal: restore the prompt into the input and show the refusal.
    ShowRefusal,
    /// A thrown error: restore the prompt and show its message.
    ShowError,
}

pub fn quote_ask_outcome(refusal: Option<&str>) -> QuoteAskOutcome {
    match refusal {
        None => QuoteAskOutcome::Close,
        Some(_) => QuoteAskOutcome::ShowRefusal,
    }
}

/// `role={quoteInputOpen ? "dialog" : "toolbar"}`.
pub fn quote_popover_role(quote_input_open: bool) -> &'static str {
    if quote_input_open {
        "dialog"
    } else {
        "toolbar"
    }
}

/// The i18n keys the popover renders.
pub const QUOTE_KEY_QUOTE_SELECTION: &str = "chat.quoteSelection";
pub const QUOTE_KEY_ASK_IN_SIDE_CHAT: &str = "chat.askInSideChat";
pub const QUOTE_KEY_NEW_QUOTE_CHAT: &str = "chat.newQuoteChat";
pub const QUOTE_KEY_SELECTION_ACTIONS: &str = "chat.selectionActions";
pub const QUOTE_KEY_CLOSE: &str = "i18n.close";

/// `aria-label={t(quoteInputOpen ? "chat.newQuoteChat" : "chat.selectionActions")}`.
pub fn quote_popover_label_key(quote_input_open: bool) -> &'static str {
    if quote_input_open {
        QUOTE_KEY_NEW_QUOTE_CHAT
    } else {
        QUOTE_KEY_SELECTION_ACTIONS
    }
}

/// `title={`${t("chat.quoteSelection")} (Q)`}` and `aria-keyshortcuts="Q"`.
pub fn quote_button_title(label: &str) -> String {
    format!("{} (Q)", label)
}

pub const QUOTE_KEYS_SHORTCUT: &str = "Q";

/// The popover's fixed layout.
pub const QUOTE_POPOVER_Z_INDEX: i32 = 260;
pub const QUOTE_POPOVER_GAP: f32 = 3.0;
pub const QUOTE_POPOVER_RADIUS: f32 = 6.0;
pub const QUOTE_POPOVER_PADDING: f32 = 3.0;
pub const QUOTE_POPOVER_OPEN_PADDING: f32 = 12.0;
pub const QUOTE_POPOVER_OPEN_WIDTH: f32 = 420.0;
pub const QUOTE_POPOVER_MAX_WIDTH: &str = "calc(100vw - 16px)";
pub const QUOTE_POPOVER_MAX_HEIGHT: &str =
    "calc(var(--app-viewport-height, 100dvh) - 16px)";
pub const QUOTE_POPOVER_BORDER: &str = "1px solid var(--border)";
pub const QUOTE_POPOVER_BACKGROUND: &str = "var(--bg)";
pub const QUOTE_POPOVER_SHADOW: &str = "0 2px 10px rgba(0,0,0,0.12)";
pub const QUOTE_POPOVER_OVERFLOW_Y: &str = "auto";
pub const QUOTE_POPOVER_CLASS: &str = "motion-open-down";

/// The buttons' and input's fixed layout.
pub const QUOTE_BUTTON_HEIGHT: f32 = 35.0;
pub const QUOTE_BUTTON_FONT_SIZE: f32 = 12.0;
pub const QUOTE_BUTTON_FONT_WEIGHT: u32 = 500;
pub const QUOTE_BUTTON_PADDING: &str = "0 10px";
pub const QUOTE_BUTTON_GAP: f32 = 5.0;
pub const QUOTE_ICON_SIZE: f32 = 13.0;
pub const QUOTE_ICON_STROKE_WIDTH: f32 = 1.8;
pub const QUOTE_CLOSE_ICON_SIZE: f32 = 14.0;
pub const QUOTE_CLOSE_STROKE_WIDTH: f32 = 2.0;
pub const QUOTE_INPUT_GAP: f32 = 10.0;
pub const QUOTE_HEADER_GAP: f32 = 8.0;
pub const QUOTE_HEADER_FONT_SIZE: f32 = 12.0;
pub const QUOTE_HEADER_FONT_WEIGHT: u32 = 600;
pub const QUOTE_ERROR_FONT_SIZE: f32 = 12.0;
pub const QUOTE_ERROR_COLOR: &str = "var(--danger)";

/// The quote icon's paths (the source draws two quotation marks).
pub const QUOTE_ICON_PATHS: [&str; 2] = [
    "M16 3a2 2 0 0 0-2 2v6a2 2 0 0 0 2 2 1 1 0 0 1 1 1v1a2 2 0 0 1-2 2 1 1 0 0 0-1 1v2a1 1 0 0 0 1 1 6 6 0 0 0 6-6V5a2 2 0 0 0-2-2z",
    "M5 3a2 2 0 0 0-2 2v6a2 2 0 0 0 2 2 1 1 0 0 1 1 1v1a2 2 0 0 1-2 2 1 1 0 0 0-1 1v2a1 1 0 0 0 1 1 6 6 0 0 0 6-6V5a2 2 0 0 0-2-2z",
];

/// The side-chat button's icon path.
pub const QUOTE_SIDE_CHAT_PATH: &str = "M21 12a8 8 0 0 1-8 8H5.5a2 2 0 0 1-1.4-3.4A8 8 0 1 1 21 12z";

/// The close button's icon path.
pub const QUOTE_CLOSE_PATH: &str = "m6 6 12 12M18 6 6 18";

// TODO(untranslated): the JSX tree, `createPortal`, `useState`/`useEffect`/
// `useLayoutEffect`/`ResizeObserver`/`getBoundingClientRect`, `ChatInput` and
// `errorMessage` (lib/errors.ts) — DOM measurement and React rendering are not
// translated here.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quote_selection_popover_matches_source() {
        assert_eq!(QUOTE_SELECTION_POPOVER_COMPONENT, "QuoteSelectionPopover");
    }
    #[test]
    fn quoted_text() {
        assert_eq!(build_quoted_selection("  a\nb  "), "> a\n> b\n\n");
        assert_eq!(build_quoted_selection("a"), "> a\n\n");
        assert_eq!(quote_insert_text("a"), "> a\n\n");
        assert_eq!(quote_separator(""), "");
        assert_eq!(quote_separator("x\n\n"), "");
        assert_eq!(quote_separator("x\n"), "\n");
        assert_eq!(quote_separator("x"), "\n\n");
    }
    #[test]
    fn quote_key_rules() {
        assert!(is_quote_key("q", false, false, false, false, false));
        assert!(is_quote_key("Q", false, false, false, false, false));
        assert!(!is_quote_key("q", true, false, false, false, false));
        assert!(!is_quote_key("q", false, true, false, false, false));
        assert!(!is_quote_key("q", false, false, true, false, false));
        assert!(!is_quote_key("q", false, false, false, true, false));
        assert!(!is_quote_key("q", false, false, false, false, true));
        assert!(!is_quote_key("w", false, false, false, false, false));
    }
    #[test]
    fn capture_rules() {
        assert_eq!(quote_capture_decision(true, true, false, true, false), QuoteCapture::Offer);
        assert_eq!(quote_capture_decision(false, true, false, true, false), QuoteCapture::Close);
        assert_eq!(quote_capture_decision(true, false, false, true, false), QuoteCapture::Close);
        assert_eq!(quote_capture_decision(true, true, true, true, false), QuoteCapture::Close);
        assert_eq!(quote_capture_decision(true, true, false, false, false), QuoteCapture::Close);
        assert_eq!(quote_capture_decision(true, true, false, true, true), QuoteCapture::Close);
        assert!(!quote_pointer_inside(false));
    }
    #[test]
    fn positions() {
        assert_eq!(
            quote_popover_position(800.0, 600.0, 100.0, 50.0, 200.0),
            (208.0, 125.0)
        );
        assert_eq!(
            quote_popover_position(800.0, 600.0, 0.0, 10.0, 590.0),
            (556.0, 64.0)
        );
        // The layout clamp keeps the popover 8px inside the visual viewport.
        assert_eq!(quote_popover_clamped_top(0.0, 0.0, 600.0, 100.0), 8.0);
        assert_eq!(quote_popover_clamped_top(300.0, 0.0, 600.0, 100.0), 300.0);
        assert_eq!(quote_popover_clamped_top(580.0, 0.0, 600.0, 100.0), 492.0);
        assert_eq!(quote_popover_clamped_left(0.0, 0.0, 800.0, 100.0), 8.0);
        assert_eq!(quote_popover_clamped_left(400.0, 0.0, 800.0, 100.0), 350.0);
        assert_eq!(quote_popover_clamped_left(780.0, 0.0, 800.0, 100.0), 692.0);
        assert_eq!(QUOTE_VIEWPORT_MARGIN, 8.0);
    }
    #[test]
    fn key_actions() {
        assert_eq!(
            quote_key_action("q", true, true, false, false),
            QuoteKeyAction::Ignore
        );
        assert_eq!(
            quote_key_action("q", false, true, false, false),
            QuoteKeyAction::Quote
        );
        assert_eq!(
            quote_key_action("q", false, true, true, false),
            QuoteKeyAction::IgnoreQuote
        );
        assert_eq!(
            quote_key_action("Escape", false, false, false, false),
            QuoteKeyAction::Close
        );
        assert_eq!(
            quote_key_action("Escape", false, false, true, true),
            QuoteKeyAction::IgnoreEscape
        );
        assert_eq!(
            quote_key_action("a", false, false, false, false),
            QuoteKeyAction::Other
        );
        assert!(quote_pointerdown_closes(false, false));
        assert!(!quote_pointerdown_closes(true, false));
        assert!(!quote_pointerdown_closes(false, true));
    }
    #[test]
    fn side_chat_ask() {
        assert!(quote_side_chat_allowed(true, false, "hi", true));
        assert!(!quote_side_chat_allowed(false, false, "hi", true));
        assert!(!quote_side_chat_allowed(true, true, "hi", true));
        assert!(!quote_side_chat_allowed(true, false, "  ", true));
        assert!(!quote_side_chat_allowed(true, false, "hi", false));
        assert_eq!(quote_ask_outcome(None), QuoteAskOutcome::Close);
        assert_eq!(quote_ask_outcome(Some("no")), QuoteAskOutcome::ShowRefusal);
    }
    #[test]
    fn labels_and_layout() {
        assert_eq!(quote_popover_role(false), "toolbar");
        assert_eq!(quote_popover_role(true), "dialog");
        assert_eq!(quote_popover_label_key(false), "chat.selectionActions");
        assert_eq!(quote_popover_label_key(true), "chat.newQuoteChat");
        assert_eq!(quote_button_title("Quote"), "Quote (Q)");
        assert_eq!(QUOTE_KEYS_SHORTCUT, "Q");
        assert_eq!(QUOTE_POPOVER_Z_INDEX, 260);
        assert_eq!(QUOTE_POPOVER_GAP, 3.0);
        assert_eq!(QUOTE_POPOVER_PADDING, 3.0);
        assert_eq!(QUOTE_POPOVER_OPEN_PADDING, 12.0);
        assert_eq!(QUOTE_POPOVER_OPEN_WIDTH, 420.0);
        assert_eq!(QUOTE_BUTTON_HEIGHT, 35.0);
        assert_eq!(QUOTE_BUTTON_FONT_SIZE, 12.0);
        assert_eq!(QUOTE_BUTTON_PADDING, "0 10px");
        assert_eq!(QUOTE_ICON_SIZE, 13.0);
        assert_eq!(QUOTE_CLOSE_ICON_SIZE, 14.0);
        assert_eq!(QUOTE_INPUT_GAP, 10.0);
        assert_eq!(QUOTE_POPOVER_MAX_WIDTH, "calc(100vw - 16px)");
        assert_eq!(QUOTE_ICON_PATHS.len(), 2);
    }
}
