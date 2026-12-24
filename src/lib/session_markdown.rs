//! Translated from pi-web lib/session-markdown.ts, function by function.
//!
//! Render a session's active branch as the transcript a `#` session reference
//! quotes: the user's messages and each assistant turn's final reply. Tool calls,
//! tool results, thinking, model switches and compaction summaries stay out (the
//! rule the maintainer set in #1716): the quote is the conversation, not the work
//! log that produced it. A session under the caps is quoted whole; over them the
//! quote keeps the beginning and the recent end, with a note saying how many
//! messages are left out between them (#1716). The cut works in whole turns, so a
//! question is never kept without the reply it got. Read-only: entries come from a
//! SessionManager, never a running wrapper.
//!
//! The budgets are UTF-16 units, as `String.length` counts them, so the cut points
//! match the source; `shorten()` below mirrors lib/text-cut.ts for that reason
//! (the crate's `text_cut::shorten_text` budgets chars — integration note).

/// `interface SessionMarkdownResult`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SessionMarkdownResult {
    /// The transcript: the beginning, the omitted note when cut, the recent end.
    pub markdown: String,
    /// Messages on the branch, the left-out ones included.
    pub message_count: usize,
    /// Messages nowhere in `markdown`; 0 when it all fits.
    pub omitted_messages: usize,
}

/// `TRANSCRIPT_MAX_MESSAGES`.
pub const TRANSCRIPT_MAX_MESSAGES: usize = 300;

/// `TRANSCRIPT_MAX_CHARS`.
pub const TRANSCRIPT_MAX_CHARS: usize = 40_000;

/// `USER_LABEL`.
pub const USER_LABEL: &str = "User:";

/// `ASSISTANT_LABEL`.
pub const ASSISTANT_LABEL: &str = "Assistant:";

/// One content block of a message (`{ type?: string; text?: unknown }`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ContentBlock {
    pub block_type: Option<String>,
    pub text: Option<String>,
}

/// What a message entry carries: text parts, or the plain string older files hold.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MessageContent {
    Text(String),
    Blocks(Vec<ContentBlock>),
}

/// The message fields this renderer reads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MarkdownMessage {
    pub role: Option<String>,
    pub stop_reason: Option<String>,
    pub content: Option<MessageContent>,
}

/// A session entry as this renderer reads it (`SessionEntry`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TranscriptEntry {
    pub id: String,
    pub parent_id: Option<String>,
    pub entry_type: String,
    pub message: Option<MarkdownMessage>,
}

/// `interface QuotedMessage`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuotedMessage {
    /// The speaker, prefixed to the message's first line.
    pub label: String,
    pub text: String,
}

/// `String.length`: UTF-16 units, which the source budgets in.
pub fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}

/// `sliceText()` from lib/text-cut.ts: `text.slice(start, end)` that never splits a
/// surrogate pair.
pub fn slice_text(text: &str, start: usize, end: usize) -> String {
    let total = utf16_len(text);
    let from = start.min(total);
    let to = end.min(total);
    if from >= to {
        return String::new();
    }
    let mut units = 0;
    let mut out = String::new();
    for ch in text.chars() {
        let width = ch.len_utf16();
        if units >= to {
            break;
        }
        if units + width > to {
            break;
        }
        if units >= from {
            out.push(ch);
        }
        units += width;
    }
    out
}

/// `shortenText()`: `text` at most `max` units long, its last an ellipsis when it
/// was cut.
pub fn shorten(text: &str, max: usize) -> String {
    if utf16_len(text) <= max {
        text.to_string()
    } else {
        format!("{}…", slice_text(text, 0, max.saturating_sub(1)))
    }
}

/// `newestChain()`: the ancestor chain from `leaf_id` back to the session header,
/// newest first. With no leaf it starts at the last entry; a cycle stops at the
/// first repeated id.
pub fn newest_chain(entries: &[TranscriptEntry], leaf_id: Option<&str>) -> Vec<TranscriptEntry> {
    let find = |id: &str| entries.iter().find(|entry| entry.id == id).cloned();
    let mut chain: Vec<TranscriptEntry> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    let mut current = match leaf_id {
        Some(leaf_id) => find(leaf_id),
        None => entries.last().cloned(),
    };
    while let Some(entry) = current {
        if seen.contains(&entry.id) {
            break;
        }
        seen.push(entry.id.clone());
        let parent = entry.parent_id.clone().and_then(|parent| find(&parent));
        chain.push(entry);
        current = parent;
    }
    chain
}

