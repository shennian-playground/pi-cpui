//! Translated from pi-web lib/terminal-input.ts, data and all:
//! `SPECIAL_KEY_SEQUENCES` (ArrowUp `\x1b[A`, ArrowDown `\x1b[B`, ArrowRight
//! `\x1b[C`, ArrowLeft `\x1b[D`, Home `\x1b[H`, End `\x1b[F`, Insert `\x1b[2~`,
//! Delete `\x1b[3~`, PageUp `\x1b[5~`, PageDown `\x1b[6~`, Escape `\x1b`,
//! Backspace `\x7f`), `ALT_ARROW_SEQUENCES` (ArrowLeft `\x1bb`, ArrowRight
//! `\x1bf`, ArrowUp `\x1bp`, ArrowDown `\x1bn`), `legacyCtrlSequence(key)` — a
//! single character: space → `\x00`, `/` or `-` → `\x1f`, its uppercase code in
//! `64..=95` → `code & 0x1f`, `?` → `\x7f`, else null; `toTerminalKeyData(event)` —
//! metaKey → null; ctrl+V without alt → null; ctrl without alt with a legacy
//! ctrl sequence → it; then the special-key table with `modifier = 1 + shift +
//! 2*alt + 4*ctrl`: when `modifier > 1` and not an unmodified-by-ctrl/shift alt
//! arrow, a cursor sequence becomes `\x1b[1;<modifier><final>` and a tilde
//! sequence becomes `<sequence without ~>;<modifier>~`; alt without ctrl gives
//! `\x1b\x7f` for Backspace, the alt-arrow table, or `\x1b` + a one-character
//! key; Enter gives `\n` with shift or `\r`; Tab gives `\x1b[Z` with shift or
//! `\t`; else the special-key table's sequence or null; `asBracketedPaste(text)`
//! — removes every `\x1b[200~` and `\x1b[201~` from the text until none is
//! left (pi-tui ends a paste at the first end marker and reads what follows as
//! typed input; removing one can join the text around it into another), then
//! wraps it in the two markers.
//!
//! TODO(untranslated): the DOM `KeyboardEvent`/`ClipboardEvent` — the caller
//! supplies the fields in `TerminalKeyEventLike`.

pub const MODULE: &str = "lib/terminal-input.ts";

/// The bracketed-paste markers.
pub const PASTE_START: &str = "\u{1b}[200~";
pub const PASTE_END: &str = "\u{1b}[201~";

/// The DOM-like key event fields the function reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalKeyEventLike {
    pub key: String,
    pub alt_key: bool,
    pub ctrl_key: bool,
    pub meta_key: bool,
    pub shift_key: bool,
}

/// `SPECIAL_KEY_SEQUENCES[key]`.
pub fn special_key_sequence(key: &str) -> Option<&'static str> {
    Some(match key {
        "ArrowUp" => "\u{1b}[A",
        "ArrowDown" => "\u{1b}[B",
        "ArrowRight" => "\u{1b}[C",
        "ArrowLeft" => "\u{1b}[D",
        "Home" => "\u{1b}[H",
        "End" => "\u{1b}[F",
        "Insert" => "\u{1b}[2~",
        "Delete" => "\u{1b}[3~",
        "PageUp" => "\u{1b}[5~",
        "PageDown" => "\u{1b}[6~",
        "Escape" => "\u{1b}",
        "Backspace" => "\u{7f}",
        _ => return None,
    })
}

/// `ALT_ARROW_SEQUENCES[key]`.
pub fn alt_arrow_sequence(key: &str) -> Option<&'static str> {
    Some(match key {
        "ArrowLeft" => "\u{1b}b",
        "ArrowRight" => "\u{1b}f",
        "ArrowUp" => "\u{1b}p",
        "ArrowDown" => "\u{1b}n",
        _ => return None,
    })
}

/// `legacyCtrlSequence(key)`.
pub fn legacy_ctrl_sequence(key: &str) -> Option<String> {
    let chars: Vec<char> = key.chars().collect();
    if chars.len() != 1 {
        return None;
    }
    let ch = chars[0];
    if ch == ' ' {
        return Some("\u{0}".to_string());
    }
    if ch == '/' || ch == '-' {
        return Some("\u{1f}".to_string());
    }
    let code = ch.to_uppercase().next().map(|upper| upper as u32)?;
    if (64..=95).contains(&code) {
        return char::from_u32(code & 0x1f).map(|c| c.to_string());
    }
    if ch == '?' {
        return Some("\u{7f}".to_string());
    }
    None
}

