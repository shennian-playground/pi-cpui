//! Translated from pi-web components/CustomUiKeyInput.tsx: the composing
//! guards, what a key, a typed run, an IME commit and a paste each hand the
//! component, and the field's hidden layout.
//!
//! TODO(untranslated): the `<textarea>` element, its React `ref`, the
//! `queueMicrotask` on composition end and the `onFocus`/`onBlur` callbacks —
//! the decisions they carry (below) are translated; the element itself needs a
//! renderer.
//!
//! `toTerminalKeyData` and `asBracketedPaste` come from pi-web
//! `lib/terminal-input.ts`; `lib/terminal_input.rs` (another line's file) has
//! only its export list, so both are translated here from that source and
//! integration should move them to the lib and have this file call it.

pub const MODULE: &str = "components/CustomUiKeyInput.tsx";

/// The keys that have their own terminal sequences.
pub const SPECIAL_KEY_SEQUENCES: [(&str, &str); 12] = [
    ("ArrowUp", "\u{1b}[A"),
    ("ArrowDown", "\u{1b}[B"),
    ("ArrowRight", "\u{1b}[C"),
    ("ArrowLeft", "\u{1b}[D"),
    ("Home", "\u{1b}[H"),
    ("End", "\u{1b}[F"),
    ("Insert", "\u{1b}[2~"),
    ("Delete", "\u{1b}[3~"),
    ("PageUp", "\u{1b}[5~"),
    ("PageDown", "\u{1b}[6~"),
    ("Escape", "\u{1b}"),
    ("Backspace", "\u{7f}"),
];

/// Alt + an arrow: the word-motion keys pi-tui reads.
pub const ALT_ARROW_SEQUENCES: [(&str, &str); 4] = [
    ("ArrowLeft", "\u{1b}b"),
    ("ArrowRight", "\u{1b}f"),
    ("ArrowUp", "\u{1b}p"),
    ("ArrowDown", "\u{1b}n"),
];

fn special(key: &str) -> Option<&'static str> {
    SPECIAL_KEY_SEQUENCES
        .iter()
        .find(|(held, _)| *held == key)
        .map(|(_, sequence)| *sequence)
}

fn alt_arrow(key: &str) -> Option<&'static str> {
    ALT_ARROW_SEQUENCES
        .iter()
        .find(|(held, _)| *held == key)
        .map(|(_, sequence)| *sequence)
}

fn legacy_ctrl_sequence(key: &str) -> Option<String> {
    if key.chars().count() != 1 {
        return None;
    }
    if key == " " {
        return Some("\u{0}".to_string());
    }
    if key == "/" || key == "-" {
        return Some("\u{1f}".to_string());
    }
    let code = key.to_uppercase().chars().next().unwrap() as u32;
    if (64..=95).contains(&code) {
        return char::from_u32(code & 0x1f).map(|ch| ch.to_string());
    }
    if key == "?" {
        return Some("\u{7f}".to_string());
    }
    None
}

/// The key event as pi-tui would read it, or None for one the browser keeps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminalKeyEvent {
    pub key: String,
    pub alt_key: bool,
    pub ctrl_key: bool,
    pub meta_key: bool,
    pub shift_key: bool,
}

pub fn to_terminal_key_data(event: &TerminalKeyEvent) -> Option<String> {
    if event.meta_key {
        return None;
    }
    if event.ctrl_key && !event.alt_key && event.key.to_lowercase() == "v" {
        return None;
    }

    if event.ctrl_key && !event.alt_key {
        if let Some(control) = legacy_ctrl_sequence(&event.key) {
            return Some(control);
        }
    }

    let sequence = special(&event.key);
    let modifier = 1
        + if event.shift_key { 1 } else { 0 }
        + if event.alt_key { 2 } else { 0 }
        + if event.ctrl_key { 4 } else { 0 };
    let plain_alt_arrow =
        event.alt_key && !event.ctrl_key && !event.shift_key && alt_arrow(&event.key).is_some();
    if modifier > 1 && !plain_alt_arrow {
        let sequence_text = sequence.unwrap_or("");
        // `^\x1b\[[ABCDHF]$`: the last character carries the modifier.
        let bytes = sequence_text.as_bytes();
        if bytes.len() == 3
            && bytes[0] == 0x1b
            && bytes[1] == b'['
            && matches!(bytes[2], b'A' | b'B' | b'C' | b'D' | b'H' | b'F')
        {
            return Some(format!("\u{1b}[1;{modifier}{}", bytes[2] as char));
        }
        // `^\x1b\[\d+~$`: `\x1b[3;1~` style.
        if bytes.len() >= 4
            && bytes[0] == 0x1b
            && bytes[1] == b'['
            && bytes[bytes.len() - 1] == b'~'
            && bytes[2..bytes.len() - 1]
                .iter()
                .all(|byte| byte.is_ascii_digit())
        {
            return Some(format!(
                "{};{modifier}~",
                &sequence_text[..sequence_text.len() - 1]
            ));
        }
    }

    if event.alt_key && !event.ctrl_key {
        if event.key == "Backspace" {
            return Some("\u{1b}\u{7f}".to_string());
        }
        if let Some(arrow) = alt_arrow(&event.key) {
            return Some(arrow.to_string());
        }
        if event.key.chars().count() == 1 {
            return Some(format!("\u{1b}{}", event.key));
        }
    }

    if event.key == "Enter" {
        return Some(if event.shift_key { "\n" } else { "\r" }.to_string());
    }
    if event.key == "Tab" {
        return Some(if event.shift_key { "\u{1b}[Z" } else { "\t" }.to_string());
    }

    sequence.map(|sequence| sequence.to_string())
}

