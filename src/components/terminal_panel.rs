//! Translated from pi-web components/TerminalPanel.tsx (panel core).
//!
//! One terminal tab: an xterm view fed by the terminal's event stream, the
//! header's path and status, the reconnect, theme, new and restart buttons, and
//! the touch key row.

use crate::lib::terminal_extra_keys::{apply_terminal_modifiers, TerminalModifiers};

/// The component's name.
pub const TERMINAL_PANEL_COMPONENT: &str = "TerminalPanel";

/// The panel's class and attributes.
pub const TERMINAL_PANEL_CLASS: &str = "terminal-panel";
pub const TERMINAL_PANEL_HEADER_CLASS: &str = "terminal-panel-header";
pub const TERMINAL_PANEL_PATH_CLASS: &str = "terminal-panel-path";
pub const TERMINAL_PANEL_ACTIONS_CLASS: &str = "terminal-panel-actions";
pub const TERMINAL_PANEL_ERROR_CLASS: &str = "terminal-panel-error";
pub const TERMINAL_PANEL_EXIT_CLASS: &str = "terminal-panel-exit";
pub const TERMINAL_XTERM_CLASS: &str = "terminal-xterm";
pub const TERMINAL_XTERM_HOST_CLASS: &str = "terminal-xterm-host";
pub const TERMINAL_STATUS_DOT_CLASS: &str = "terminal-status-dot";

/// The panel's status, which is also its i18n key (`terminal.${status}`) and its
/// status-dot class suffix (`is-${status}`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalStatus {
    Connecting,
    Ready,
    Exited,
    Error,
}

impl TerminalStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            TerminalStatus::Connecting => "connecting",
            TerminalStatus::Ready => "ready",
            TerminalStatus::Exited => "exited",
            TerminalStatus::Error => "error",
        }
    }

    /// `terminal.${status}`.
    pub fn key(self) -> String {
        format!("terminal.{}", self.as_str())
    }

    /// `terminal-status-dot is-${status}`.
    pub fn dot_class(self) -> String {
        format!("{} is-{}", TERMINAL_STATUS_DOT_CLASS, self.as_str())
    }
}

/// The i18n keys the header and the notices render.
pub const TERMINAL_KEY_TITLE: &str = "terminal.title";
pub const TERMINAL_KEY_RECONNECT: &str = "terminal.reconnect";
pub const TERMINAL_KEY_NEW: &str = "terminal.new";
pub const TERMINAL_KEY_RESTART: &str = "terminal.restart";
pub const TERMINAL_KEY_LIGHT_THEME: &str = "terminal.lightTheme";
pub const TERMINAL_KEY_DARK_THEME: &str = "terminal.darkTheme";
pub const TERMINAL_KEY_EXITED: &str = "terminal.exited";
pub const TERMINAL_KEY_EXIT_CODE: &str = "terminal.exitCode";

/// The xterm view's options.
pub const TERMINAL_CURSOR_BLINK: bool = true;
pub const TERMINAL_LINE_HEIGHT: f64 = 1.25;
pub const TERMINAL_SCROLLBACK: u32 = 8_000;

/// Off on purpose: xterm's screen-reader mode drops text an IME commits as
/// `insertText` (xtermjs/xterm.js#3679), and that is how a Chinese IME types its
/// punctuation; characters that go through a composition arrive either way.
/// Revisit when xterm fixes it (#5835, #6354).
pub const TERMINAL_SCREEN_READER_MODE: bool = false;

/// The columns and rows a resize sends never go below this.
pub const TERMINAL_MIN_DIMENSION: u32 = 2;

/// The fallback font family when `--font-mono` is empty.
pub const TERMINAL_FALLBACK_FONT: &str = "monospace";

/// The event stream's query: the page as `holder`, the last offset as `after`.
pub fn terminal_events_query(holder: &str, offset: Option<u64>) -> String {
    let mut query = format!("holder={}", encode_uri_component(holder));
    if let Some(offset) = offset {
        query.push_str(&format!("&after={}", offset));
    }
    query
}