/// `^\x1b\[[ABCDHF]$`: the cursor sequences `modifier` rewrites.
fn is_cursor_sequence(sequence: &str) -> bool {
    let mut chars = sequence.chars();
    chars.next() == Some('\u{1b}')
        && chars.next() == Some('[')
        && matches!(chars.next(), Some('A' | 'B' | 'C' | 'D' | 'H' | 'F'))
        && chars.next().is_none()
}

/// `^\x1b\[\d+~$`: the tilde sequences `modifier` rewrites.
fn is_tilde_sequence(sequence: &str) -> bool {
    let Some(rest) = sequence.strip_prefix("\u{1b}[") else {
        return false;
    };
    let Some(digits) = rest.strip_suffix('~') else {
        return false;
    };
    !digits.is_empty() && digits.chars().all(|ch| ch.is_ascii_digit())
}

/// `toTerminalKeyData(event)`: the bytes a key event sends to the terminal, or
/// null when the key is left to the browser.
pub fn to_terminal_key_data(event: &TerminalKeyEventLike) -> Option<String> {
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
    let sequence = special_key_sequence(&event.key);
    let modifier =
        1 + if event.shift_key { 1 } else { 0 } + if event.alt_key { 2 } else { 0 } + if event.ctrl_key { 4 } else { 0 };
    if modifier > 1
        && !(event.alt_key
            && !event.ctrl_key
            && !event.shift_key
            && alt_arrow_sequence(&event.key).is_some())
    {
        if let Some(sequence) = sequence {
            if is_cursor_sequence(sequence) {
                let last = sequence.chars().last()?;
                return Some(format!("\u{1b}[1;{modifier}{last}"));
            }
            if is_tilde_sequence(sequence) {
                let without_tilde = &sequence[..sequence.len() - 1];
                return Some(format!("{without_tilde};{modifier}~"));
            }
        }
    }
    if event.alt_key && !event.ctrl_key {
        if event.key == "Backspace" {
            return Some("\u{1b}\u{7f}".to_string());
        }
        if let Some(arrow) = alt_arrow_sequence(&event.key) {
            return Some(arrow.to_string());
        }
        if event.key.chars().count() == 1 {
            return Some(format!("\u{1b}{}", event.key));
        }
    }
    if event.key == "Enter" {
        return Some(
            if event.shift_key { "\n" } else { "\r" }.to_string(),
        );
    }
    if event.key == "Tab" {
        return Some(
            if event.shift_key { "\u{1b}[Z" } else { "\t" }.to_string(),
        );
    }
    sequence.map(|sequence| sequence.to_string())
}