/// `messageContent()`: only a message entry carries content.
pub fn message_content(entry: &TranscriptEntry) -> Option<&MessageContent> {
    if entry.entry_type != "message" {
        return None;
    }
    entry.message.as_ref().and_then(|message| message.content.as_ref())
}

/// `contentBlocks()`.
pub fn content_blocks(content: Option<&MessageContent>) -> &[ContentBlock] {
    match content {
        Some(MessageContent::Blocks(blocks)) => blocks,
        _ => &[],
    }
}

/// `textOf()`: a block's text, when it is a text block.
pub fn text_of(block: &ContentBlock) -> Option<&str> {
    match block.block_type.as_deref() {
        Some("text") => block.text.as_deref(),
        _ => None,
    }
}

/// `userText()`: a user message's text, with images named (their bytes never enter
/// the quote).
pub fn user_text(content: Option<&MessageContent>) -> String {
    if let Some(MessageContent::Text(text)) = content {
        return text.trim().to_string();
    }
    let blocks = content_blocks(content);
    let mut parts: Vec<&str> = Vec::new();
    for block in blocks {
        if let Some(text) = text_of(block) {
            if !text.is_empty() {
                parts.push(text);
            }
        }
    }
    if blocks
        .iter()
        .any(|block| block.block_type.as_deref() == Some("image"))
    {
        parts.push("[image]");
    }
    parts.join("\n").trim().to_string()
}

/// `assistantText()`.
pub fn assistant_text(content: Option<&MessageContent>) -> String {
    content_blocks(content)
        .iter()
        .filter_map(text_of)
        .filter(|part| !part.is_empty())
        .collect::<Vec<&str>>()
        .join("\n")
        .trim()
        .to_string()
}

/// `quotedMessages()`: the quotable messages of a newest-first chain, returned
/// oldest first — the quote reads in the order the conversation happened.
pub fn quoted_messages(chain: &[TranscriptEntry]) -> Vec<QuotedMessage> {
    let mut messages: Vec<QuotedMessage> = Vec::new();
    for entry in chain.iter().rev() {
        if entry.entry_type != "message" {
            continue;
        }
        let role = entry.message.as_ref().and_then(|message| message.role.as_deref());
        match role {
            Some("user") => {
                let text = user_text(message_content(entry));
                if !text.is_empty() {
                    messages.push(QuotedMessage {
                        label: USER_LABEL.to_string(),
                        text,
                    });
                }
            }
            Some("assistant") => {
                // A turn that ends in a tool call is not the assistant's reply: its
                // text only narrates the calls the quote leaves out.
                if entry
                    .message
                    .as_ref()
                    .and_then(|message| message.stop_reason.as_deref())
                    == Some("toolUse")
                {
                    continue;
                }
                let text = assistant_text(message_content(entry));
                if !text.is_empty() {
                    messages.push(QuotedMessage {
                        label: ASSISTANT_LABEL.to_string(),
                        text,
                    });
                }
            }
            // toolResult, system, custom and bashExecution messages carry no reply.
            _ => {}
        }
    }
    messages
}

/// `turnsOf()`: the quotable messages grouped into turns, as message positions —
/// a turn starts at a user message and runs through the replies up to the next
/// one. An assistant reply with no user message before it opens a turn of its own,
/// so nothing is dropped on the way in.
pub fn turns_of(messages: &[QuotedMessage]) -> Vec<Vec<usize>> {
    let mut turns: Vec<Vec<usize>> = Vec::new();
    for (index, message) in messages.iter().enumerate() {
        if message.label == USER_LABEL || turns.is_empty() {
            turns.push(vec![index]);
        } else if let Some(last) = turns.last_mut() {
            last.push(index);
        }
    }
    turns
}

/// `omittedNote()`: the line where the quote was cut, saying how many messages are
/// not in it.
pub fn omitted_note(count: usize) -> String {
    format!(
        "… {} {} omitted …",
        count,
        if count == 1 { "message" } else { "messages" }
    )
}

