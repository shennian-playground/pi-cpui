//! Translated from pi-web lib/terminal-touch-paste.ts: `TOUCH_PASTE_CLASS =
//! "touch-paste"`, `TOUCH_PASTE_HELD_CLASS = "touch-paste-held"`,
//! `TOUCH_PASTE_TARGET_PX = 44` (the text box's size under the finger: Apple's
//! smallest touch target), `touchPastePosition(touch, screen)` —
//! `{ x: round(clientX - screen.left - 22), y: round(clientY - screen.top -
//! 22) }` (the CSS custom properties `--touch-paste-x`/`--touch-paste-y` are
//! set to `${x}px`/`${y}px`), `canReadClipboard()` — a `window`, `window
//! .isSecureContext`, and `navigator.clipboard.readText` being a function
//! ("reading the clipboard from a button needs a secure page (https or
//! localhost)"), plus the touch-start decision `attachTouchPaste` makes: only
//! one touch positions the box (more than one releases the held class), and
//! the release handlers are keydown, compositionstart, input, blur, and a
//! paste after a zero-delay timeout (so the menu's own paste still finds the
//! text box). The comments explain the whole trick: iOS opens its edit menu
//! only for a press on selectable text or an editable text box, xterm's
//! output is `user-select: none` and its hidden text box sits one cell wide at
//! the cursor with `opacity: 0` (WebKit suppresses its edit menu for a
//! transparent text box); on a touch screen the box is moved under the finger
//! as the touch starts and held with `!important` CSS (xterm puts it back at
//! the cursor on every cursor move), the CSS `.xterm.touch-paste` makes it
//! editable and invisible without `opacity: 0`, a drag still scrolls because
//! the touch keeps the target it started on, and the box goes back to the
//! cursor once something is typed or pasted or it loses focus. xtermjs/xterm.js
//! issue 3727 and pull request 5961 (open) fix this inside xterm.
//!
//! TODO(untranslated): the DOM (`HTMLElement.classList`, `style.setProperty`,
//! event listeners, `getBoundingClientRect`, `ClipboardEvent`,
//! `navigator.clipboard`) — the browser; the classes, the position arithmetic,
//! the touch-count decision and the secure-context check are here.

pub const MODULE: &str = "lib/terminal-touch-paste.ts";

/// The class the root gets while touch-paste is attached.
pub const TOUCH_PASTE_CLASS: &str = "touch-paste";
/// The class held while a finger is down.
pub const TOUCH_PASTE_HELD_CLASS: &str = "touch-paste-held";
/// The text box's size under the finger: Apple's smallest touch target.
pub const TOUCH_PASTE_TARGET_PX: f64 = 44.0;
/// The CSS custom properties the position is written to.
pub const TOUCH_PASTE_X_PROPERTY: &str = "--touch-paste-x";
pub const TOUCH_PASTE_Y_PROPERTY: &str = "--touch-paste-y";

/// `touchPastePosition(touch, screen)`: the box's top-left, rounded, centred
/// on the touch. JavaScript's `Math.round`.
pub fn touch_paste_position(
    client_x: f64,
    client_y: f64,
    screen_left: f64,
    screen_top: f64,
) -> (f64, f64) {
    let half = TOUCH_PASTE_TARGET_PX / 2.0;
    (
        js_round(client_x - screen_left - half),
        js_round(client_y - screen_top - half),
    )
}

/// `Math.round`: half towards positive infinity.
fn js_round(value: f64) -> f64 {
    (value + 0.5).floor()
}

/// The CSS value a position is written as: `${x}px`.
pub fn touch_paste_css_property(property: &str, x: f64, y: f64) -> (String, String) {
    let _ = property;
    (format!("{x}px"), format!("{y}px"))
}

/// What `attachTouchPaste`'s touchstart handler does for `touch_count` fingers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TouchStartDecision {
    /// More than one finger (or none): release the held class.
    Release,
    /// Exactly one finger: set the two position properties and hold.
    Hold { x: f64, y: f64 },
}

/// The touchstart decision with the screen rect passed in.
pub fn touch_start_decision(
    touch_count: usize,
    client_x: f64,
    client_y: f64,
    screen_left: f64,
    screen_top: f64,
) -> TouchStartDecision {
    if touch_count != 1 {
        return TouchStartDecision::Release;
    }
    let (x, y) = touch_paste_position(client_x, client_y, screen_left, screen_top);
    TouchStartDecision::Hold { x, y }
}

