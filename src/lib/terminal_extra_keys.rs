//! Translated from pi-web lib/terminal-extra-keys.ts, data and all:
//! `TerminalExtraKey` (the 13 key names: Escape, /, -, Home, ArrowUp, End,
//! PageUp, Tab, ArrowLeft, ArrowDown, ArrowRight, PageDown, Enter),
//! `TerminalModifier` (`"ctrl" | "alt"`), `TerminalModifiers` and
//! `NO_TERMINAL_MODIFIERS`, `TERMINAL_EXTRA_KEY_ROWS` (two rows: `["Escape",
//! "/", "-", "Home", "ArrowUp", "End", "PageUp"]` and `["Tab", "ctrl", "alt",
//! "ArrowLeft", "ArrowDown", "ArrowRight", "PageDown"]`), `TERMINAL_REPEATING_KEYS`
//! (`ArrowUp, ArrowDown, ArrowLeft, ArrowRight, PageUp, PageDown`),
//! `CURSOR_FINALS` (`ArrowUp: A, ArrowDown: B, ArrowRight: C, ArrowLeft: D,
//! Home: H, End: F`), `TILDE_CODES` (`PageUp: 5, PageDown: 6`), and the three
//! functions: `modifierParam` — `1 + (alt ? 2 : 0) + (ctrl ? 4 : 0)`;
//! `ctrlChar` — a letter gives its uppercase `& 0x1f`, a code in
//! `64..=95` gives `code & 0x1f`, a space gives `\x00`, `/` or `-` gives
//! `\x1f`, `?` gives `\x7f`, anything else itself; `applyTerminalModifiers` —
//! without a modifier or for a string that is not one code point, the data
//! unchanged, else ctrl first (`ctrlChar`), then alt prefixes `\x1b`;
//! `terminalExtraKeySequence(key, modifiers, applicationCursorKeys)` — a cursor
//! final answers `\x1b[1;<param><final>` when modified, else `\x1bO<final>` in
//! application cursor mode or `\x1b[<final>`; a tilde key answers
//! `\x1b[<code>;<param>~` when modified or `\x1b[<code>~`; Escape answers
//! `\x1b\x1b` with alt or `\x1b`; Tab answers `\x1b\t` with alt or `\t`; Enter
//! answers `\x1b\r` with alt or `\r` ("a terminal's Enter: CR, as xterm and
//! pi's TUI read it"); anything else goes through `applyTerminalModifiers`.

pub const MODULE: &str = "lib/terminal-extra-keys.ts";

/// The extra keys the on-screen keyboard carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalExtraKey {
    Escape,
    Slash,
    Minus,
    Home,
    ArrowUp,
    End,
    PageUp,
    Tab,
    ArrowLeft,
    ArrowDown,
    ArrowRight,
    PageDown,
    Enter,
}

impl TerminalExtraKey {
    pub fn as_str(self) -> &'static str {
        match self {
            TerminalExtraKey::Escape => "Escape",
            TerminalExtraKey::Slash => "/",
            TerminalExtraKey::Minus => "-",
            TerminalExtraKey::Home => "Home",
            TerminalExtraKey::ArrowUp => "ArrowUp",
            TerminalExtraKey::End => "End",
            TerminalExtraKey::PageUp => "PageUp",
            TerminalExtraKey::Tab => "Tab",
            TerminalExtraKey::ArrowLeft => "ArrowLeft",
            TerminalExtraKey::ArrowDown => "ArrowDown",
            TerminalExtraKey::ArrowRight => "ArrowRight",
            TerminalExtraKey::PageDown => "PageDown",
            TerminalExtraKey::Enter => "Enter",
        }
    }

    pub fn from_str(value: &str) -> Option<TerminalExtraKey> {
        Some(match value {
            "Escape" => TerminalExtraKey::Escape,
            "/" => TerminalExtraKey::Slash,
            "-" => TerminalExtraKey::Minus,
            "Home" => TerminalExtraKey::Home,
            "ArrowUp" => TerminalExtraKey::ArrowUp,
            "End" => TerminalExtraKey::End,
            "PageUp" => TerminalExtraKey::PageUp,
            "Tab" => TerminalExtraKey::Tab,
            "ArrowLeft" => TerminalExtraKey::ArrowLeft,
            "ArrowDown" => TerminalExtraKey::ArrowDown,
            "ArrowRight" => TerminalExtraKey::ArrowRight,
            "PageDown" => TerminalExtraKey::PageDown,
            "Enter" => TerminalExtraKey::Enter,
            _ => return None,
        })
    }
}