/// `cutToFit()`: cut the given messages so their text fits `room` characters —
/// the shortest first takes all it needs, the rest share what is left.
fn cut_to_fit(rendered: &mut [String], indexes: &[usize], room: usize) {
    let mut shortest_first: Vec<usize> = indexes.to_vec();
    shortest_first.sort_by_key(|index| utf16_len(&rendered[*index]));
    let total = shortest_first.len();
    let mut room = room as f64;
    for (position, index) in shortest_first.iter().enumerate() {
        let share = ((room / (total - position) as f64).floor()).max(1.0) as usize;
        rendered[*index] = shorten(&rendered[*index], share);
        room -= utf16_len(&rendered[*index]) as f64;
    }
}

/// The running totals of `chars` and `count` in `sessionToMarkdown()`.
struct Taken {
    chars: usize,
    count: usize,
}

impl Taken {
    fn cost(&self, turn: &[usize], rendered: &[String]) -> usize {
        turn.iter()
            .map(|index| utf16_len(&rendered[*index]) + 2)
            .sum()
    }

    fn fits(&self, turn: &[usize], rendered: &[String], limit_chars: f64, limit_messages: f64) -> bool {
        ((self.chars + self.cost(turn, rendered)) as f64) <= limit_chars
            && ((self.count + turn.len()) as f64) <= limit_messages
    }

    fn take(&mut self, turn: &[usize], rendered: &[String]) {
        self.chars += self.cost(turn, rendered);
        self.count += turn.len();
    }
}

