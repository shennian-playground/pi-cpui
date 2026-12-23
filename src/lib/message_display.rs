//! Translated from pi-web lib/message-display.ts (head part).
use crate::lib::ansi::strip_ansi;

const THINKING_PREVIEW_SOURCE_CHARS: usize = 4_000;
pub const THINKING_PIECE_CHARS: usize = 8_000;

/// The thinking's first line, without terminal escapes.
pub fn thinking_preview(thinking: &str) -> String {
    let head: String = thinking.trim_start().chars().take(THINKING_PREVIEW_SOURCE_CHARS).collect();
    let head = strip_ansi(&head);
    let head = head.trim_start();
    let line: String = head.chars().take_while(|c| *c != '\r' && *c != '\n').take(240).collect();
    line.trim_end().to_string()
}

pub struct ThinkingPiece {
    pub text: String,
    pub line_break: bool,
}

pub fn split_thinking_pieces(thinking: &str) -> Vec<ThinkingPiece> {
    let chars: Vec<char> = thinking.chars().collect();
    let mut pieces = Vec::new();
    let mut start = 0usize;
    while chars.len() - start > THINKING_PIECE_CHARS {
        let from = start + THINKING_PIECE_CHARS;
        let hard_cut = from + THINKING_PIECE_CHARS;
        let window_end = (hard_cut + 1).min(chars.len());
        let mut found = (from..window_end).find(|i| chars[*i] == '\n');
        while let Some(at) = found {
            let empty_line = at >= 2 && chars[at - 1] == '\n'
                || at >= 3 && chars[at - 2] == '\n' && chars[at - 1] == '\r';
            if !empty_line {
                break;
            }
            found = (at + 1..window_end).find(|i| chars[*i] == '\n');
        }
        if let Some(line_break) = found {
            if line_break == chars.len() - 1 {
                break;
            }
            pieces.push(ThinkingPiece { text: chars[start..line_break].iter().collect(), line_break: true });
            start = line_break + 1;
        } else if chars.len() > hard_cut {
            pieces.push(ThinkingPiece { text: chars[start..hard_cut].iter().collect(), line_break: false });
            start = hard_cut;
        } else {
            break;
        }
    }
    pieces.push(ThinkingPiece { text: chars[start..].iter().collect(), line_break: false });
    pieces
}

pub fn is_hidden_custom_message(role: &str, display: Option<bool>) -> bool {
    role == "custom" && display != Some(true)
}

pub fn is_blank_user_message(role: &str, content_text: Option<&str>) -> bool {
    role == "user" && content_text.is_some_and(|t| t.trim().is_empty())
}

pub fn is_empty_reply(role: &str, stop_reason: Option<&str>, content_len: usize) -> bool {
    role == "assistant" && stop_reason == Some("stop") && content_len == 0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn display_matches_source() {
        assert_eq!(thinking_preview("  \u{1b}[31mhello\u{1b}[0m\nworld"), "hello");
        assert_eq!(split_thinking_pieces("short").len(), 1);
        let long = "a".repeat(9000) + "\n" + &"b".repeat(100);
        assert_eq!(split_thinking_pieces(&long).len(), 2);
        assert!(is_hidden_custom_message("custom", Some(false)));
        assert!(is_empty_reply("assistant", Some("stop"), 0));
    }
}
