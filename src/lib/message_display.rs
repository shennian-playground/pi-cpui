//! Translated from pi-web lib/message-display.ts.
//!
//! Which messages a turn shows, how a long thinking text is split, and the
//! reply-state predicates. Text indices are character-based here; the source
//! counts UTF-16 units and guards surrogate pairs.

use crate::lib::ansi::strip_ansi;

pub const THINKING_PREVIEW_SOURCE_CHARS: usize = 4_000;
pub const THINKING_PIECE_CHARS: usize = 8_000;
pub const LIVE_OUTPUT_PREVIEW_LINES: usize = 20;


/// Compatibility name for `getThinkingPreview`.
pub fn thinking_preview(thinking: &str) -> String {
    get_thinking_preview(thinking)
}

/// Compatibility name for `getTurnAnchors`.
pub fn turn_anchors(messages: &[TurnAnchorMessage], open_tail: bool) -> Vec<bool> {
    get_turn_anchors(messages, open_tail)
}

/// Provider error for a non-streaming assistant message whose stop reason is
/// `error`; empty error messages fall back to the generic wording.
pub fn assistant_error_message(
    is_streaming: bool,
    stop_reason: Option<&str>,
    error_message: Option<&str>,
) -> Option<String> {
    if is_streaming || stop_reason != Some("error") {
        return None;
    }
    let trimmed = error_message.map(str::trim).unwrap_or("");
    Some(if trimmed.is_empty() {
        "Unknown provider error".to_string()
    } else {
        trimmed.to_string()
    })
}