/// The events that release the held box: the textarea's `keydown`,
/// `compositionstart`, `input`, `blur`, and `paste` (after `setTimeout(...,
/// 0)` so the menu's own paste still finds the text box).
pub const RELEASE_EVENTS: [&str; 5] =
    ["keydown", "compositionstart", "input", "blur", "paste"];
/// The event that positions the box.
pub const TOUCH_START_EVENT: &str = "touchstart";
/// The delay before `paste` releases: 0 ms.
pub const PASTE_RELEASE_DELAY_MS: u64 = 0;

/// `keepPasteOutOfTextarea`'s rule: only a paste carrying `text/plain` is
/// prevented from also being inserted into the hidden text box (xterm already
/// sent it to the shell, and it would stay there — a password included — until
/// the next key).
pub fn should_prevent_paste_insertion(clipboard_types: &[String]) -> bool {
    clipboard_types.iter().any(|kind| kind == "text/plain")
}

/// `canReadClipboard()`: a window, a secure context, and a clipboard
/// `readText` function.
pub fn can_read_clipboard(
    has_window: bool,
    is_secure_context: bool,
    has_read_text: bool,
) -> bool {
    has_window && is_secure_context && has_read_text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_constants_match_source() {
        assert_eq!(TOUCH_PASTE_CLASS, "touch-paste");
        assert_eq!(TOUCH_PASTE_HELD_CLASS, "touch-paste-held");
        assert_eq!(TOUCH_PASTE_TARGET_PX, 44.0);
        assert_eq!(TOUCH_PASTE_X_PROPERTY, "--touch-paste-x");
        assert_eq!(TOUCH_PASTE_Y_PROPERTY, "--touch-paste-y");
        assert_eq!(
            RELEASE_EVENTS,
            ["keydown", "compositionstart", "input", "blur", "paste"]
        );
        assert_eq!(TOUCH_START_EVENT, "touchstart");
        assert_eq!(PASTE_RELEASE_DELAY_MS, 0);
    }

    #[test]
    fn the_position_centres_the_box_on_the_touch() {
        // half = 22.
        assert_eq!(touch_paste_position(100.0, 200.0, 0.0, 0.0), (78.0, 178.0));
        assert_eq!(touch_paste_position(100.0, 200.0, 50.0, 10.0), (28.0, 168.0));
        // Rounded like Math.round (half towards +inf).
        assert_eq!(touch_paste_position(100.4, 100.5, 22.0, 22.0), (78.0, 79.0));
        assert_eq!(touch_paste_position(99.6, 0.0, 0.0, 0.0), (78.0, -22.0));
        let (x, y) = touch_paste_css_property(TOUCH_PASTE_X_PROPERTY, 78.0, -22.0);
        assert_eq!(x, "78px");
        assert_eq!(y, "-22px");
    }

    #[test]
    fn only_a_single_touch_holds_the_box() {
        assert_eq!(
            touch_start_decision(1, 100.0, 200.0, 0.0, 0.0),
            TouchStartDecision::Hold { x: 78.0, y: 178.0 }
        );
        // Two fingers (a pinch or a drag) release.
        assert_eq!(
            touch_start_decision(2, 100.0, 200.0, 0.0, 0.0),
            TouchStartDecision::Release
        );
        assert_eq!(
            touch_start_decision(0, 100.0, 200.0, 0.0, 0.0),
            TouchStartDecision::Release
        );
    }

    #[test]
    fn the_paste_insertion_is_prevented_for_plain_text() {
        assert!(should_prevent_paste_insertion(&["text/plain".to_string()]));
        assert!(should_prevent_paste_insertion(&[
            "text/html".to_string(),
            "text/plain".to_string()
        ]));
        assert!(!should_prevent_paste_insertion(&["text/html".to_string()]));
        assert!(!should_prevent_paste_insertion(&[]));
    }

    #[test]
    fn reading_the_clipboard_needs_a_secure_page() {
        assert!(can_read_clipboard(true, true, true));
        assert!(!can_read_clipboard(false, true, true));
        assert!(!can_read_clipboard(true, false, true));
        assert!(!can_read_clipboard(true, true, false));
    }
}
