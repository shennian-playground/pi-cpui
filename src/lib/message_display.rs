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

#[derive(Clone, Debug, Default)]
pub struct TurnAnchorMessage {
    pub role: String,
    pub custom_type: Option<String>,
    pub display: Option<bool>,
    pub stop_reason: Option<String>,
    pub blank_user: bool,
    pub content_len: usize,
}

pub fn is_message_group_anchor(message: &TurnAnchorMessage) -> bool {
    message.role == "user"
        || (message.role == "custom"
            && !is_hidden_custom_message(&message.role, message.display)
            && matches!(
                message.custom_type.as_deref(),
                Some("compaction") | Some("pi-web:subagent-notification") | Some("subagent-notification")
            ))
}

fn ends_run(message: Option<&TurnAnchorMessage>) -> bool {
    message.is_some_and(|m| m.role == "assistant" && matches!(m.stop_reason.as_deref(), Some("stop") | Some("aborted")))
}

fn is_conversation_message(message: &TurnAnchorMessage) -> bool {
    matches!(message.role.as_str(), "user" | "assistant" | "toolResult")
}

pub fn turn_anchors(messages: &[TurnAnchorMessage], open_tail: bool) -> Vec<bool> {
    let mut anchors: Vec<bool> = messages.iter().map(is_message_group_anchor).collect();
    let mut start = 0usize;
    while start < messages.len() {
        if is_conversation_message(&messages[start]) {
            start += 1;
            continue;
        }
        let mut end = start + 1;
        while end < messages.len() && !is_conversation_message(&messages[end]) {
            end += 1;
        }
        let answered = match messages.get(end) {
            Some(next) => next.role == "assistant",
            None => open_tail,
        };
        let previous = if start == 0 { None } else { Some(&messages[start - 1]) };
        if answered && ends_run(previous) && !anchors[start..end].contains(&true) {
            let mut anchor: Option<usize> = None;
            for idx in (start..end).rev() {
                if messages[idx].role != "custom" {
                    if anchor.is_some() {
                        break;
                    }
                    continue;
                }
                if anchor.is_none() {
                    anchor = Some(idx);
                }
                if !is_hidden_custom_message(&messages[idx].role, messages[idx].display) {
                    anchor = Some(idx);
                    break;
                }
            }
            if let Some(idx) = anchor {
                anchors[idx] = true;
            }
        }
        start = end;
    }
    anchors
}

pub fn assistant_error_message(is_streaming: bool, stop_reason: Option<&str>, error: Option<&str>) -> Option<String> {
    if is_streaming || stop_reason != Some("error") {
        return None;
    }
    Some(error.map(str::trim).filter(|e| !e.is_empty()).unwrap_or("Unknown provider error").to_string())
}

pub fn is_assistant_aborted(is_streaming: bool, stop_reason: Option<&str>) -> bool {
    !is_streaming && stop_reason == Some("aborted")
}

pub fn is_assistant_truncated(is_streaming: bool, stop_reason: Option<&str>) -> bool {
    !is_streaming && stop_reason == Some("length")
}

pub const LIVE_OUTPUT_PREVIEW_LINES: usize = 20;

pub fn live_output_preview(output: &str) -> String {
    let lines: Vec<&str> = output.trim_end_matches('\n').split('\n').collect();
    let start = lines.len().saturating_sub(LIVE_OUTPUT_PREVIEW_LINES);
    lines[start..].join("\n")
}

pub fn sum_cost(costs: &[Option<f64>]) -> Option<f64> {
    let total: f64 = costs.iter().flatten().filter(|c| c.is_finite() && **c > 0.0).sum();
    if total > 0.0 { Some(total) } else { None }
}
