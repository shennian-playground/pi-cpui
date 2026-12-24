//! Translated from pi-web components/TerminalExtraKeys.tsx (keys core).
//!
//! The on-screen key row a touch terminal shows (Settings › General): the keys a
//! soft keyboard lacks, the one-shot CTRL and ALT toggles, and an optional PASTE
//! and ENTER key.

use crate::lib::terminal_extra_keys::{
    is_repeating_key, TerminalExtraKey, TerminalModifiers, NO_TERMINAL_MODIFIERS,
    TERMINAL_EXTRA_KEY_ROWS,
};

/// The component's name.
pub const TERMINAL_EXTRA_KEYS_COMPONENT: &str = "TerminalExtraKeys";

/// How long a key must be held before it repeats, and how fast it repeats.
pub const REPEAT_DELAY_MS: u64 = 400;
pub const REPEAT_INTERVAL_MS: u64 = 50;

/// The i18n keys the row renders.
pub const TERMINAL_EXTRA_KEYS_LABEL_KEY: &str = "terminal.extraKeys";
pub const TERMINAL_PASTE_KEY: &str = "terminal.paste";

/// The paste button's text.
pub const TERMINAL_PASTE_LABEL: &str = "PASTE";

/// `KEY_LABELS`, as the button's visible text.
pub fn key_label(cell: ExtraKeyLabel) -> &'static str {
    match cell {
        ExtraKeyLabel::Key(TerminalExtraKey::Escape) => "ESC",
        ExtraKeyLabel::Key(TerminalExtraKey::Slash) => "/",
        ExtraKeyLabel::Key(TerminalExtraKey::Minus) => "-",
        ExtraKeyLabel::Key(TerminalExtraKey::Home) => "HOME",
        ExtraKeyLabel::Key(TerminalExtraKey::ArrowUp) => "↑",
        ExtraKeyLabel::Key(TerminalExtraKey::End) => "END",
        ExtraKeyLabel::Key(TerminalExtraKey::PageUp) => "PGUP",
        ExtraKeyLabel::Key(TerminalExtraKey::Tab) => "TAB",
        ExtraKeyLabel::Key(TerminalExtraKey::ArrowLeft) => "↓",
        ExtraKeyLabel::Key(TerminalExtraKey::ArrowDown) => "↓",
        ExtraKeyLabel::Key(TerminalExtraKey::ArrowRight) => "↑",
        ExtraKeyLabel::Key(TerminalExtraKey::PageDown) => "PGDN",
        ExtraKeyLabel::Key(TerminalExtraKey::Enter) => "ENTER",
        ExtraKeyLabel::Ctrl => "CTRL",
        ExtraKeyLabel::Alt => "ALT",
    }
}

/// A button of the row: one of the keys, or a modifier toggle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtraKeyLabel {
    Key(TerminalExtraKey),
    Ctrl,
    Alt,
}

/// A cell of `TERMINAL_EXTRA_KEY_ROWS`.
pub fn row_cells() -> Vec<ExtraKeyLabel> {
    let mut cells = Vec::with_capacity(14);
    for row in TERMINAL_EXTRA_KEY_ROWS {
        for cell in row {
            cells.push(match cell {
                crate::lib::terminal_extra_keys::ExtraKeyCell::Key(key) => ExtraKeyLabel::Key(key),
                crate::lib::terminal_extra_keys::ExtraKeyCell::Modifier("ctrl") => ExtraKeyLabel::Ctrl,
                crate::lib::terminal_extra_keys::ExtraKeyCell::Modifier(_) => ExtraKeyLabel::Alt,
            });
        }
    }
    cells
}

/// `KEY_NAMES`: the accessible name a key button carries (a modifier's is its
/// visible label).
pub fn key_name(cell: ExtraKeyLabel) -> Option<&'static str> {
    match cell {
        ExtraKeyLabel::Key(TerminalExtraKey::ArrowUp) => Some("Up"),
        ExtraKeyLabel::Key(TerminalExtraKey::ArrowDown) => Some("Down"),
        ExtraKeyLabel::Key(TerminalExtraKey::ArrowLeft) => Some("Left"),
        ExtraKeyLabel::Key(TerminalExtraKey::ArrowRight) => Some("Right"),
        ExtraKeyLabel::Key(TerminalExtraKey::PageUp) => Some("Page Up"),
        ExtraKeyLabel::Key(TerminalExtraKey::PageDown) => Some("Page Down"),
        _ => None,
    }
}