/// The modifier flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TerminalModifiers {
    pub ctrl: bool,
    pub alt: bool,
}

/// `NO_TERMINAL_MODIFIERS`.
pub const NO_TERMINAL_MODIFIERS: TerminalModifiers = TerminalModifiers {
    ctrl: false,
    alt: false,
};

/// One cell of the extra-key rows: a key or a modifier toggle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtraKeyCell {
    Key(TerminalExtraKey),
    Modifier(&'static str),
}

/// `TERMINAL_EXTRA_KEY_ROWS`.
pub const TERMINAL_EXTRA_KEY_ROWS: [[ExtraKeyCell; 7]; 2] = [
    [
        ExtraKeyCell::Key(TerminalExtraKey::Escape),
        ExtraKeyCell::Key(TerminalExtraKey::Slash),
        ExtraKeyCell::Key(TerminalExtraKey::Minus),
        ExtraKeyCell::Key(TerminalExtraKey::Home),
        ExtraKeyCell::Key(TerminalExtraKey::ArrowUp),
        ExtraKeyCell::Key(TerminalExtraKey::End),
        ExtraKeyCell::Key(TerminalExtraKey::PageUp),
    ],
    [
        ExtraKeyCell::Key(TerminalExtraKey::Tab),
        ExtraKeyCell::Modifier("ctrl"),
        ExtraKeyCell::Modifier("alt"),
        ExtraKeyCell::Key(TerminalExtraKey::ArrowLeft),
        ExtraKeyCell::Key(TerminalExtraKey::ArrowDown),
        ExtraKeyCell::Key(TerminalExtraKey::ArrowRight),
        ExtraKeyCell::Key(TerminalExtraKey::PageDown),
    ],
];

/// `TERMINAL_REPEATING_KEYS`: the keys that repeat while held.
pub const TERMINAL_REPEATING_KEYS: [TerminalExtraKey; 6] = [
    TerminalExtraKey::ArrowUp,
    TerminalExtraKey::ArrowDown,
    TerminalExtraKey::ArrowLeft,
    TerminalExtraKey::ArrowRight,
    TerminalExtraKey::PageUp,
    TerminalExtraKey::PageDown,
];

/// Whether a key repeats while held.
pub fn is_repeating_key(key: TerminalExtraKey) -> bool {
    TERMINAL_REPEATING_KEYS.contains(&key)
}

/// `CURSOR_FINALS[key]`.
pub fn cursor_final(key: TerminalExtraKey) -> Option<char> {
    Some(match key {
        TerminalExtraKey::ArrowUp => 'A',
        TerminalExtraKey::ArrowDown => 'B',
        TerminalExtraKey::ArrowRight => 'C',
        TerminalExtraKey::ArrowLeft => 'D',
        TerminalExtraKey::Home => 'H',
        TerminalExtraKey::End => 'F',
        _ => return None,
    })
}

/// `TILDE_CODES[key]`.
pub fn tilde_code(key: TerminalExtraKey) -> Option<u32> {
    Some(match key {
        TerminalExtraKey::PageUp => 5,
        TerminalExtraKey::PageDown => 6,
        _ => return None,
    })
}

/// `modifierParam`: `1 + (alt ? 2 : 0) + (ctrl ? 4 : 0)`.
pub fn modifier_param(modifiers: TerminalModifiers) -> u32 {
    1 + if modifiers.alt { 2 } else { 0 } + if modifiers.ctrl { 4 } else { 0 }
}

/// `ctrlChar(char)`: the control character a ctrl-modified character sends.
pub fn ctrl_char(ch: char) -> char {
    if ch.is_ascii_alphabetic() {
        let upper = ch.to_ascii_uppercase() as u32;
        return char::from_u32(upper & 0x1f).unwrap_or(ch);
    }
    let code = ch as u32;
    if (64..=95).contains(&code) {
        return char::from_u32(code & 0x1f).unwrap_or(ch);
    }
    match ch {
        ' ' => '\u{0}',
        '/' | '-' => '\u{1f}',
        '?' => '\u{7f}',
        other => other,
    }
}

/// `applyTerminalModifiers(data, modifiers)`: ctrl applied first, alt prefixes
/// ESC; a non-modifier or a data string that is not exactly one code point is
/// returned unchanged.
pub fn apply_terminal_modifiers(data: &str, modifiers: TerminalModifiers) -> String {
    let single: Vec<char> = data.chars().collect();
    if (!modifiers.ctrl && !modifiers.alt) || single.len() != 1 {
        return data.to_string();
    }
    let char = if modifiers.ctrl {
        ctrl_char(single[0])
    } else {
        single[0]
    };
    if modifiers.alt {
        format!("\u{1b}{char}")
    } else {
        char.to_string()
    }
}