pub const PASTE_START: &str = "\u{1b}[200~";
pub const PASTE_END: &str = "\u{1b}[201~";

/// Wraps pasted text in bracketed-paste markers. pi-tui ends a paste at the
/// first end marker and reads what follows as typed input, so markers inside
/// the text are removed, until none is left: removing one can join the text
/// around it into another.
pub fn as_bracketed_paste(text: &str) -> String {
    let mut content = text.to_string();
    while content.contains(PASTE_START) || content.contains(PASTE_END) {
        content = content
            .split(PASTE_START)
            .collect::<Vec<_>>()
            .join("")
            .split(PASTE_END)
            .collect::<Vec<_>>()
            .join("");
    }
    format!("{PASTE_START}{content}{PASTE_END}")
}

/// The two guards before a key is read: an IME composition in progress, or the
/// browser's own 229 marker for one.
pub fn should_read_key(composing: bool, native_is_composing: bool, native_key_code: u32) -> bool {
    !(composing || native_is_composing || native_key_code == 229)
}

/// The input handler's guard: only a composition in progress stops it.
pub fn should_read_input(composing: bool, native_is_composing: bool) -> bool {
    !(composing || native_is_composing)
}

/// The field's style: one invisible pixel, no pointer events.
pub const CUSTOM_UI_INPUT_WIDTH: f32 = 1.0;
pub const CUSTOM_UI_INPUT_HEIGHT: f32 = 1.0;
pub const CUSTOM_UI_INPUT_OPACITY: f32 = 0.0;
pub const CUSTOM_UI_INPUT_POSITION: &str = "absolute";
pub const CUSTOM_UI_INPUT_POINTER_EVENTS: &str = "none";

#[cfg(test)]
mod tests {
    use super::*;

    fn event(key: &str) -> TerminalKeyEvent {
        TerminalKeyEvent {
            key: key.to_string(),
            alt_key: false,
            ctrl_key: false,
            meta_key: false,
            shift_key: false,
        }
    }

    #[test]
    fn module_matches_source() {
        assert!(MODULE.contains('/'));
        assert_eq!(SPECIAL_KEY_SEQUENCES.len(), 12);
        assert_eq!(ALT_ARROW_SEQUENCES.len(), 4);
    }

    #[test]
    fn special_keys_use_their_sequences() {
        assert_eq!(
            to_terminal_key_data(&event("ArrowUp")).as_deref(),
            Some("\u{1b}[A")
        );
        assert_eq!(
            to_terminal_key_data(&event("Escape")).as_deref(),
            Some("\u{1b}")
        );
        assert_eq!(
            to_terminal_key_data(&event("Backspace")).as_deref(),
            Some("\u{7f}")
        );
        assert_eq!(
            to_terminal_key_data(&event("PageDown")).as_deref(),
            Some("\u{1b}[6~")
        );
        assert_eq!(to_terminal_key_data(&event("a")), None);
    }

    #[test]
    fn enter_and_tab_carry_shift() {
        assert_eq!(to_terminal_key_data(&event("Enter")).as_deref(), Some("\r"));
        let shift_enter = TerminalKeyEvent {
            shift_key: true,
            ..event("Enter")
        };
        assert_eq!(to_terminal_key_data(&shift_enter).as_deref(), Some("\n"));
        assert_eq!(to_terminal_key_data(&event("Tab")).as_deref(), Some("\t"));
        let shift_tab = TerminalKeyEvent {
            shift_key: true,
            ..event("Tab")
        };
        assert_eq!(
            to_terminal_key_data(&shift_tab).as_deref(),
            Some("\u{1b}[Z")
        );
    }