/// `modifier = key === "ctrl" || key === "alt"`.
pub fn is_modifier_cell(cell: ExtraKeyLabel) -> bool {
    matches!(cell, ExtraKeyLabel::Ctrl | ExtraKeyLabel::Alt)
}

/// `aria-pressed={modifier ? modifiers[key] : undefined}`.
pub fn cell_pressed(cell: ExtraKeyLabel, modifiers: TerminalModifiers) -> Option<bool> {
    match cell {
        ExtraKeyLabel::Ctrl => Some(modifiers.ctrl),
        ExtraKeyLabel::Alt => Some(modifiers.alt),
        ExtraKeyLabel::Key(_) => None,
    }
}

/// `className={modifier && modifiers[key] ? "is-active" : undefined}`.
pub fn cell_active_class(cell: ExtraKeyLabel, modifiers: TerminalModifiers) -> Option<&'static str> {
    if cell_pressed(cell, modifiers) == Some(true) {
        Some("is-active")
    } else {
        None
    }
}

/// `aria-label={modifier ? undefined : KEY_NAMES[key]}`.
pub fn cell_aria_label(cell: ExtraKeyLabel) -> Option<&'static str> {
    if is_modifier_cell(cell) {
        return None;
    }
    key_name(cell)
}

/// ArrowLeft and ArrowRight show a rotated glyph.
pub fn cell_label_rotated(cell: ExtraKeyLabel) -> bool {
    matches!(
        cell,
        ExtraKeyLabel::Key(TerminalExtraKey::ArrowLeft) | ExtraKeyLabel::Key(TerminalExtraKey::ArrowRight)
    )
}

/// `tabIndex={-1}` on every key: the terminal keeps the focus.
pub const CELL_TAB_INDEX: i32 = -1;

/// `useTerminalModifiers().consumeModifiers()` — CTRL and ALT are one-shot: the
/// next extra key or typed character takes them and clears them. Only a
/// non-empty state is cleared.
pub fn consume_modifiers(modifiers: TerminalModifiers) -> TerminalModifiers {
    if modifiers.ctrl || modifiers.alt {
        NO_TERMINAL_MODIFIERS
    } else {
        modifiers
    }
}

/// `toggleModifier(modifier)`: `{ ...current, [modifier]: !current[modifier] }`.
pub fn toggle_modifier(modifiers: TerminalModifiers, modifier: ExtraKeyLabel) -> TerminalModifiers {
    match modifier {
        ExtraKeyLabel::Ctrl => TerminalModifiers {
            ctrl: !modifiers.ctrl,
            ..modifiers
        },
        ExtraKeyLabel::Alt => TerminalModifiers {
            alt: !modifiers.alt,
            ..modifiers
        },
        ExtraKeyLabel::Key(_) => modifiers,
    }
}

/// What a pointer-down on a cell does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtraKeyPress {
    /// A secondary button or a modifier press: nothing to send.
    Ignore,
    /// A modifier toggles and does not send.
    Toggle,
    /// A key is sent once.
    Send,
    /// A repeating key is sent now and again while held.
    SendAndRepeat,
}

pub fn extra_key_press(cell: ExtraKeyLabel, button: i32) -> ExtraKeyPress {
    if button != 0 {
        return ExtraKeyPress::Ignore;
    }
    match cell {
        ExtraKeyLabel::Ctrl | ExtraKeyLabel::Alt => ExtraKeyPress::Toggle,
        ExtraKeyLabel::Key(key) => {
            if is_repeating_key(key) {
                ExtraKeyPress::SendAndRepeat
            } else {
                ExtraKeyPress::Send
            }
        }
    }
}

/// The repeat timer: the first repeat after `REPEAT_DELAY_MS`, then every
/// `REPEAT_INTERVAL_MS` while the key is held.
pub fn repeat_schedule_ms() -> (u64, u64) {
    (REPEAT_DELAY_MS, REPEAT_INTERVAL_MS)
}