/// `/api/terminal/${encodeURIComponent(id)}/events?${query}`.
pub fn terminal_events_url(id: &str, query: &str) -> String {
    format!(
        "/api/terminal/{}/events?{}",
        encode_uri_component(id),
        query
    )
}

/// `/api/terminal/${encodeURIComponent(id)}` — the GET that attaches to an
/// existing shell, the DELETE that closes it.
pub fn terminal_url(id: &str) -> String {
    format!("/api/terminal/{}", encode_uri_component(id))
}

/// `encodeURIComponent`: alphanumerics and `-_.!~*'()` stay.
fn encode_uri_component(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric()
            || matches!(byte, b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')')
        {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

/// The POST that starts a shell, and the GET that only attaches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TerminalStart {
    /// `restored || reconnectKey > 0`: never silently launch a replacement
    /// shell.
    Attach,
    /// `POST /api/terminal` with `{ id, cwd, cols, rows }`.
    Create,
}

pub fn terminal_start(restored: bool, reconnect_key: u32) -> TerminalStart {
    if restored || reconnect_key > 0 {
        TerminalStart::Attach
    } else {
        TerminalStart::Create
    }
}

/// The create request's body: `JSON.stringify({ id, cwd, cols, rows })`.
pub fn terminal_create_body(id: &str, cwd: &str, cols: u32, rows: u32) -> String {
    format!(
        "{{\"id\":{},\"cwd\":{},\"cols\":{},\"rows\":{}}}",
        json_string(id),
        json_string(cwd),
        cols,
        rows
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

/// `new URLSearchParams({ holder: pageId() })` with `after` once an offset is
/// known.
pub fn terminal_connects(
    disposed: bool,
    exited: bool,
    online: bool,
) -> bool {
    !disposed && !exited && online
}

/// `onopen`: each connection's first output is history when the tab was
/// restored, the panel reconnected, or output was already seen. A shell this
/// panel just started has had no page yet: it may still be waiting for the
/// answer (fish 4.1+ asks for the device attributes at startup), so its first
/// output is answered.
pub fn terminal_awaiting_history(
    restored: bool,
    reconnect_key: u32,
    has_offset: bool,
) -> bool {
    restored || reconnect_key > 0 || has_offset
}

/// What an event from the stream does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalEventAction {
    /// `type === "output"` with `reset`: `terminal.reset()`.
    Reset,
    /// A stale offset: `event.offset <= offset`, so it is dropped.
    Drop,
    /// Output to draw, answered when history is being drawn.
    Output,
    /// `exit` or `ended`: the shell is gone.
    Exited { exit_code: Option<i64> },
}

/// The stream's events, routed.
pub fn terminal_event_action(
    event_type: &str,
    reset: bool,
    offset: Option<u64>,
    event_offset: u64,
    exit_code: Option<i64>,
) -> TerminalEventAction {
    if event_type == "output" {
        if reset {
            return TerminalEventAction::Reset;
        }
        if let Some(offset) = offset {
            if event_offset <= offset {
                return TerminalEventAction::Drop;
            }
        }
        return TerminalEventAction::Output;
    }
    // `event.type === "exit" ? event.exitCode : null` — an `ended` stream has no
    // exit code.
    TerminalEventAction::Exited {
        exit_code: if event_type == "exit" { exit_code } else { None },
    }
}

/// `onerror`: the stream's ready state decides whether it is retrying or dead.
pub fn terminal_error_status(ready_state_closed: bool) -> TerminalStatus {
    if ready_state_closed {
        TerminalStatus::Error
    } else {
        TerminalStatus::Connecting
    }
}

/// `pagehide`, `offline` and a close: stop reading, and say so unless the shell
/// already exited or input had failed.
pub fn terminal_page_hide_status(exited: bool, input_failed: bool) -> Option<TerminalStatus> {
    if !exited && !input_failed {
        Some(TerminalStatus::Connecting)
    } else {
        None
    }
}

/// `pageshow`: only a page restored from the back/forward cache reconnects.
pub fn terminal_page_show_reconnects(persisted: bool) -> bool {
    persisted
}

/// Input is sent only while connected, before an exit, and while history is not
/// being drawn.
pub fn terminal_sends_input(
    connected: bool,
    exited: bool,
    input_failed: bool,
    drawing_history: bool,
) -> bool {
    connected && !exited && !input_failed && !drawing_history
}

/// A resize reaches the shell only while connected and healthy.
pub fn terminal_sends_resize(connected: bool, exited: bool, input_failed: bool) -> bool {
    connected && !exited && !input_failed
}

/// `Math.max(2, cols)` / `Math.max(2, rows)`.
pub fn terminal_resize_dimension(value: u32) -> u32 {
    value.max(TERMINAL_MIN_DIMENSION)
}

/// `fitAndResize` returns early for a container with no size.
pub fn terminal_fits(offset_width: f64, offset_height: f64) -> bool {
    offset_width != 0.0 && offset_height != 0.0
}

/// The custom key handler: `if (event.type !== "keydown") return true`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalKeyDecision {
    /// The browser handles it.
    Allow,
    /// Paste: xterm must not also handle it.
    BlockPaste,
    /// Copy with a selection: the page copies, not xterm.
    BlockCopy,
}

pub fn terminal_key_decision(
    event_type: &str,
    key: &str,
    ctrl_or_meta: bool,
    has_selection: bool,
) -> TerminalKeyDecision {
    if event_type != "keydown" {
        return TerminalKeyDecision::Allow;
    }
    let key = key.to_lowercase();
    if ctrl_or_meta && key == "v" {
        return TerminalKeyDecision::BlockPaste;
    }
    if ctrl_or_meta && key == "c" && has_selection {
        return TerminalKeyDecision::BlockCopy;
    }
    TerminalKeyDecision::Allow
}

/// `shouldAutofocusTerminal()`: on touch devices a real tap focuses xterm and
/// opens the software keyboard; programmatic focus can leave iOS focused
/// without showing its keyboard.
pub fn terminal_should_autofocus(pointer_fine: bool) -> bool {
    pointer_fine
}

/// The touch key row's paste key is offered only when the clipboard is readable.
pub fn terminal_offers_paste(can_read_clipboard: bool) -> bool {
    can_read_clipboard
}

/// An extra key's bytes: the key's sequence with the one-shot modifiers, sent
/// through xterm's `input(sequence, true)`.
pub fn terminal_extra_key_input(
    sequence: &str,
    modifiers: TerminalModifiers,
) -> String {
    // The sequence already carries the modifiers; this is the typed-character
    // path (`applyTerminalModifiers`) for the keys that are a plain character.
    apply_terminal_modifiers(sequence, modifiers)
}

/// `theme === "dark" ? "light" : "dark"`.
pub fn terminal_next_theme(theme: &str) -> &'static str {
    if theme == "dark" {
        "light"
    } else {
        "dark"
    }
}