    #[test]
    fn the_browser_keeps_meta_and_paste() {
        let meta = TerminalKeyEvent {
            meta_key: true,
            ..event("a")
        };
        assert_eq!(to_terminal_key_data(&meta), None);
        let paste = TerminalKeyEvent {
            ctrl_key: true,
            ..event("v")
        };
        assert_eq!(to_terminal_key_data(&paste), None);
        // Ctrl+V with Alt is not the paste shortcut.
        let alt_paste = TerminalKeyEvent {
            ctrl_key: true,
            alt_key: true,
            ..event("v")
        };
        // Ctrl+V with Alt is not the paste shortcut — and Ctrl+Alt is not a
        // legacy control character either, so nothing is sent.
        assert_eq!(to_terminal_key_data(&alt_paste), None);
    }

    #[test]
    fn ctrl_keys_become_control_characters() {
        let ctrl_c = TerminalKeyEvent {
            ctrl_key: true,
            ..event("c")
        };
        assert_eq!(to_terminal_key_data(&ctrl_c).as_deref(), Some("\u{3}"));
        let ctrl_space = TerminalKeyEvent {
            ctrl_key: true,
            ..event(" ")
        };
        assert_eq!(to_terminal_key_data(&ctrl_space).as_deref(), Some("\u{0}"));
        let ctrl_slash = TerminalKeyEvent {
            ctrl_key: true,
            ..event("/")
        };
        assert_eq!(to_terminal_key_data(&ctrl_slash).as_deref(), Some("\u{1f}"));
        let ctrl_question = TerminalKeyEvent {
            ctrl_key: true,
            ..event("?")
        };
        assert_eq!(
            to_terminal_key_data(&ctrl_question).as_deref(),
            Some("\u{7f}")
        );
    }

    #[test]
    fn modifiers_reach_the_sequence() {
        let shift_arrow = TerminalKeyEvent {
            shift_key: true,
            ..event("ArrowUp")
        };
        assert_eq!(
            to_terminal_key_data(&shift_arrow).as_deref(),
            Some("\u{1b}[1;2A")
        );
        let ctrl_shift_delete = TerminalKeyEvent {
            ctrl_key: true,
            shift_key: true,
            ..event("Delete")
        };
        assert_eq!(
            to_terminal_key_data(&ctrl_shift_delete).as_deref(),
            Some("\u{1b}[3;6~")
        );
        // A plain alt+arrow keeps its own sequence.
        let alt_left = TerminalKeyEvent {
            alt_key: true,
            ..event("ArrowLeft")
        };
        assert_eq!(to_terminal_key_data(&alt_left).as_deref(), Some("\u{1b}b"));
        // Alt + a letter.
        let alt_a = TerminalKeyEvent {
            alt_key: true,
            ..event("a")
        };
        assert_eq!(to_terminal_key_data(&alt_a).as_deref(), Some("\u{1b}a"));
        let alt_backspace = TerminalKeyEvent {
            alt_key: true,
            ..event("Backspace")
        };
        assert_eq!(
            to_terminal_key_data(&alt_backspace).as_deref(),
            Some("\u{1b}\u{7f}")
        );
    }

    #[test]
    fn a_paste_is_marked_and_its_own_markers_removed() {
        assert_eq!(as_bracketed_paste("hi"), "\u{1b}[200~hi\u{1b}[201~");
        // A marker inside is removed, until none is left.
        assert_eq!(
            as_bracketed_paste("a\u{1b}[201~b"),
            "\u{1b}[200~ab\u{1b}[201~"
        );
        // Removing one can join the text into another marker, which the next
        // pass removes in turn: `\x1b[20` + `0~` is a start marker.
        assert_eq!(
            as_bracketed_paste("\u{1b}[20\u{1b}[201~0~"),
            "\u{1b}[200~\u{1b}[201~"
        );
    }

    #[test]
    fn composition_guards_match_source() {
        assert!(should_read_key(false, false, 0));
        assert!(!should_read_key(true, false, 0));
        assert!(!should_read_key(false, true, 0));
        assert!(!should_read_key(false, false, 229));
        assert!(should_read_input(false, false));
        assert!(!should_read_input(true, false));
        assert!(!should_read_input(false, true));
    }

    #[test]
    fn the_field_is_one_hidden_pixel() {
        assert_eq!(CUSTOM_UI_INPUT_WIDTH, 1.0);
        assert_eq!(CUSTOM_UI_INPUT_HEIGHT, 1.0);
        assert_eq!(CUSTOM_UI_INPUT_OPACITY, 0.0);
        assert_eq!(CUSTOM_UI_INPUT_POSITION, "absolute");
        assert_eq!(CUSTOM_UI_INPUT_POINTER_EVENTS, "none");
    }
}