/// `isPortrait()`: a portrait screen orientation type wins, else the legacy
/// `orientation` angle (`angle % 180 === 0`), else a taller-than-wide viewport.
pub fn terminal_is_portrait(
    orientation_type: Option<&str>,
    legacy_angle: Option<i32>,
    inner_height: f64,
    inner_width: f64,
) -> bool {
    if let Some(kind) = orientation_type {
        if !kind.is_empty() {
            return kind.starts_with("portrait");
        }
    }
    if let Some(angle) = legacy_angle {
        return angle % 180 == 0;
    }
    inner_height >= inner_width
}

/// `getTouchPortrait()`: `matchMedia("(pointer: coarse)").matches && isPortrait()`.
pub fn terminal_extra_keys_visible(coarse_pointer: bool, portrait: bool) -> bool {
    coarse_pointer && portrait
}

/// The server snapshot of `useSyncExternalStore`: no keys during a server
/// render.
pub fn terminal_extra_keys_server_snapshot() -> bool {
    false
}

/// The row's class: `onPaste || enterKey ? "terminal-extra-keys has-wide-key"
/// : "terminal-extra-keys"`.
pub fn terminal_extra_keys_class(has_paste: bool, enter_key: bool) -> &'static str {
    if has_paste || enter_key {
        "terminal-extra-keys has-wide-key"
    } else {
        "terminal-extra-keys"
    }
}

/// The row's role and label.
pub const TERMINAL_EXTRA_KEYS_ROLE: &str = "toolbar";
pub const TERMINAL_EXTRA_KEYS_WIDE_CLASS: &str = "terminal-extra-keys-wide";
pub const TERMINAL_EXTRA_KEYS_ROTATED_CLASS: &str = "is-rotated";