/// The theme button's key for the theme it switches to.
pub fn terminal_theme_key(next_theme: &str) -> &'static str {
    if next_theme == "light" {
        TERMINAL_KEY_LIGHT_THEME
    } else {
        TERMINAL_KEY_DARK_THEME
    }
}

/// The exit notice's key: `exitCode === null ? terminal.exited :
/// terminal.exitCode`.
pub fn terminal_exit_key(exit_code: Option<i64>) -> &'static str {
    if exit_code.is_none() {
        TERMINAL_KEY_EXITED
    } else {
        TERMINAL_KEY_EXIT_CODE
    }
}

/// The font the terminal draws with: `--font-mono`, trimmed, else `monospace`.
pub fn terminal_font_family(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        TERMINAL_FALLBACK_FONT.to_string()
    } else {
        trimmed.to_string()
    }
}

/// The close path: wait for the start, stop the writer, then DELETE with
/// `keepalive: true`, and report closed or the error.
pub fn terminal_close_request() -> (&'static str, bool) {
    ("DELETE", true)
}

/// The header's icons, as attribute strings.
pub const TERMINAL_RECONNECT_PATH: &str =
    "M10 13a5 5 0 0 0 7 0l3-3a5 5 0 0 0-7-7l-2 2M14 11a5 5 0 0 0-7 0l-3 3a5 5 0 0 0 7 7l2-2";