/// `sessionToMarkdown()`.
pub fn session_to_markdown(
    entries: &[TranscriptEntry],
    leaf_id: Option<&str>,
    max_messages: Option<usize>,
    max_chars: Option<usize>,
) -> SessionMarkdownResult {
    let max_messages = max_messages.unwrap_or(TRANSCRIPT_MAX_MESSAGES);
    let max_chars = max_chars.unwrap_or(TRANSCRIPT_MAX_CHARS);
    let messages = quoted_messages(&newest_chain(entries, leaf_id));
    if messages.is_empty() {
        return SessionMarkdownResult::default();
    }
    // One message may not outgrow the whole quote.
    let mut rendered: Vec<String> = messages
        .iter()
        .map(|message| shorten(&format!("{} {}", message.label, message.text), max_chars))
        .collect();

    let result = |rendered: &[String], head: &[usize], tail: &[usize]| -> SessionMarkdownResult {
        let omitted = messages.len() - head.len() - tail.len();
        let mut pieces: Vec<String> = Vec::new();
        pieces.extend(head.iter().map(|index| rendered[*index].clone()));
        if omitted > 0 {
            pieces.push(omitted_note(omitted));
        }
        pieces.extend(tail.iter().map(|index| rendered[*index].clone()));
        SessionMarkdownResult {
            markdown: pieces.join("\n\n"),
            message_count: messages.len(),
            omitted_messages: omitted,
        }
    };

    // Under both caps the quote is the whole conversation (#1716).
    let full_chars: usize = rendered.iter().map(|line| utf16_len(line)).sum::<usize>()
        + rendered.len().saturating_sub(1) * 2;
    if messages.len() <= max_messages && full_chars <= max_chars {
        let all: Vec<usize> = (0..messages.len()).collect();
        return result(&rendered, &[], &all);
    }

    // Over a cap: the beginning and the recent end in whole turns, so no reply
    // loses its question, and the note between them. A message costs its text and
    // the blank line after it; the note's room is set aside up front (its count can
    // only be shorter than the branch's).
    let turns = turns_of(&messages);
    let room = max_chars.saturating_sub(utf16_len(&omitted_note(messages.len())));
    let mut taken = Taken { chars: 0, count: 0 };
    // The beginning gets at most a quarter, so the recent end, what a reader
    // quoting a session usually carries on from, keeps most of the room.
    let mut first = 0usize;
    while first + 1 < turns.len()
        && taken.fits(
            &turns[first],
            &rendered,
            room as f64 / 4.0,
            max_messages as f64 / 4.0,
        )
    {
        taken.take(&turns[first], &rendered);
        first += 1;
    }
    let mut last = turns.len();
    while last > first
        && taken.fits(&turns[last - 1], &rendered, room as f64, max_messages as f64)
    {
        last -= 1;
        taken.take(&turns[last], &rendered);
    }
    if last == turns.len() {
        // The newest turn does not fit beside the beginning: it comes first.
        first = 0;
        taken = Taken { chars: 0, count: 0 };
        while last > 0 && taken.fits(&turns[last - 1], &rendered, room as f64, max_messages as f64) {
            last -= 1;
            taken.take(&turns[last], &rendered);
        }
    }
    if last == turns.len() {
        // The newest turn does not fit even beside nothing: it is quoted alone, its
        // messages cut to share the room.
        let newest_turn = &turns[turns.len() - 1];
        let start = newest_turn.len().saturating_sub(max_messages);
        let newest: Vec<usize> = newest_turn[start..].to_vec();
        let omitted = messages.len() > newest.len();
        let budget = if omitted {
            room.saturating_sub(2)
        } else {
            max_chars
        };
        cut_to_fit(
            &mut rendered,
            &newest,
            budget.saturating_sub(newest.len().saturating_sub(1) * 2),
        );
        return result(&rendered, &[], &newest);
    }
    // What the recent end could not use goes to the beginning.
    while first < last
        && taken.fits(&turns[first], &rendered, room as f64, max_messages as f64)
    {
        taken.take(&turns[first], &rendered);
        first += 1;
    }
    let head: Vec<usize> = turns[..first].iter().flatten().copied().collect();
    let tail: Vec<usize> = turns[last..].iter().flatten().copied().collect();
    result(&rendered, &head, &tail)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user(id: &str, parent: Option<&str>, text: &str) -> TranscriptEntry {
        TranscriptEntry {
            id: id.into(),
            parent_id: parent.map(str::to_string),
            entry_type: "message".into(),
            message: Some(MarkdownMessage {
                role: Some("user".into()),
                stop_reason: None,
                content: Some(MessageContent::Blocks(vec![ContentBlock {
                    block_type: Some("text".into()),
                    text: Some(text.into()),
                }])),
            }),
        }
    }

    fn assistant(id: &str, parent: Option<&str>, text: &str, stop_reason: Option<&str>) -> TranscriptEntry {
        TranscriptEntry {
            id: id.into(),
            parent_id: parent.map(str::to_string),
            entry_type: "message".into(),
            message: Some(MarkdownMessage {
                role: Some("assistant".into()),
                stop_reason: stop_reason.map(str::to_string),
                content: Some(MessageContent::Blocks(vec![ContentBlock {
                    block_type: Some("text".into()),
                    text: Some(text.into()),
                }])),
            }),
        }
    }

    fn tool_result(id: &str, parent: Option<&str>) -> TranscriptEntry {
        TranscriptEntry {
            id: id.into(),
            parent_id: parent.map(str::to_string),
            entry_type: "message".into(),
            message: Some(MarkdownMessage {
                role: Some("toolResult".into()),
                stop_reason: None,
                content: Some(MessageContent::Blocks(vec![ContentBlock {
                    block_type: Some("text".into()),
                    text: Some("tool output".into()),
                }])),
            }),
        }
    }

    #[test]
    fn a_conversation_quotes_its_users_and_final_replies_only() {
        let entries = vec![
            user("u1", None, "hello"),
            assistant("a1", Some("u1"), "hi", None),
            user("u2", Some("a1"), "run it"),
            assistant("a2", Some("u2"), "running", Some("toolUse")),
            tool_result("t1", Some("a2")),
            assistant("a3", Some("t1"), "done", None),
        ];
        let rendered = session_to_markdown(&entries, Some("a3"), None, None);
        assert_eq!(
            rendered.markdown,
            "User: hello\n\nAssistant: hi\n\nUser: run it\n\nAssistant: done"
        );
        assert_eq!(rendered.message_count, 4);
        assert_eq!(rendered.omitted_messages, 0);
    }

    #[test]
    fn the_chain_follows_parents_and_without_a_leaf_starts_at_the_last_entry() {
        let entries = vec![
            user("u1", None, "hello"),
            assistant("a1", Some("u1"), "hi", None),
            user("u2", Some("u1"), "another branch"),
        ];
        let chain = newest_chain(&entries, Some("a1"));
        assert_eq!(chain.iter().map(|entry| entry.id.as_str()).collect::<Vec<_>>(), ["a1", "u1"]);
        let chain = newest_chain(&entries, None);
        assert_eq!(chain[0].id, "u2");
        assert_eq!(chain.len(), 2);
    }

    #[test]
    fn images_are_named_and_plain_string_content_is_read() {
        let content = MessageContent::Blocks(vec![
            ContentBlock { block_type: Some("text".into()), text: Some("look".into()) },
            ContentBlock { block_type: Some("image".into()), text: None },
        ]);
        assert_eq!(user_text(Some(&content)), "look\n[image]");
        assert_eq!(
            user_text(Some(&MessageContent::Text("  old style  ".into()))),
            "old style"
        );
        assert_eq!(user_text(None), "");
    }

    #[test]
    fn the_omitted_note_counts_messages() {
        assert_eq!(omitted_note(1), "… 1 message omitted …");
        assert_eq!(omitted_note(5), "… 5 messages omitted …");
    }

    #[test]
    fn turns_start_at_user_messages_and_a_leading_reply_opens_its_own() {
        let messages = vec![
            QuotedMessage { label: ASSISTANT_LABEL.into(), text: "orphan".into() },
            QuotedMessage { label: USER_LABEL.into(), text: "q".into() },
            QuotedMessage { label: ASSISTANT_LABEL.into(), text: "a".into() },
        ];
        assert_eq!(turns_of(&messages), vec![vec![0], vec![1, 2]]);
    }

    #[test]
    fn a_session_under_the_caps_is_quoted_whole() {
        let entries = vec![
            user("u1", None, "hello"),
            assistant("a1", Some("u1"), "hi", None),
        ];
        let rendered = session_to_markdown(&entries, Some("a1"), None, None);
        assert_eq!(rendered.omitted_messages, 0);
        assert_eq!(rendered.markdown, "User: hello\n\nAssistant: hi");
        assert_eq!(TRANSCRIPT_MAX_MESSAGES, 300);
        assert_eq!(TRANSCRIPT_MAX_CHARS, 40_000);
    }

    #[test]
    fn over_the_message_cap_the_beginning_and_the_recent_end_are_kept() {
        let mut entries: Vec<TranscriptEntry> = Vec::new();
        let mut parent: Option<String> = None;
        for index in 0..20 {
            let user_id = format!("u{}", index);
            entries.push(user(&user_id, parent.as_deref(), &format!("question {}", index)));
            let assistant_id = format!("a{}", index);
            entries.push(assistant(
                &assistant_id,
                Some(&user_id),
                &format!("answer {}", index),
                None,
            ));
            parent = Some(assistant_id);
        }
        let leaf = entries.last().unwrap().id.clone();
        // 40 messages: the head keeps its first turn (a quarter of 10 messages is
        // 2.5), the recent end keeps whole turns until 10 messages are taken.
        let rendered = session_to_markdown(&entries, Some(&leaf), Some(10), None);
        assert_eq!(rendered.message_count, 40);
        assert_eq!(rendered.omitted_messages, 28);
        assert!(rendered.markdown.starts_with("User: question 0"));
        assert!(rendered.markdown.ends_with("Assistant: answer 19"));
        assert!(rendered.markdown.contains("… 28 messages omitted …"));
        // Whole turns only: the kept head ends with a reply, never with a question.
        let head = rendered.markdown.split("\n\n").take(2).collect::<Vec<&str>>();
        assert!(head[0].starts_with("User:"));
        assert!(head[1].starts_with("Assistant:"));
    }

    #[test]
    fn a_single_message_over_the_char_cap_is_cut_with_an_ellipsis() {
        let long = "x".repeat(100);
        let entries = vec![user("u1", None, &long)];
        let rendered = session_to_markdown(&entries, Some("u1"), None, Some(20));
        assert_eq!(rendered.message_count, 1);
        assert!(rendered.markdown.ends_with('…'));
        assert!(utf16_len(&rendered.markdown) <= 20);
        assert_eq!(shorten("hello", 10), "hello");
        assert_eq!(shorten("hello world", 5), "hell…");
        assert_eq!(shorten("hello", 0), "…");
    }

    #[test]
    fn the_utf16_budget_never_splits_a_surrogate_pair() {
        assert_eq!(utf16_len("a😀b"), 4);
        assert_eq!(slice_text("a😀b", 0, 2), "a");
        assert_eq!(slice_text("a😀b", 1, 3), "😀");
    }

    #[test]
    fn an_empty_branch_renders_nothing() {
        let rendered = session_to_markdown(&[], None, None, None);
        assert_eq!(rendered, SessionMarkdownResult::default());
    }
}