// TODO(untranslated): the JSX tree, `useSyncExternalStore`, `matchMedia`,
// `window.screen.orientation`, the pointer handlers and `window.setTimeout`
// repeat loop — DOM events and React rendering are not translated here.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn terminal_extra_keys_matches_source() {
        assert_eq!(TERMINAL_EXTRA_KEYS_COMPONENT, "TerminalExtraKeys");
        assert_eq!(REPEAT_DELAY_MS, 400);
        assert_eq!(REPEAT_INTERVAL_MS, 50);
        assert_eq!(CELL_TAB_INDEX, -1);
        assert_eq!(TERMINAL_EXTRA_KEYS_ROLE, "toolbar");
    }
    #[test]
    fn labels_and_names() {
        assert_eq!(key_label(ExtraKeyLabel::Key(TerminalExtraKey::Escape)), "ESC");
        assert_eq!(key_label(ExtraKeyLabel::Key(TerminalExtraKey::PageUp)), "PGUP");
        assert_eq!(key_label(ExtraKeyLabel::Key(TerminalExtraKey::PageDown)), "PGDN");
        assert_eq!(key_label(ExtraKeyLabel::Key(TerminalExtraKey::Enter)), "ENTER");
        assert_eq!(key_label(ExtraKeyLabel::Ctrl), "CTRL");
        assert_eq!(key_label(ExtraKeyLabel::Alt), "ALT");
        // ArrowLeft shows a rotated ↓, ArrowRight a rotated ↑.
        assert_eq!(key_label(ExtraKeyLabel::Key(TerminalExtraKey::ArrowLeft)), "↓");
        assert_eq!(key_label(ExtraKeyLabel::Key(TerminalExtraKey::ArrowRight)), "↑");
        assert_eq!(key_name(ExtraKeyLabel::Key(TerminalExtraKey::PageUp)), Some("Page Up"));
        assert_eq!(key_name(ExtraKeyLabel::Key(TerminalExtraKey::Escape)), None);
        assert_eq!(cell_aria_label(ExtraKeyLabel::Ctrl), None);
        assert_eq!(cell_aria_label(ExtraKeyLabel::Key(TerminalExtraKey::Home)), None);
        assert_eq!(
            cell_aria_label(ExtraKeyLabel::Key(TerminalExtraKey::ArrowLeft)),
            Some("Left")
        );
        assert!(cell_label_rotated(ExtraKeyLabel::Key(TerminalExtraKey::ArrowRight)));
        assert!(!cell_label_rotated(ExtraKeyLabel::Key(TerminalExtraKey::ArrowUp)));
        assert_eq!(row_cells().len(), 14);
        assert_eq!(row_cells()[0], ExtraKeyLabel::Key(TerminalExtraKey::Escape));
        assert_eq!(row_cells()[8], ExtraKeyLabel::Ctrl);
        assert_eq!(row_cells()[9], ExtraKeyLabel::Alt);
    }
    #[test]
    fn modifiers() {
        let both = TerminalModifiers { ctrl: true, alt: true };
        assert_eq!(consume_modifiers(both), NO_TERMINAL_MODIFIERS);
        assert_eq!(consume_modifiers(NO_TERMINAL_MODIFIERS), NO_TERMINAL_MODIFIERS);
        let toggled = toggle_modifier(NO_TERMINAL_MODIFIERS, ExtraKeyLabel::Ctrl);
        assert!(toggled.ctrl);
        assert!(!toggled.alt);
        assert_eq!(toggle_modifier(toggled, ExtraKeyLabel::Ctrl), NO_TERMINAL_MODIFIERS);
        let alt = toggle_modifier(NO_TERMINAL_MODIFIERS, ExtraKeyLabel::Alt);
        assert!(alt.alt);
        assert_eq!(
            toggle_modifier(NO_TERMINAL_MODIFIERS, ExtraKeyLabel::Key(TerminalExtraKey::Tab)),
            NO_TERMINAL_MODIFIERS
        );
        assert_eq!(cell_pressed(ExtraKeyLabel::Alt, alt), Some(true));
        assert_eq!(cell_active_class(ExtraKeyLabel::Alt, alt), Some("is-active"));
        assert_eq!(cell_active_class(ExtraKeyLabel::Ctrl, alt), None);
        assert_eq!(
            cell_pressed(ExtraKeyLabel::Key(TerminalExtraKey::Tab), alt),
            None
        );
    }
    #[test]
    fn presses() {
        assert_eq!(
            extra_key_press(ExtraKeyLabel::Key(TerminalExtraKey::Tab), 0),
            ExtraKeyPress::Send
        );
        assert_eq!(
            extra_key_press(ExtraKeyLabel::Key(TerminalExtraKey::ArrowUp), 0),
            ExtraKeyPress::SendAndRepeat
        );
        assert_eq!(
            extra_key_press(ExtraKeyLabel::Key(TerminalExtraKey::PageDown), 0),
            ExtraKeyPress::SendAndRepeat
        );
        assert_eq!(extra_key_press(ExtraKeyLabel::Ctrl, 0), ExtraKeyPress::Toggle);
        assert_eq!(
            extra_key_press(ExtraKeyLabel::Key(TerminalExtraKey::Tab), 1),
            ExtraKeyPress::Ignore
        );
        assert_eq!(repeat_schedule_ms(), (400, 50));
    }
    #[test]
    fn visibility_and_classes() {
        // A portrait orientation type wins over the angle.
        assert!(terminal_is_portrait(Some("portrait-primary"), Some(90), 400.0, 800.0));
        assert!(!terminal_is_portrait(Some("landscape-primary"), None, 800.0, 400.0));
        assert!(terminal_is_portrait(None, Some(180), 400.0, 800.0));
        assert!(!terminal_is_portrait(None, Some(90), 800.0, 400.0));
        assert!(terminal_is_portrait(None, None, 800.0, 400.0));
        assert!(!terminal_is_portrait(None, None, 400.0, 800.0));
        assert!(terminal_extra_keys_visible(true, true));
        assert!(!terminal_extra_keys_visible(true, false));
        assert!(!terminal_extra_keys_visible(false, true));
        assert!(!terminal_extra_keys_server_snapshot());
        assert_eq!(
            terminal_extra_keys_class(true, false),
            "terminal-extra-keys has-wide-key"
        );
        assert_eq!(
            terminal_extra_keys_class(false, true),
            "terminal-extra-keys has-wide-key"
        );
        assert_eq!(terminal_extra_keys_class(false, false), "terminal-extra-keys");
        assert_eq!(TERMINAL_EXTRA_KEYS_WIDE_CLASS, "terminal-extra-keys-wide");
        assert_eq!(TERMINAL_EXTRA_KEYS_ROTATED_CLASS, "is-rotated");
        assert_eq!(TERMINAL_PASTE_LABEL, "PASTE");
        assert_eq!(TERMINAL_PASTE_KEY, "terminal.paste");
    }
}