pub const TERMINAL_LIGHT_ICON_PATH: &str =
    "M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41";
pub const TERMINAL_NEW_ICON_PATH: &str = "M12 5v14M5 12h14";
pub const TERMINAL_RESTART_ICON_PATH: &str = "M20 11a8 8 0 1 0-2.34 5.66";
pub const TERMINAL_RESTART_ICON_POLYLINE: &str = "20 4 20 11 13 11";
pub const TERMINAL_ICON_SIZE: f64 = 14.0;
pub const TERMINAL_ICON_STROKE_WIDTH: f64 = 2.0;

// TODO(untranslated): the JSX tree, xterm's `Terminal`/`FitAddon`,
// `EventSource`, `ResizeObserver`, `navigator.clipboard`,
// `createTerminalWriter`/`terminalRequest` (lib/terminal-client),
// `attachTouchPaste`/`keepPasteOutOfTextarea` (lib/terminal-touch-paste),
// `shortenPath` (lib/display-path), `trackEventSource`/`pageId`
// (lib/page-debug), `useChatAppearance`/`useTerminalTheme`/
// `subscribeFontPreferences` and `readFontWeight` — DOM, xterm and React
// effects are not translated here.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn terminal_panel_matches_source() {
        assert_eq!(TERMINAL_PANEL_COMPONENT, "TerminalPanel");
        assert_eq!(TERMINAL_PANEL_CLASS, "terminal-panel");
        assert_eq!(TERMINAL_LINE_HEIGHT, 1.25);
        assert_eq!(TERMINAL_SCROLLBACK, 8_000);
        assert!(!TERMINAL_SCREEN_READER_MODE);
        assert!(TERMINAL_CURSOR_BLINK);
    }
    #[test]
    fn urls() {
        assert_eq!(terminal_url("a b"), "/api/terminal/a%20b");
        assert_eq!(
            terminal_events_query("page-1", Some(42)),
            "holder=page-1&after=42"
        );
        assert_eq!(terminal_events_query("page-1", None), "holder=page-1");
        assert_eq!(
            terminal_events_url("t1", "holder=p&after=7"),
            "/api/terminal/t1/events?holder=p&after=7"
        );
        assert_eq!(
            terminal_create_body("t1", "/work", 80, 24),
            "{\"id\":\"t1\",\"cwd\":\"/work\",\"cols\":80,\"rows\":24}"
        );
        assert_eq!(
            terminal_create_body("t", "C:\\a\"b", 1, 2),
            "{\"id\":\"t\",\"cwd\":\"C:\\\\a\\\"b\",\"cols\":1,\"rows\":2}"
        );
    }
    #[test]
    fn start_and_connection() {
        assert_eq!(terminal_start(true, 0), TerminalStart::Attach);
        assert_eq!(terminal_start(false, 1), TerminalStart::Attach);
        assert_eq!(terminal_start(false, 0), TerminalStart::Create);
        assert!(terminal_connects(true, false, true));
        assert!(!terminal_connects(true, false, false));
        assert!(!terminal_connects(true, true, true));
        assert!(!terminal_awaiting_history(false, 0, false));
        assert!(terminal_awaiting_history(true, 0, false));
        assert!(terminal_awaiting_history(false, 1, false));
        assert!(terminal_awaiting_history(false, 0, true));
    }
    #[test]
    fn events() {
        assert_eq!(
            terminal_event_action("output", true, Some(5), 1, None),
            TerminalEventAction::Reset
        );
        assert_eq!(
            terminal_event_action("output", false, Some(5), 5, None),
            TerminalEventAction::Drop
        );
        assert_eq!(
            terminal_event_action("output", false, Some(5), 6, None),
            TerminalEventAction::Output
        );
        assert_eq!(
            terminal_event_action("output", false, None, 1, None),
            TerminalEventAction::Output
        );
        assert_eq!(
            terminal_event_action("exit", false, None, 1, Some(3)),
            TerminalEventAction::Exited { exit_code: Some(3) }
        );
        // An `ended` stream carries no exit code.
        assert_eq!(
            terminal_event_action("ended", false, None, 1, Some(3)),
            TerminalEventAction::Exited { exit_code: None }
        );
        assert_eq!(terminal_error_status(true), TerminalStatus::Error);
        assert_eq!(terminal_error_status(false), TerminalStatus::Connecting);
        assert_eq!(
            terminal_page_hide_status(false, false),
            Some(TerminalStatus::Connecting)
        );
        assert_eq!(terminal_page_hide_status(true, false), None);
        assert_eq!(terminal_page_hide_status(false, true), None);
        assert!(terminal_page_show_reconnects(true));
        assert!(!terminal_page_show_reconnects(false));
    }
    #[test]
    fn input_gates() {
        assert!(terminal_sends_input(true, false, false, false));
        assert!(!terminal_sends_input(false, false, false, false));
        assert!(!terminal_sends_input(true, true, false, false));
        assert!(!terminal_sends_input(true, false, true, false));
        assert!(!terminal_sends_input(true, false, false, true));
        assert!(terminal_sends_resize(true, false, false));
        assert!(!terminal_sends_resize(true, false, true));
        assert_eq!(terminal_resize_dimension(0), 2);
        assert_eq!(terminal_resize_dimension(80), 80);
        assert!(terminal_fits(100.0, 100.0));
        assert!(!terminal_fits(0.0, 100.0));
    }
    #[test]
    fn keys() {
        assert_eq!(
            terminal_key_decision("keydown", "v", true, false),
            TerminalKeyDecision::BlockPaste
        );
        assert_eq!(
            terminal_key_decision("keydown", "V", true, false),
            TerminalKeyDecision::BlockPaste
        );
        assert_eq!(
            terminal_key_decision("keydown", "c", true, true),
            TerminalKeyDecision::BlockCopy
        );
        assert_eq!(
            terminal_key_decision("keydown", "c", true, false),
            TerminalKeyDecision::Allow
        );
        assert_eq!(
            terminal_key_decision("keyup", "v", true, false),
            TerminalKeyDecision::Allow
        );
        assert!(terminal_should_autofocus(true));
        assert!(!terminal_should_autofocus(false));
        assert!(terminal_offers_paste(true));
    }
    #[test]
    fn statuses_themes_and_fonts() {
        assert_eq!(TerminalStatus::Error.as_str(), "error");
        assert_eq!(TerminalStatus::Ready.key(), "terminal.ready");
        assert_eq!(
            TerminalStatus::Connecting.dot_class(),
            "terminal-status-dot is-connecting"
        );
        assert_eq!(terminal_next_theme("dark"), "light");
        assert_eq!(terminal_next_theme("light"), "dark");
        assert_eq!(terminal_theme_key("light"), "terminal.lightTheme");
        assert_eq!(terminal_theme_key("dark"), "terminal.darkTheme");
        assert_eq!(terminal_exit_key(None), "terminal.exited");
        assert_eq!(terminal_exit_key(Some(1)), "terminal.exitCode");
        assert_eq!(terminal_font_family("  "), "monospace");
        assert_eq!(terminal_font_family(" Fira Code "), "Fira Code");
        assert_eq!(terminal_close_request(), ("DELETE", true));
        assert_eq!(TERMINAL_MIN_DIMENSION, 2);
        assert_eq!(TERMINAL_ICON_SIZE, 14.0);
        assert_eq!(TERMINAL_ICON_STROKE_WIDTH, 2.0);
    }
}