/// The escape byte the sequences start with.
pub const ESC: char = '\u{1b}';

/// `terminalExtraKeySequence(key, modifiers, applicationCursorKeys)`.
pub fn terminal_extra_key_sequence(
    key: TerminalExtraKey,
    modifiers: TerminalModifiers,
    application_cursor_keys: bool,
) -> String {
    let modified = modifiers.ctrl || modifiers.alt;
    if let Some(final_key) = cursor_final(key) {
        if modified {
            return format!(
                "{ESC}[1;{}{final_key}",
                modifier_param(modifiers)
            );
        }
        return if application_cursor_keys {
            format!("{ESC}O{final_key}")
        } else {
            format!("{ESC}[{final_key}")
        };
    }
    if let Some(tilde) = tilde_code(key) {
        return if modified {
            format!("{ESC}[{tilde};{}~", modifier_param(modifiers))
        } else {
            format!("{ESC}[{tilde}~")
        };
    }
    match key {
        TerminalExtraKey::Escape => {
            if modifiers.alt {
                format!("{ESC}{ESC}")
            } else {
                ESC.to_string()
            }
        }
        TerminalExtraKey::Tab => {
            if modifiers.alt {
                format!("{ESC}\t")
            } else {
                "\t".to_string()
            }
        }
        // A terminal's Enter: CR, as xterm and pi's TUI read it.
        TerminalExtraKey::Enter => {
            if modifiers.alt {
                format!("{ESC}\r")
            } else {
                "\r".to_string()
            }
        }
        other => apply_terminal_modifiers(other.as_str(), modifiers),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mods(ctrl: bool, alt: bool) -> TerminalModifiers {
        TerminalModifiers { ctrl, alt }
    }

    #[test]
    fn the_rows_and_keys_match_source() {
        // 13 extra keys in the table.
        assert_eq!(TerminalExtraKey::from_str("/"), Some(TerminalExtraKey::Slash));
        assert_eq!(TerminalExtraKey::from_str("-"), Some(TerminalExtraKey::Minus));
        assert_eq!(TerminalExtraKey::from_str("nope"), None);
        // The two rows' contents.
        assert_eq!(TERMINAL_EXTRA_KEY_ROWS.len(), 2);
        assert_eq!(TERMINAL_EXTRA_KEY_ROWS[0].len(), 7);
        assert_eq!(
            TERMINAL_EXTRA_KEY_ROWS[0][0],
            ExtraKeyCell::Key(TerminalExtraKey::Escape)
        );
        assert_eq!(TERMINAL_EXTRA_KEY_ROWS[1][1], ExtraKeyCell::Modifier("ctrl"));
        assert_eq!(TERMINAL_EXTRA_KEY_ROWS[1][2], ExtraKeyCell::Modifier("alt"));
        assert_eq!(NO_TERMINAL_MODIFIERS, mods(false, false));
        // Six repeating keys.
        assert!(is_repeating_key(TerminalExtraKey::ArrowUp));
        assert!(is_repeating_key(TerminalExtraKey::PageDown));
        assert!(!is_repeating_key(TerminalExtraKey::Enter));
        assert!(!is_repeating_key(TerminalExtraKey::Escape));
        assert_eq!(TERMINAL_REPEATING_KEYS.len(), 6);
    }

    #[test]
    fn the_cursor_finals_and_tilde_codes_match_source() {
        assert_eq!(cursor_final(TerminalExtraKey::ArrowUp), Some('A'));
        assert_eq!(cursor_final(TerminalExtraKey::ArrowDown), Some('B'));
        assert_eq!(cursor_final(TerminalExtraKey::ArrowRight), Some('C'));
        assert_eq!(cursor_final(TerminalExtraKey::ArrowLeft), Some('D'));
        assert_eq!(cursor_final(TerminalExtraKey::Home), Some('H'));
        assert_eq!(cursor_final(TerminalExtraKey::End), Some('F'));
        assert_eq!(cursor_final(TerminalExtraKey::Tab), None);
        assert_eq!(tilde_code(TerminalExtraKey::PageUp), Some(5));
        assert_eq!(tilde_code(TerminalExtraKey::PageDown), Some(6));
        assert_eq!(tilde_code(TerminalExtraKey::Enter), None);
    }

    #[test]
    fn the_modifier_parameter_matches_source() {
        assert_eq!(modifier_param(mods(false, false)), 1);
        assert_eq!(modifier_param(mods(false, true)), 3);
        assert_eq!(modifier_param(mods(true, false)), 5);
        assert_eq!(modifier_param(mods(true, true)), 7);
    }

    #[test]
    fn the_control_character_table_matches_source() {
        assert_eq!(ctrl_char('a'), '\u{1}');
        assert_eq!(ctrl_char('A'), '\u{1}');
        assert_eq!(ctrl_char('z'), '\u{1a}');
        // Code 64..95: `[` is 91 -> 27.
        assert_eq!(ctrl_char('['), '\u{1b}');
        assert_eq!(ctrl_char('_'), '\u{1f}');
        assert_eq!(ctrl_char('@'), '\u{0}');
        assert_eq!(ctrl_char(' '), '\u{0}');
        assert_eq!(ctrl_char('/'), '\u{1f}');
        assert_eq!(ctrl_char('-'), '\u{1f}');
        assert_eq!(ctrl_char('?'), '\u{7f}');
        // Anything else is itself.
        assert_eq!(ctrl_char('0'), '0');
        assert_eq!(ctrl_char('é'), 'é');
    }

    #[test]
    fn applying_modifiers_matches_source() {
        // No modifiers or multi-character data: unchanged.
        assert_eq!(apply_terminal_modifiers("a", mods(false, false)), "a");
        assert_eq!(apply_terminal_modifiers("ab", mods(true, false)), "ab");
        assert_eq!(apply_terminal_modifiers("", mods(true, false)), "");
        // Ctrl: the control character.
        assert_eq!(apply_terminal_modifiers("c", mods(true, false)), "\u{3}");
        // Alt: ESC prefixed.
        assert_eq!(apply_terminal_modifiers("c", mods(false, true)), "\u{1b}c");
        // Both: ctrl first, then ESC.
        assert_eq!(
            apply_terminal_modifiers("c", mods(true, true)),
            "\u{1b}\u{3}"
        );
    }

    #[test]
    fn the_key_sequences_match_source() {
        // Cursor keys.
        assert_eq!(
            terminal_extra_key_sequence(TerminalExtraKey::ArrowUp, mods(false, false), false),
            "\u{1b}[A"
        );
        assert_eq!(
            terminal_extra_key_sequence(TerminalExtraKey::ArrowUp, mods(false, false), true),
            "\u{1b}OA"
        );
        assert_eq!(
            terminal_extra_key_sequence(TerminalExtraKey::Home, mods(true, false), false),
            "\u{1b}[1;5H"
        );
        assert_eq!(
            terminal_extra_key_sequence(TerminalExtraKey::End, mods(true, true), true),
            "\u{1b}[1;7F"
        );
        // Tilde keys.
        assert_eq!(
            terminal_extra_key_sequence(TerminalExtraKey::PageUp, mods(false, false), false),
            "\u{1b}[5~"
        );
        assert_eq!(
            terminal_extra_key_sequence(TerminalExtraKey::PageDown, mods(false, true), false),
            "\u{1b}[6;3~"
        );
        // Escape, Tab, Enter.
        assert_eq!(
            terminal_extra_key_sequence(TerminalExtraKey::Escape, mods(false, false), false),
            "\u{1b}"
        );
        assert_eq!(
            terminal_extra_key_sequence(TerminalExtraKey::Escape, mods(false, true), false),
            "\u{1b}\u{1b}"
        );
        assert_eq!(
            terminal_extra_key_sequence(TerminalExtraKey::Tab, mods(false, false), false),
            "\t"
        );
        assert_eq!(
            terminal_extra_key_sequence(TerminalExtraKey::Tab, mods(false, true), false),
            "\u{1b}\t"
        );
        assert_eq!(
            terminal_extra_key_sequence(TerminalExtraKey::Enter, mods(false, false), false),
            "\r"
        );
        assert_eq!(
            terminal_extra_key_sequence(TerminalExtraKey::Enter, mods(false, true), false),
            "\u{1b}\r"
        );
        // The literal keys go through the modifier helper.
        assert_eq!(
            terminal_extra_key_sequence(TerminalExtraKey::Slash, mods(true, false), false),
            "\u{1f}"
        );
        assert_eq!(
            terminal_extra_key_sequence(TerminalExtraKey::Minus, mods(false, false), false),
            "-"
        );
    }
}