/// `asBracketedPaste(text)`: the text without any paste markers, wrapped in
/// them.
pub fn as_bracketed_paste(text: &str) -> String {
    let mut content = text.to_string();
    while content.contains(PASTE_START) || content.contains(PASTE_END) {
        content = content.replace(PASTE_START, "").replace(PASTE_END, "");
    }
    format!("{PASTE_START}{content}{PASTE_END}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(key: &str) -> TerminalKeyEventLike {
        TerminalKeyEventLike {
            key: key.to_string(),
            alt_key: false,
            ctrl_key: false,
            meta_key: false,
            shift_key: false,
        }
    }

    #[test]
    fn the_sequences_match_source() {
        assert_eq!(special_key_sequence("ArrowUp"), Some("\u{1b}[A"));
        assert_eq!(special_key_sequence("Backspace"), Some("\u{7f}"));
        assert_eq!(special_key_sequence("a"), None);
        assert_eq!(alt_arrow_sequence("ArrowLeft"), Some("\u{1b}b"));
        assert_eq!(alt_arrow_sequence("ArrowDown"), Some("\u{1b}n"));
        assert_eq!(alt_arrow_sequence("Enter"), None);
    }

    #[test]
    fn the_legacy_ctrl_sequences_match_source() {
        assert_eq!(legacy_ctrl_sequence(" ").as_deref(), Some("\u{0}"));
        assert_eq!(legacy_ctrl_sequence("/").as_deref(), Some("\u{1f}"));
        assert_eq!(legacy_ctrl_sequence("-").as_deref(), Some("\u{1f}"));
        assert_eq!(legacy_ctrl_sequence("c").as_deref(), Some("\u{3}"));
        assert_eq!(legacy_ctrl_sequence("[").as_deref(), Some("\u{1b}"));
        assert_eq!(legacy_ctrl_sequence("?").as_deref(), Some("\u{7f}"));
        // Multi-character keys and letters outside the range answer null.
        assert_eq!(legacy_ctrl_sequence("ab"), None);
        assert_eq!(legacy_ctrl_sequence("0"), None);
        assert_eq!(legacy_ctrl_sequence(""), None);
    }

    #[test]
    fn meta_and_ctrl_v_are_left_to_the_browser() {
        let mut event = key("a");
        event.meta_key = true;
        assert_eq!(to_terminal_key_data(&event), None);
        let mut event = key("v");
        event.ctrl_key = true;
        assert_eq!(to_terminal_key_data(&event), None);
        // Ctrl+alt+V is not the paste shortcut.
        let mut event = key("v");
        event.ctrl_key = true;
        event.alt_key = true;
        assert_eq!(to_terminal_key_data(&event).as_deref(), Some("\u{1b}v"));
    }

    #[test]
    fn ctrl_without_alt_sends_the_legacy_sequence() {
        let mut event = key("c");
        event.ctrl_key = true;
        assert_eq!(to_terminal_key_data(&event).as_deref(), Some("\u{3}"));
        // A key without a legacy sequence falls through to the table (null).
        let mut event = key("0");
        event.ctrl_key = true;
        assert_eq!(to_terminal_key_data(&event), None);
    }

    #[test]
    fn modified_special_keys_carry_the_modifier_parameter() {
        // Shift+ArrowUp: modifier 1 + 1 = 2.
        let mut event = key("ArrowUp");
        event.shift_key = true;
        assert_eq!(
            to_terminal_key_data(&event).as_deref(),
            Some("\u{1b}[1;2A")
        );
        // Ctrl+PageUp: 1 + 4 = 5.
        let mut event = key("PageUp");
        event.ctrl_key = true;
        assert_eq!(
            to_terminal_key_data(&event).as_deref(),
            Some("\u{1b}[5;5~")
        );
        // Alt+ArrowUp is the alt-arrow table, not the modifier form.
        let mut event = key("ArrowUp");
        event.alt_key = true;
        assert_eq!(to_terminal_key_data(&event).as_deref(), Some("\u{1b}p"));
        // Alt+Shift+ArrowUp is not, so it takes the modifier form.
        let mut event = key("ArrowUp");
        event.alt_key = true;
        event.shift_key = true;
        assert_eq!(
            to_terminal_key_data(&event).as_deref(),
            Some("\u{1b}[1;4A")
        );
    }

    #[test]
    fn alt_edits_and_letters_match_source() {
        let mut event = key("Backspace");
        event.alt_key = true;
        assert_eq!(
            to_terminal_key_data(&event).as_deref(),
            Some("\u{1b}\u{7f}")
        );
        let mut event = key("x");
        event.alt_key = true;
        assert_eq!(to_terminal_key_data(&event).as_deref(), Some("\u{1b}x"));
        // Alt with a multi-character key that is not special: null.
        let mut event = key("ab");
        event.alt_key = true;
        assert_eq!(to_terminal_key_data(&event), None);
    }

    #[test]
    fn enter_tab_and_plain_special_keys_match_source() {
        assert_eq!(to_terminal_key_data(&key("Enter")).as_deref(), Some("\r"));
        let mut event = key("Enter");
        event.shift_key = true;
        assert_eq!(to_terminal_key_data(&event).as_deref(), Some("\n"));
        assert_eq!(to_terminal_key_data(&key("Tab")).as_deref(), Some("\t"));
        let mut event = key("Tab");
        event.shift_key = true;
        assert_eq!(
            to_terminal_key_data(&event).as_deref(),
            Some("\u{1b}[Z")
        );
        assert_eq!(to_terminal_key_data(&key("Escape")).as_deref(), Some("\u{1b}"));
        assert_eq!(to_terminal_key_data(&key("a")), None);
    }

    #[test]
    fn the_bracketed_paste_strips_every_marker() {
        assert_eq!(as_bracketed_paste("hi"), "\u{1b}[200~hi\u{1b}[201~");
        // A marker inside the text is removed, and the join that makes another
        // is removed too.
        let joined = format!("a{}b", "\u{1b}[200~");
        assert_eq!(
            as_bracketed_paste(&joined),
            "\u{1b}[200~ab\u{1b}[201~"
        );
        // Removing a marker can join the text around it into another marker:
        // "\x1b[20" + PASTE_START + "0~" leaves "\x1b[200~", which the next
        // round removes too.
        let sneaky = format!("\u{1b}[20{PASTE_START}0~");
        assert_eq!(as_bracketed_paste(&sneaky), "\u{1b}[200~\u{1b}[201~");
        // Both markers.
        let both = "a\u{1b}[201~b\u{1b}[200~c";
        assert_eq!(
            as_bracketed_paste(both),
            "\u{1b}[200~abc\u{1b}[201~"
        );
    }
}