/// `getThinkingPreview`: the first line of the stripped, trimmed head, at most
/// 240 characters, right-trimmed.
pub fn get_thinking_preview(thinking: &str) -> String {
    let head: String = thinking.trim_start().chars().take(THINKING_PREVIEW_SOURCE_CHARS).collect();
    let head = strip_ansi(&head);
    let first_line: String = head
        .trim_start()
        .chars()
        .take_while(|character| *character != '\r' && *character != '\n')
        .take(240)
        .collect();
    first_line.trim_end().to_string()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThinkingPiece {
    pub text: String,
    pub line_break: bool,
}

/// `splitThinkingPieces`: cut at the first non-empty-line line break past each
/// 8,000 characters; a piece with no break by 16,000 is cut there.
pub fn split_thinking_pieces(thinking: &str) -> Vec<ThinkingPiece> {
    let chars: Vec<char> = thinking.chars().collect();
    let mut pieces = Vec::new();
    let mut start = 0usize;
    while chars.len() - start > THINKING_PIECE_CHARS {
        let from = start + THINKING_PIECE_CHARS;
        let hard_cut = from + THINKING_PIECE_CHARS;
        let window_end = (hard_cut + 1).min(chars.len());
        let mut found = chars[from..window_end].iter().position(|character| *character == '\n');
        // Never at a "\n" that ends an empty line (`\n\r?$` before it).
        while let Some(offset) = found {
            let line_break = from + offset;
            let ends_empty_line = line_break >= 1
                && chars[line_break - 1] == '\n'
                || (line_break >= 2 && chars[line_break - 1] == '\r' && chars[line_break - 2] == '\n');
            if !ends_empty_line {
                break;
            }
            found = chars[line_break + 1..window_end]
                .iter()
                .position(|character| *character == '\n')
                .map(|next| line_break + 1 + next - from);
        }
        if let Some(offset) = found {
            let line_break = from + offset;
            if line_break == chars.len() - 1 {
                break;
            }
            pieces.push(ThinkingPiece { text: chars[start..line_break].iter().collect(), line_break: true });
            start = line_break + 1;
        } else if chars.len() > hard_cut {
            // Rust chars are whole scalars, so a surrogate pair is never split.
            pieces.push(ThinkingPiece { text: chars[start..hard_cut].iter().collect(), line_break: false });
            start = hard_cut;
        } else {
            break;
        }
    }
    pieces.push(ThinkingPiece { text: chars[start..].iter().collect(), line_break: false });
    pieces
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TurnAnchorMessage {
    pub role: Option<String>,
    pub content: MessageContent,
    pub custom_type: Option<String>,
    pub display: Option<bool>,
    pub stop_reason: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MessageContent {
    Text(String),
    Blocks(Vec<ContentBlock>),
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContentBlock {
    pub kind: String,
    pub text: Option<String>,
    pub thinking: Option<String>,
    pub deferred: bool,
    pub tool_call_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct UsageCost {
    pub total: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct AgentUsage {
    pub cost: Option<UsageCost>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssistantMessage {
    pub content: Option<Vec<ContentBlock>>,
    pub stop_reason: Option<String>,
    pub error_message: Option<String>,
    pub usage: Option<AgentUsage>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct DisplayOptions {
    pub is_streaming: bool,
}

fn content_blocks(message: &TurnAnchorMessage) -> Option<&[ContentBlock]> {
    match &message.content {
        MessageContent::Blocks(blocks) => Some(blocks),
        _ => None,
    }
}

/// `isHiddenCustomMessage`: a custom message without `display`.
pub fn is_hidden_custom_message(message: &TurnAnchorMessage) -> bool {
    message.role.as_deref() == Some("custom") && message.display != Some(true)
}

/// `isBlankUserMessage`: no text and no image.
pub fn is_blank_user_message(message: &TurnAnchorMessage) -> bool {
    if message.role.as_deref() != Some("user") {
        return false;
    }
    match &message.content {
        MessageContent::Text(text) => text.trim().is_empty(),
        MessageContent::Blocks(blocks) => blocks.iter().all(|block| {
            block.kind == "text" && block.text.as_deref().map(str::trim).unwrap_or("").is_empty()
        }),
        MessageContent::Other => false,
    }
}

/// `isHiddenMessage`: hidden custom or blank user.
pub fn is_hidden_message(message: &TurnAnchorMessage) -> bool {
    is_hidden_custom_message(message) || is_blank_user_message(message)
}

/// `isEmptyReply`: a normal stop with an empty content array.
pub fn is_empty_reply(message: &TurnAnchorMessage) -> bool {
    message.role.as_deref() == Some("assistant")
        && message.stop_reason.as_deref() == Some("stop")
        && matches!(&message.content, MessageContent::Blocks(blocks) if blocks.is_empty())
}

/// `getBlankExchanges`: mark a blank user message and the empty reply after it.
pub fn get_blank_exchanges(messages: &[TurnAnchorMessage]) -> Vec<bool> {
    let mut blank = vec![false; messages.len()];
    for index in 1..messages.len() {
        if is_empty_reply(&messages[index]) && is_blank_user_message(&messages[index - 1]) {
            blank[index - 1] = true;
            blank[index] = true;
        }
    }
    blank
}

/// `isMessageGroupAnchor`: a user message, or a shown custom compaction/
/// subagent-notification message.
pub fn is_message_group_anchor(message: &TurnAnchorMessage) -> bool {
    if message.role.as_deref() == Some("user") {
        return true;
    }
    message.role.as_deref() == Some("custom")
        && !is_hidden_custom_message(message)
        && matches!(
            message.custom_type.as_deref(),
            Some("compaction") | Some("pi-web:subagent-notification") | Some("subagent-notification")
        )
}

fn ends_run(message: Option<&TurnAnchorMessage>) -> bool {
    message
        .map(|message| {
            message.role.as_deref() == Some("assistant")
                && matches!(message.stop_reason.as_deref(), Some("stop") | Some("aborted"))
        })
        .unwrap_or(false)
}

fn is_conversation_message(message: &TurnAnchorMessage) -> bool {
    matches!(message.role.as_deref(), Some("user") | Some("assistant") | Some("toolResult"))
}

/// `getTurnAnchors`: group anchors plus extension messages that started a run
/// after the previous one ended.
pub fn get_turn_anchors(messages: &[TurnAnchorMessage], open_tail: bool) -> Vec<bool> {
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
        let next = messages.get(end);
        let answered = next.map(|message| message.role.as_deref() == Some("assistant")).unwrap_or(open_tail);
        if answered && ends_run(start.checked_sub(1).and_then(|index| messages.get(index))) && !anchors[start..end].iter().any(|held| *held) {
            let mut anchor: Option<usize> = None;
            for index in (start..end).rev() {
                if messages[index].role.as_deref() != Some("custom") {
                    if anchor.is_some() {
                        break;
                    }
                    continue;
                }
                if anchor.is_none() {
                    anchor = Some(index);
                }
                if !is_hidden_custom_message(&messages[index]) {
                    anchor = Some(index);
                    break;
                }
            }
            if let Some(anchor) = anchor {
                anchors[anchor] = true;
            }
        }
        start = end;
    }
    anchors
}

/// `hasTurnRef`: assistant replies and shown anchors get a scroll ref.
pub fn has_turn_ref(message: &TurnAnchorMessage, is_anchor: bool) -> bool {
    message.role.as_deref() == Some("assistant") || (is_anchor && !is_hidden_message(message))
}

/// `isEmptyThinkingBlock`: a thinking block with no deferred content; empty
/// while not streaming.
pub fn is_empty_thinking_block(block: &ContentBlock, options: DisplayOptions) -> bool {
    block.kind == "thinking" && !block.deferred && !options.is_streaming && block.thinking.as_deref().unwrap_or("").trim().is_empty()
}

/// `getDisplayableAssistantBlocks`.
pub fn get_displayable_assistant_blocks(message: &AssistantMessage, options: DisplayOptions) -> Vec<ContentBlock> {
    message
        .content
        .clone()
        .unwrap_or_default()
        .into_iter()
        .filter(|block| !is_empty_thinking_block(block, options))
        .collect()
}

/// `getAssistantErrorMessage`.
pub fn get_assistant_error_message(message: &AssistantMessage, options: DisplayOptions) -> Option<String> {
    if options.is_streaming || message.stop_reason.as_deref() != Some("error") {
        return None;
    }
    let trimmed = message.error_message.as_deref().map(str::trim).unwrap_or("");
    Some(if trimmed.is_empty() { "Unknown provider error".to_string() } else { trimmed.to_string() })
}

pub fn is_assistant_aborted(message: &AssistantMessage, options: DisplayOptions) -> bool {
    !options.is_streaming && message.stop_reason.as_deref() == Some("aborted")
}

pub fn is_assistant_truncated(message: &AssistantMessage, options: DisplayOptions) -> bool {
    !options.is_streaming && message.stop_reason.as_deref() == Some("length")
}

/// `hasAssistantAnswer`: text, an image or a tool call; thinking alone is not.
pub fn has_assistant_answer(message: &AssistantMessage) -> bool {
    message.content.as_deref().unwrap_or(&[]).iter().any(|block| match block.kind.as_str() {
        "text" => block.text.as_deref().map(str::trim).map(|text| !text.is_empty()).unwrap_or(false),
        "image" | "toolCall" => true,
        _ => false,
    })
}

fn is_final_answer_block(block: &ContentBlock) -> bool {
    block.kind == "text" || block.kind == "image"
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitAssistantBlocks {
    pub answer_blocks: Vec<ContentBlock>,
    pub process_blocks: Vec<ContentBlock>,
}

/// `splitFinalAssistantBlocks`: the last run after the last non-answer block.
pub fn split_final_assistant_blocks(message: &AssistantMessage, options: DisplayOptions) -> SplitAssistantBlocks {
    let blocks = get_displayable_assistant_blocks(message, options);
    let last_process = blocks.iter().rposition(|block| !is_final_answer_block(block));
    match last_process {
        None => SplitAssistantBlocks { answer_blocks: blocks, process_blocks: Vec::new() },
        Some(index) => SplitAssistantBlocks {
            answer_blocks: blocks[index + 1..].to_vec(),
            process_blocks: blocks[..=index].to_vec(),
        },
    }
}

pub fn count_tool_call_blocks(blocks: &[ContentBlock]) -> usize {
    blocks.iter().filter(|block| block.kind == "toolCall").count()
}

/// `collapsesProcessDetails`: a shown answer has text or an image.
pub fn collapses_process_details(answer: Option<&AssistantMessage>) -> bool {
    answer
        .and_then(|answer| answer.content.as_deref())
        .map(|blocks| {
            blocks.iter().any(|block| {
                block.kind == "image"
                    || (block.kind == "text" && block.text.as_deref().map(str::trim).map(|text| !text.is_empty()).unwrap_or(false))
            })
        })
        .unwrap_or(false)
}

/// `liveOutputPreview`: the last 20 lines with trailing newlines removed.
pub fn live_output_preview(output: &str) -> String {
    let trimmed = output.trim_end_matches('\n');
    let mut lines: Vec<&str> = trimmed.split('\n').collect();
    if lines.len() > LIVE_OUTPUT_PREVIEW_LINES {
        lines = lines[lines.len() - LIVE_OUTPUT_PREVIEW_LINES..].to_vec();
    }
    lines.join("\n")
}

/// A message's role and assistant usage, for `sumCost`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CostMessage {
    pub role: Option<String>,
    pub usage: Option<AgentUsage>,
}

/// `sumCost`: positive finite assistant costs, or undefined when none.
pub fn sum_cost(messages: &[CostMessage]) -> Option<f64> {
    let mut total = 0.0;
    for message in messages {
        if message.role.as_deref() != Some("assistant") {
            continue;
        }
        if let Some(cost) = message.usage.as_ref().and_then(|usage| usage.cost.as_ref()).and_then(|cost| cost.total) {
            if cost.is_finite() && cost > 0.0 {
                total += cost;
            }
        }
    }
    if total > 0.0 { Some(total) } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(value: &str) -> ContentBlock {
        ContentBlock { kind: "text".into(), text: Some(value.into()), thinking: None, deferred: false, tool_call_id: None }
    }

    fn thinking(value: &str, deferred: bool) -> ContentBlock {
        ContentBlock { kind: "thinking".into(), text: None, thinking: Some(value.into()), deferred, tool_call_id: None }
    }

    fn tool_call(id: &str) -> ContentBlock {
        ContentBlock { kind: "toolCall".into(), text: None, thinking: None, deferred: false, tool_call_id: Some(id.into()) }
    }

    fn message(role: &str, content: MessageContent) -> TurnAnchorMessage {
        TurnAnchorMessage { role: Some(role.into()), content, custom_type: None, display: None, stop_reason: None }
    }

    #[test]
    fn thinking_preview_is_the_first_stripped_line() {
        assert_eq!(get_thinking_preview("\n  \x1b[31mFirst line\x1b[0m\nsecond"), "First line");
        assert_eq!(get_thinking_preview("   "), "");
        assert_eq!(get_thinking_preview(&"x".repeat(300)).chars().count(), 240);
    }

    #[test]
    fn thinking_pieces_cut_at_line_breaks_or_hard_cuts() {
        let pieces = split_thinking_pieces("short");
        assert_eq!(pieces, vec![ThinkingPiece { text: "short".into(), line_break: false }]);
        let text = format!("{}\nrest", "a".repeat(THINKING_PIECE_CHARS));
        let pieces = split_thinking_pieces(&text);
        assert!(pieces[0].line_break);
        assert_eq!(pieces[0].text.len(), THINKING_PIECE_CHARS);
        assert_eq!(pieces[1].text, "rest");
        let long = "a".repeat(THINKING_PIECE_CHARS * 2 + 10);
        let pieces = split_thinking_pieces(&long);
        assert!(pieces.len() >= 3);
        assert!(pieces.iter().all(|piece| !piece.text.is_empty()));
    }

    #[test]
    fn hidden_custom_and_blank_user_messages() {
        let mut custom = message("custom", MessageContent::Text("x".into()));
        assert!(is_hidden_custom_message(&custom));
        custom.display = Some(true);
        assert!(!is_hidden_custom_message(&custom));
        assert!(is_blank_user_message(&message("user", MessageContent::Text("  ".into()))));
        assert!(!is_blank_user_message(&message("user", MessageContent::Text("hi".into()))));
        assert!(!is_blank_user_message(&message("assistant", MessageContent::Text("".into()))));
        assert!(is_blank_user_message(&message("user", MessageContent::Blocks(vec![text(" ")]))));
        assert!(!is_blank_user_message(&message("user", MessageContent::Blocks(vec![text("x")]))));
    }

    #[test]
    fn blank_exchanges_mark_the_user_and_empty_reply() {
        let mut reply = message("assistant", MessageContent::Blocks(vec![]));
        reply.stop_reason = Some("stop".into());
        let messages = vec![message("user", MessageContent::Text("".into())), reply];
        assert_eq!(get_blank_exchanges(&messages), vec![true, true]);
        let mut error_reply = message("assistant", MessageContent::Blocks(vec![]));
        error_reply.stop_reason = Some("error".into());
        assert_eq!(get_blank_exchanges(&[message("user", MessageContent::Text("".into())), error_reply]), vec![false, false]);
    }

    #[test]
    fn anchors_include_user_and_shown_custom_messages() {
        assert!(is_message_group_anchor(&message("user", MessageContent::Text("x".into()))));
        let mut custom = message("custom", MessageContent::Text("".into()));
        custom.custom_type = Some("compaction".into());
        assert!(is_message_group_anchor(&custom));
        custom.custom_type = Some("other".into());
        assert!(!is_message_group_anchor(&custom));
        custom.custom_type = Some("compaction".into());
        custom.display = Some(false);
        assert!(!is_message_group_anchor(&custom));
    }

    #[test]
    fn turn_anchors_start_extension_stretches_after_a_finished_run() {
        let mut reply = message("assistant", MessageContent::Blocks(vec![text("a")]));
        reply.stop_reason = Some("stop".into());
        let mut extension = message("custom", MessageContent::Text("".into()));
        extension.custom_type = Some("notice".into());
        extension.display = Some(true);
        let answer = message("assistant", MessageContent::Blocks(vec![text("b")]));
        let anchors = get_turn_anchors(&[reply, extension, answer], false);
        assert_eq!(anchors, vec![false, true, false]);
    }

    #[test]
    fn turn_anchors_ignore_an_unanswered_stretch() {
        let mut reply = message("assistant", MessageContent::Blocks(vec![text("a")]));
        reply.stop_reason = Some("error".into());
        let extension = message("custom", MessageContent::Text("".into()));
        let anchors = get_turn_anchors(&[reply, extension], false);
        assert_eq!(anchors, vec![false, false]);
    }

    #[test]
    fn displayable_blocks_drop_empty_thinking_only_when_not_streaming() {
        let block = thinking("", false);
        assert!(is_empty_thinking_block(&block, DisplayOptions::default()));
        assert!(!is_empty_thinking_block(&block, DisplayOptions { is_streaming: true }));
        assert!(!is_empty_thinking_block(&thinking("x", false), DisplayOptions::default()));
        assert!(!is_empty_thinking_block(&thinking("", true), DisplayOptions::default()));
        let message = AssistantMessage {
            content: Some(vec![text("a"), thinking("", false)]),
            stop_reason: Some("stop".into()),
            error_message: None,
            usage: None,
        };
        assert_eq!(get_displayable_assistant_blocks(&message, DisplayOptions::default()).len(), 1);
    }

    #[test]
    fn reply_state_predicates_match_source() {
        let mut message = AssistantMessage {
            content: Some(vec![text("")]),
            stop_reason: Some("error".into()),
            error_message: Some("  ".into()),
            usage: None,
        };
        assert_eq!(get_assistant_error_message(&message, DisplayOptions::default()).as_deref(), Some("Unknown provider error"));
        message.error_message = Some("  boom ".into());
        assert_eq!(get_assistant_error_message(&message, DisplayOptions::default()).as_deref(), Some("boom"));
        assert_eq!(get_assistant_error_message(&message, DisplayOptions { is_streaming: true }), None);
        message.stop_reason = Some("aborted".into());
        assert!(is_assistant_aborted(&message, DisplayOptions::default()));
        message.stop_reason = Some("length".into());
        assert!(is_assistant_truncated(&message, DisplayOptions::default()));
        assert!(!has_assistant_answer(&message));
        message.content = Some(vec![thinking("x", false)]);
        assert!(!has_assistant_answer(&message));
        message.content = Some(vec![tool_call("1")]);
        assert!(has_assistant_answer(&message));
    }

    #[test]
    fn final_blocks_split_after_the_last_process_block() {
        let message = AssistantMessage {
            content: Some(vec![thinking("t", false), text("answer")]),
            stop_reason: Some("stop".into()),
            error_message: None,
            usage: None,
        };
        let split = split_final_assistant_blocks(&message, DisplayOptions::default());
        assert_eq!(split.answer_blocks.len(), 1);
        assert_eq!(split.process_blocks.len(), 1);
        assert!(collapses_process_details(Some(&message)));
        let only_process = AssistantMessage { content: Some(vec![thinking("t", false)]), ..message };
        let split = split_final_assistant_blocks(&only_process, DisplayOptions::default());
        assert!(split.answer_blocks.is_empty());
        assert_eq!(split.process_blocks.len(), 1);
        assert!(!collapses_process_details(Some(&only_process)));
    }

    #[test]
    fn tool_calls_are_counted() {
        assert_eq!(count_tool_call_blocks(&[tool_call("1"), text("x"), tool_call("2")]), 2);
        assert_eq!(count_tool_call_blocks(&[]), 0);
    }

    #[test]
    fn live_output_keeps_the_last_twenty_lines() {
        let lines: Vec<String> = (0..25).map(|index| index.to_string()).collect();
        let preview = live_output_preview(&format!("{}\n\n", lines.join("\n")));
        assert_eq!(preview.lines().count(), 20);
        assert!(preview.starts_with('5'));
        assert!(preview.ends_with("24"));
    }

    #[test]
    fn costs_sum_only_positive_finite_assistant_values() {
        let cost = |value: Option<f64>, role: &str| CostMessage {
            role: Some(role.into()),
            usage: Some(AgentUsage { cost: Some(UsageCost { total: value }) }),
        };
        assert_eq!(sum_cost(&[cost(Some(0.01), "assistant"), cost(Some(0.02), "assistant")]), Some(0.03));
        assert_eq!(sum_cost(&[cost(Some(0.0), "assistant")]), None);
        assert_eq!(sum_cost(&[cost(Some(1.0), "user")]), None);
        assert_eq!(sum_cost(&[cost(Some(f64::NAN), "assistant")]), None);
        assert_eq!(sum_cost(&[]), None);
    }
}
