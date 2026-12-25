//! Translated from pi-web lib/session-title.ts, function by function.
//!
//! The title a session is named with: the transcript the title model reads, the
//! request it is asked with, and the cleanup of what comes back. The model call
//! itself (`streamFunction`, the `AbortController` and its timeout) is the host's.

use crate::lib::tool_fields::JsonValue;
use crate::lib::types::AssistantMessage;

/// `TITLE_TIMEOUT_MS`.
pub const TITLE_TIMEOUT_MS: f64 = 90_000.0;
/// `TITLE_MAX_TOKENS`: the title's own text. Only a request without thinking is
/// capped: see `buildTitleRequest`.
pub const TITLE_MAX_TOKENS: f64 = 256.0;
/// `MAX_TITLE_LENGTH`.
pub const MAX_TITLE_LENGTH: usize = 80;

// Per-message caps. A title needs what the user asked for (every user turn, including
// mid-session pivots) and what came out of it (the last reply); the replies in between
// only need their opening line. Tool calls and results are dropped outright: they
// dominate the token count and say nothing about intent.
pub const USER_CHARS: usize = 800;
pub const ASSISTANT_CHARS: usize = 300;
pub const LAST_ASSISTANT_CHARS: usize = 600;
pub const SUMMARY_CHARS: usize = 600;
// Total budget across all messages. Without it the transcript still grows with the
// session, and a long session ends up costing more than replaying a cached prefix
// would have.
pub const TRANSCRIPT_CHARS: usize = 6000;
/// Share of the budget reserved for the opening turns: a session often states its goal
/// early and then drifts into routine follow-ups, so spending the whole budget on the
/// newest turns can title a session after its last chore.
pub fn transcript_head_chars() -> usize {
    (TRANSCRIPT_CHARS as f64 * 0.4).round() as usize
}

/// `TITLE_SYSTEM_PROMPT`.
pub const TITLE_SYSTEM_PROMPT: &str = "You name chat sessions from a transcript. Reply with the title only.";

/// `ELISION`.
pub const ELISION: &str = "[…]";
/// `IMAGE_PLACEHOLDER`.
pub const IMAGE_PLACEHOLDER: &str = "[image]";

/// `TITLE_PROMPT`.
pub const TITLE_PROMPT: &str = "Create a concise title for this session based on the conversation above.

Requirements:
- Match the primary language used by the user.
- Describe the user's concrete goal or the outcome, not the act of chatting.
- Use 4-12 words for space-separated languages, or 8-24 characters for CJK text when practical.
- Do not call any tools.
- Return only the title as plain text, with no quotes, label, markdown, or explanation.";

/// `GeneratedSessionTitle`.
#[derive(Clone, Debug, PartialEq)]
pub struct GeneratedSessionTitle {
    pub title: String,
    pub usage: Option<TitleUsage>,
}

/// The usage a title request is billed for.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TitleUsage {
    pub input: f64,
    pub output: f64,
    pub cache_read: f64,
    pub cache_write: f64,
    pub total: f64,
}

/// The model a title is asked of, as far as its thinking levels matter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TitleModel {
    /// `Model["reasoning"]`.
    pub reasoning: bool,
    /// `Model["api"]`.
    pub api: String,
    pub id: String,
    /// `getSupportedThinkingLevels(model)`: ascending cost order.
    pub supported_levels: Vec<String>,
}

/// `resolveTitleThinkingLevel()`: naming is a short classification task, so thinking
/// only adds latency and tokens — use the cheapest level the model actually supports.
/// Gemini rejects "minimal" and its SDK emits that level when thinking is disabled, so
/// it skips to the next supported level instead.
pub fn resolve_title_thinking_level(model: &TitleModel) -> String {
    if !model.reasoning {
        return "off".to_string();
    }
    let rejects_minimal = model.api == "google-generative-ai" || model.id.to_lowercase().contains("gemini");
    let usable: Vec<String> = if rejects_minimal {
        model
            .supported_levels
            .iter()
            .filter(|level| *level != "off" && *level != "minimal")
            .cloned()
            .collect()
    } else {
        model.supported_levels.clone()
    };
    usable
        .into_iter()
        .next()
        .or_else(|| model.supported_levels.first().cloned())
        .unwrap_or_else(|| "off".to_string())
}

/// What `buildTitleRequest()` sets on the one-shot request.
#[derive(Clone, Debug, PartialEq)]
pub struct TitleRequestOptions {
    /// Set only for a request without thinking (#2145).
    pub max_tokens: Option<f64>,
    pub cache_retention: String,
    pub thinking: Option<String>,
    pub transport: Option<String>,
    pub max_retry_delay_ms: Option<f64>,
}

/// `buildTitleRequest()`: one-shot stream options for a title request — a short system
/// prompt, one user turn, no tools, a fresh session id, and cacheRetention "none". The
/// request is too small and too unique to reuse the live session's prefix or write a
/// cache nobody will read.
///
/// A request with thinking leaves `maxTokens` to the model, as pi's summarization
/// does: most providers send it as one ceiling for thinking and text together, so a
/// small cap is spent on thinking and no title comes back (#2145).
pub fn build_title_request_options(model: &TitleModel, transport: Option<&str>, max_retry_delay_ms: Option<f64>) -> TitleRequestOptions {
    let thinking_level = resolve_title_thinking_level(model);
    let thinking_off = thinking_level == "off";
    TitleRequestOptions {
        max_tokens: if thinking_off {
            Some(TITLE_MAX_TOKENS)
        } else {
            None
        },
        cache_retention: "none".to_string(),
        thinking: if thinking_off {
            None
        } else {
            Some(thinking_level)
        },
        transport: transport.map(str::to_string),
        max_retry_delay_ms,
    }
}

/// The one user turn a title request sends: the transcript, then the prompt.
pub fn title_request_text(transcript: &str) -> String {
    format!("{}\n\n{}", transcript, TITLE_PROMPT)
}

/// `textOf()`: a message's text, with an image marker for the images it carries.
pub fn text_of(content: &JsonValue) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut images = 0usize;
    match content {
        JsonValue::Text(text) => return text.clone(),
        JsonValue::Array(blocks) => {
            for block in blocks {
                let JsonValue::Object(entries) = block else {
                    continue;
                };
                let field = |key: &str| {
                    entries
                        .iter()
                        .find(|(name, _)| name == key)
                        .map(|(_, value)| value)
                };
                match field("type") {
                    Some(JsonValue::Text(block_type)) if block_type == "text" => {
                        if let Some(JsonValue::Text(text)) = field("text") {
                            parts.push(text.clone());
                        }
                    }
                    Some(JsonValue::Text(block_type)) if block_type == "image" => images += 1,
                    _ => {}
                }
            }
        }
        _ => return String::new(),
    }
    let text = parts.join("\n");
    let text = text.trim();
    if images == 0 {
        return text.to_string();
    }
    let marker = if images == 1 {
        IMAGE_PLACEHOLDER.to_string()
    } else {
        format!("{} ×{}", IMAGE_PLACEHOLDER, images)
    };
    if text.is_empty() {
        marker
    } else {
        format!("{}\n{}", text, marker)
    }
}

/// `clip()`: at most `max` characters (code points), an ellipsis when cut.
pub fn clip(text: &str, max: usize) -> String {
    let characters: Vec<char> = text.chars().collect();
    if characters.len() <= max {
        return text.to_string();
    }
    format!("{}…", characters[..max].iter().collect::<String>())
}

/// `boundTranscript()`: a title needs the goal the session opened with and the outcome
/// it reached. The middle is what makes a long session expensive, so keep both ends and
/// drop it. Cost and latency then stop tracking session length.
fn utf16_len(value: &str) -> usize {
    value.encode_utf16().count()
}

pub fn bound_transcript(lines: &[String]) -> String {
    let joined = lines.join("\n\n");
    if utf16_len(&joined) <= TRANSCRIPT_CHARS || lines.len() < 2 {
        return joined;
    }

    let mut head: Vec<String> = Vec::new();
    let mut used = utf16_len(ELISION) + 4;
    let mut next = 0;
    // The first line always survives, however long the session is.
    while next < lines.len() {
        let size = used + utf16_len(&lines[next]) + 2;
        if !head.is_empty() && size > transcript_head_chars() {
            break;
        }
        head.push(lines[next].clone());
        used = size;
        next += 1;
    }

    let mut tail: Vec<String> = Vec::new();
    let mut index = lines.len();
    while index > next {
        index -= 1;
        let size = used + utf16_len(&lines[index]) + 2;
        if size > TRANSCRIPT_CHARS {
            break;
        }
        tail.insert(0, lines[index].clone());
        used = size;
    }

    // Everything fit after all: the budget only looked tight because of joins.
    if next + tail.len() >= lines.len() {
        return joined;
    }
    let mut kept = head;
    kept.push(ELISION.to_string());
    kept.extend(tail);
    kept.join("\n\n")
}

/// A message as the title's transcript reads it: pi's roles, plus the summaries.
#[derive(Clone, Debug, PartialEq)]
pub struct TitleMessage {
    pub role: String,
    /// `string | (TextContent | ImageContent)[]`.
    pub content: JsonValue,
    /// `bashExecution.command`.
    pub command: Option<String>,
    /// `compactionSummary`/`branchSummary` text.
    pub summary: Option<String>,
    /// `custom.display`: a message shown in the chat.
    pub display: Option<bool>,
}

impl TitleMessage {
    pub fn text(&self) -> String {
        text_of(&self.content)
    }
}

/// `lineForMessage()`: the line a message contributes, or none.
pub fn line_for_message(message: &TitleMessage, is_last_assistant: bool) -> Option<String> {
    match message.role.as_str() {
        "compactionSummary" | "branchSummary" => {
            let summary = message.summary.as_deref().unwrap_or("").trim();
            if summary.is_empty() {
                return None;
            }
            Some(format!("[Earlier summary] {}", clip(summary, SUMMARY_CHARS)))
        }
        "custom" => {
            let text = message.text();
            let text = text.trim();
            if text.is_empty() {
                None
            } else {
                Some(format!("[Extension message] {}", clip(text, USER_CHARS)))
            }
        }
        "bashExecution" => {
            let command = message.command.as_deref().unwrap_or("").trim();
            if command.is_empty() {
                None
            } else {
                Some(format!("User: {}", clip(&format!("Ran `{}`", command), USER_CHARS)))
            }
        }
        "user" | "assistant" => {
            let text = message.text();
            let text = text.trim();
            if text.is_empty() {
                return None;
            }
            if message.role == "user" {
                Some(format!("User: {}", clip(text, USER_CHARS)))
            } else {
                let cap = if is_last_assistant {
                    LAST_ASSISTANT_CHARS
                } else {
                    ASSISTANT_CHARS
                };
                Some(format!("Assistant: {}", clip(text, cap)))
            }
        }
        _ => None,
    }
}

/// `buildTitleTranscript()`: flatten the session into the plain-text transcript the
/// title model reads.
///
/// What an extension sent (`role: "custom"`) is not the user's words: loaded context,
/// check notices and subagent reports would use up the budget and set the title's
/// language (#2196). A message shown in the chat still names a session that has
/// nothing from the user, such as one an extension command started; a hidden one never
/// does.
pub fn build_title_transcript(messages: &[TitleMessage]) -> String {
    let mut last_assistant: Option<usize> = None;
    for (index, message) in messages.iter().enumerate() {
        if message.role == "assistant" && !message.text().trim().is_empty() {
            last_assistant = Some(index);
        }
    }

    let has_user_words = messages.iter().any(|message| {
        message.role == "user"
            || message.role == "compactionSummary"
            || message.role == "branchSummary"
    });
    let mut lines: Vec<String> = Vec::new();
    for (index, message) in messages.iter().enumerate() {
        if message.role == "custom" && (has_user_words || message.display != Some(true)) {
            continue;
        }
        if let Some(line) = line_for_message(message, last_assistant == Some(index)) {
            lines.push(line);
        }
    }
    bound_transcript(&lines)
}

/// `stripWrappingQuotes()`.
pub fn strip_wrapping_quotes(value: &str) -> String {
    let pairs = [
        ('"', '"'),
        ('\'', '\''),
        ('`', '`'),
        ('\u{201c}', '\u{201d}'),
        ('\u{300c}', '\u{300d}'),
        ('\u{300e}', '\u{300f}'),
    ];
    for (start, end) in pairs {
        let characters: Vec<char> = value.chars().collect();
        if characters.len() > 2
            && characters.first() == Some(&start)
            && characters.last() == Some(&end)
        {
            return characters[1..characters.len() - 1]
                .iter()
                .collect::<String>()
                .trim()
                .to_string();
        }
    }
    value.to_string()
}

/// ```` ```(?:[^\s`]*[ \t]*\r?\n|json|text)?\s*([\s\S]*?)\s*``` ````: the fenced block's
/// body, when the whole value is one fence.
fn fenced_body(value: &str) -> Option<String> {
    let inner = value.strip_prefix("```")?;
    let inner = inner.strip_suffix("```")?;
    // The word after an opening fence on its own line is the info string
    // (```markdown, ```plaintext), never the title; a one-line fence has none.
    let info_end = match inner.find('\n') {
        Some(index) => index,
        None => {
            // A one-line fence has no info string, but `json`/`text` may still be
            // written as one.
            let lower = inner.to_lowercase();
            let info_length = if lower.starts_with("json") {
                4
            } else if lower.starts_with("text") {
                4
            } else {
                0
            };
            let rest = &inner[info_length..];
            let body = if info_length > 0 && (rest.starts_with(' ') || rest.starts_with('\t')) {
                rest
            } else {
                inner
            };
            return Some(body.trim().to_string());
        }
    };
    let info = &inner[..info_end];
    if info.chars().any(|c| c.is_whitespace() && c != ' ' && c != '\t') {
        return None;
    }
    Some(inner[info_end + 1..].trim().to_string())
}

/// `parseGeneratedSessionTitle()`: the title a model's reply holds.
pub fn parse_generated_session_title(raw: &str) -> Result<String, String> {
    let mut value = raw.trim().to_string();
    if let Some(body) = fenced_body(&value) {
        value = body;
    }

    if value.starts_with('{') {
        if let Some(title) = json_title_field(&value) {
            value = title.trim().to_string();
        }
    }

    // The first line only: `split(/\r?\n/, 1)[0]` — a lone `\r` is not a break
    // here and is folded to a space below.
    value = value
        .split('\n')
        .next()
        .unwrap_or("")
        .trim_end_matches('\r')
        .to_string();
    value = strip_title_prefix(&value);
    value = strip_wrapping_quotes(&value)
        .split_whitespace()
        .collect::<Vec<&str>>()
        .join(" ");
    value = value.trim().trim_end_matches(['。', '.', '!']).trim().to_string();

    if !value.chars().any(|c| c.is_alphanumeric()) {
        return Err("The model did not return a usable session title".to_string());
    }

    let characters: Vec<char> = value.chars().collect();
    if characters.len() > MAX_TITLE_LENGTH {
        value = characters[..MAX_TITLE_LENGTH]
            .iter()
            .collect::<String>()
            .trim()
            .to_string();
    }
    Ok(value)
}

/// `value.replace(/^(?:session\s+title|title|标题)\s*[:：-]\s*/i, "")`: the prefix
/// needs the separator; "title text" (no `:`/`-`) is left alone.
fn strip_title_prefix(value: &str) -> String {
    let strip_separator = |rest: &str| -> Option<String> {
        let rest = rest.trim_start();
        let rest = rest.strip_prefix([':', '：', '-'])?;
        Some(rest.trim_start().to_string())
    };
    let lowered = value.to_lowercase();
    // `session\s+title`, with any whitespace run between the words.
    if lowered.starts_with("session") {
        let after_session = &value["session".len()..];
        let whitespace = after_session.len() - after_session.trim_start().len();
        let after_whitespace = &after_session[whitespace..];
        if whitespace > 0 && after_whitespace.to_lowercase().starts_with("title") {
            if let Some(stripped) = strip_separator(&after_whitespace["title".len()..]) {
                return stripped;
            }
        }
    }
    if lowered.starts_with("title") {
        if let Some(stripped) = strip_separator(&value["title".len()..]) {
            return stripped;
        }
    }
    if value.starts_with("标题") {
        if let Some(stripped) = strip_separator(&value["标题".len()..]) {
            return stripped;
        }
    }
    value.to_string()
}

/// `JSON.parse(value).title` when it is a string: the two-field object a model may
/// answer with.
fn json_title_field(value: &str) -> Option<String> {
    let text = value.trim();
    let text = text.strip_prefix('{')?;
    let text = text.strip_suffix('}')?;
    let key = text.find("\"title\"")?;
    let rest = text[key + "\"title\"".len()..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                other => out.push(other),
            },
            ch => out.push(ch),
        }
    }
    None
}

/// `titleFromAssistant()`: the title, or the error the request is failed with.
pub fn title_from_assistant(message: &AssistantMessage) -> Result<GeneratedSessionTitle, String> {
    match message.stop_reason.as_deref() {
        Some("error") => {
            return Err(message
                .error_message
                .clone()
                .filter(|message| !message.is_empty())
                .unwrap_or_else(|| "The title model request failed".to_string()))
        }
        Some("aborted") => return Err("Session title generation timed out".to_string()),
        _ => {}
    }
    let text = message
        .content
        .iter()
        .filter_map(|block| match block {
            crate::lib::types::AssistantContentBlock::Text(text) => Some(text.text.clone()),
            _ => None,
        })
        .collect::<Vec<String>>()
        .join("\n");
    let text = text.trim();
    if text.is_empty() {
        return Err("The model did not return a session title".to_string());
    }
    let usage = message.usage.as_ref().map(|usage| TitleUsage {
        input: usage.input,
        output: usage.output,
        cache_read: usage.cache_read,
        cache_write: usage.cache_write,
        total: usage.input + usage.output + usage.cache_read + usage.cache_write,
    });
    Ok(GeneratedSessionTitle {
        title: parse_generated_session_title(text)?,
        usage,
    })
}

// TODO(untranslated): generateSessionTitle() — `getApiKey`, `streamFunction`,
// `normalizeContext`, the `AbortController` and its 90 s `setTimeout` are the SDK's
// and the page's; the transcript, the request's options and the reply's cleanup are
// above.

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lib::types::{AssistantContentBlock, AgentUsage, AssistantMessage, TextContent};

    fn text_block(text: &str) -> JsonValue {
        JsonValue::Object(vec![
            ("type".to_string(), JsonValue::Text("text".to_string())),
            ("text".to_string(), JsonValue::Text(text.to_string())),
        ])
    }

    fn image_block() -> JsonValue {
        JsonValue::Object(vec![
            ("type".to_string(), JsonValue::Text("image".to_string())),
            ("data".to_string(), JsonValue::Text("AA==".to_string())),
        ])
    }

    fn user(text: &str) -> TitleMessage {
        TitleMessage {
            role: "user".into(),
            content: JsonValue::Array(vec![text_block(text)]),
            command: None,
            summary: None,
            display: None,
        }
    }

    fn assistant(text: &str) -> TitleMessage {
        TitleMessage {
            role: "assistant".into(),
            content: JsonValue::Array(vec![text_block(text)]),
            command: None,
            summary: None,
            display: None,
        }
    }

    #[test]
    fn the_cheapest_supported_thinking_level_is_used() {
        let mut model = TitleModel {
            reasoning: false,
            api: "openai-completions".into(),
            id: "gpt".into(),
            supported_levels: vec!["off".into(), "low".into()],
        };
        assert_eq!(resolve_title_thinking_level(&model), "off");
        model.reasoning = true;
        assert_eq!(resolve_title_thinking_level(&model), "off");
        // Gemini skips off and minimal.
        model.api = "google-generative-ai".into();
        model.supported_levels = vec!["off".into(), "minimal".into(), "low".into()];
        assert_eq!(resolve_title_thinking_level(&model), "low");
        // By id too.
        model.api = "openai-completions".into();
        model.id = "gemini-2.5-pro".into();
        assert_eq!(resolve_title_thinking_level(&model), "low");
        // Only off/minimal supported: the first supported level anyway.
        model.supported_levels = vec!["minimal".into(), "off".into()];
        assert_eq!(resolve_title_thinking_level(&model), "minimal");
        model.supported_levels = Vec::new();
        assert_eq!(resolve_title_thinking_level(&model), "off");
    }

    #[test]
    fn a_request_without_thinking_caps_its_tokens_and_asks_for_none() {
        let model = TitleModel {
            reasoning: false,
            api: "openai-completions".into(),
            id: "gpt".into(),
            supported_levels: vec!["off".into()],
        };
        let options = build_title_request_options(&model, Some("sse"), Some(1000.0));
        assert_eq!(options.max_tokens, Some(TITLE_MAX_TOKENS));
        assert_eq!(options.cache_retention, "none");
        assert_eq!(options.thinking, None);
        assert_eq!(options.transport.as_deref(), Some("sse"));
        assert_eq!(options.max_retry_delay_ms, Some(1000.0));

        let thinking = TitleModel {
            reasoning: true,
            supported_levels: vec!["low".into()],
            ..model
        };
        let options = build_title_request_options(&thinking, None, None);
        assert_eq!(options.max_tokens, None);
        assert_eq!(options.thinking.as_deref(), Some("low"));
        assert_eq!(transcript_head_chars(), 2400);
    }

    #[test]
    fn a_messages_text_carries_an_image_marker() {
        assert_eq!(text_of(&JsonValue::Text("hello".into())), "hello");
        assert_eq!(text_of(&JsonValue::Array(vec![text_block("a"), text_block("b")])), "a\nb");
        assert_eq!(text_of(&JsonValue::Array(vec![image_block()])), "[image]");
        assert_eq!(
            text_of(&JsonValue::Array(vec![text_block("see"), image_block(), image_block()])),
            "see\n[image] ×2"
        );
        assert_eq!(text_of(&JsonValue::Number(1.0)), "");
        assert_eq!(clip("abcdef", 3), "abc…");
        assert_eq!(clip("abc", 3), "abc");
    }

    #[test]
    fn a_long_transcript_keeps_its_head_and_its_recent_end() {
        let lines: Vec<String> = (0..40)
            .map(|index| format!("line {} {}", index, "x".repeat(300)))
            .collect();
        let bounded = bound_transcript(&lines);
        assert!(bounded.starts_with("line 0 "));
        assert!(bounded.contains(ELISION));
        assert!(bounded.ends_with(&lines[39]));
        assert!(bounded.chars().count() <= TRANSCRIPT_CHARS);
        // A short transcript is joined whole.
        assert_eq!(bound_transcript(&["a".to_string(), "b".to_string()]), "a\n\nb");
        assert_eq!(bound_transcript(&["a".to_string()]), "a");
    }

    #[test]
    fn each_role_contributes_its_own_line() {
        let last = assistant("done");
        assert_eq!(line_for_message(&user("  hi  "), false).unwrap(), "User: hi");
        assert_eq!(line_for_message(&assistant("ok"), false).unwrap(), "Assistant: ok");
        assert_eq!(line_for_message(&last, true).unwrap(), "Assistant: done");
        assert_eq!(line_for_message(&user("   "), false), None);
        let bash = TitleMessage {
            role: "bashExecution".into(),
            content: JsonValue::Null,
            command: Some(" ls ".into()),
            summary: None,
            display: None,
        };
        assert_eq!(line_for_message(&bash, false).unwrap(), "User: Ran `ls`");
        let empty_bash = TitleMessage {
            command: Some("  ".into()),
            ..bash.clone()
        };
        assert_eq!(line_for_message(&empty_bash, false), None);
        let summary = TitleMessage {
            role: "compactionSummary".into(),
            content: JsonValue::Null,
            command: None,
            summary: Some("earlier".into()),
            display: None,
        };
        assert_eq!(
            line_for_message(&summary, false).unwrap(),
            "[Earlier summary] earlier"
        );
        let custom = TitleMessage {
            role: "custom".into(),
            content: JsonValue::Text("note".into()),
            command: None,
            summary: None,
            display: Some(true),
        };
        assert_eq!(
            line_for_message(&custom, false).unwrap(),
            "[Extension message] note"
        );
        let tool_result = TitleMessage {
            role: "toolResult".into(),
            content: JsonValue::Text("out".into()),
            command: None,
            summary: None,
            display: None,
        };
        assert_eq!(line_for_message(&tool_result, false), None);
    }

    #[test]
    fn an_extension_message_only_names_a_session_without_user_words() {
        let custom = |text: &str, display: bool| TitleMessage {
            role: "custom".into(),
            content: JsonValue::Text(text.into()),
            command: None,
            summary: None,
            display: Some(display),
        };
        // The user spoke: the extension message is dropped.
        let with_user = vec![user("do it"), custom("loaded context", true)];
        assert_eq!(build_title_transcript(&with_user), "User: do it");
        // Nothing from the user, shown in the chat: it names the session.
        let shown = vec![custom("started by a command", true)];
        assert_eq!(
            build_title_transcript(&shown),
            "[Extension message] started by a command"
        );
        // Hidden: never.
        let hidden = vec![custom("loaded context", false)];
        assert_eq!(build_title_transcript(&hidden), "");
        // A summary counts as user words.
        let summary = TitleMessage {
            role: "branchSummary".into(),
            content: JsonValue::Null,
            command: None,
            summary: Some("earlier work".into()),
            display: None,
        };
        assert_eq!(
            build_title_transcript(&[summary, custom("context", true)]),
            "[Earlier summary] earlier work"
        );
    }

    #[test]
    fn the_reply_is_cleaned_into_a_title() {
        assert_eq!(parse_generated_session_title("Fix the login bug").unwrap(), "Fix the login bug");
        assert_eq!(
            parse_generated_session_title("  \"Fix the login bug.\"  ").unwrap(),
            "Fix the login bug"
        );
        assert_eq!(
            parse_generated_session_title("Title: Fix the bug\nand more").unwrap(),
            "Fix the bug"
        );
        assert_eq!(
            parse_generated_session_title("```markdown\nFix the bug\n```").unwrap(),
            "Fix the bug"
        );
        assert_eq!(
            parse_generated_session_title("```json\n{\"title\":\"Fix the bug\"}\n```").unwrap(),
            "Fix the bug"
        );
        assert_eq!(
            parse_generated_session_title("{\"title\":\"Fix the bug\"}").unwrap(),
            "Fix the bug"
        );
        assert_eq!(
            parse_generated_session_title("\u{300c}修复登录缺陷\u{300d}").unwrap(),
            "修复登录缺陷"
        );
        assert_eq!(parse_generated_session_title("fix   it").unwrap(), "fix it");
        assert_eq!(
            parse_generated_session_title("Fix the bug!!!").unwrap(),
            "Fix the bug"
        );
        assert!(parse_generated_session_title("  ...  ").is_err());
        assert_eq!(
            parse_generated_session_title(&"a".repeat(100)).unwrap().chars().count(),
            MAX_TITLE_LENGTH
        );
    }

    fn assistant_message(stop_reason: Option<&str>, text: &str) -> AssistantMessage {
        AssistantMessage {
            content: if text.is_empty() {
                Vec::new()
            } else {
                vec![AssistantContentBlock::Text(TextContent { text: text.into() })]
            },
            model: "m".into(),
            provider: "p".into(),
            stop_reason: stop_reason.map(str::to_string),
            error_message: None,
            timestamp: None,
            duration_ms: None,
            usage: Some(AgentUsage {
                input: 10.0,
                output: 2.0,
                cache_read: 1.0,
                cache_write: 0.0,
                cost: Default::default(),
            }),
        }
    }

    #[test]
    fn a_failed_or_empty_reply_is_an_error() {
        let mut failed = assistant_message(Some("error"), "");
        failed.error_message = Some("provider down".into());
        assert_eq!(title_from_assistant(&failed).unwrap_err(), "provider down");
        let mut failed_without_message = assistant_message(Some("error"), "");
        failed_without_message.error_message = None;
        assert_eq!(
            title_from_assistant(&failed_without_message).unwrap_err(),
            "The title model request failed"
        );
        assert_eq!(
            title_from_assistant(&assistant_message(Some("aborted"), "")).unwrap_err(),
            "Session title generation timed out"
        );
        assert_eq!(
            title_from_assistant(&assistant_message(None, "")).unwrap_err(),
            "The model did not return a session title"
        );
    }

    #[test]
    fn a_title_carries_its_usage() {
        let generated = title_from_assistant(&assistant_message(Some("stop"), "\"Fix it\"")).unwrap();
        assert_eq!(generated.title, "Fix it");
        let usage = generated.usage.unwrap();
        assert_eq!(usage.input, 10.0);
        assert_eq!(usage.output, 2.0);
        assert_eq!(usage.cache_read, 1.0);
        assert_eq!(usage.total, 13.0);
    }
}

#[cfg(test)]
mod session_title_depth_tests {
    use super::*;

    fn message(role: &str, content: &str) -> TitleMessage {
        TitleMessage {
            role: role.into(),
            content: JsonValue::Text(content.into()),
            command: None,
            summary: None,
            display: None,
        }
    }

    #[test]
    fn the_prefix_needs_its_separator() {
        assert_eq!(strip_title_prefix("Title: Hello"), "Hello");
        assert_eq!(strip_title_prefix("title - Hello"), "Hello");
        assert_eq!(strip_title_prefix("Session Title: Hello"), "Hello");
        assert_eq!(strip_title_prefix("session\ttitle：Hello"), "Hello");
        assert_eq!(strip_title_prefix("标题：你好"), "你好");
        assert_eq!(strip_title_prefix("标题- 你好"), "你好");
        // No separator: the words are part of the title.
        assert_eq!(strip_title_prefix("Title text"), "Title text");
        assert_eq!(strip_title_prefix("session title text"), "session title text");
        assert_eq!(strip_title_prefix("标题 文本"), "标题 文本");
    }

    #[test]
    fn fenced_replies_lose_the_fence_and_its_info_word() {
        assert_eq!(parse_generated_session_title("```\nHello\n```").unwrap(), "Hello");
        assert_eq!(parse_generated_session_title("```markdown\nHello\n```").unwrap(), "Hello");
        assert_eq!(parse_generated_session_title("```json Hello```").unwrap(), "Hello");
        assert_eq!(parse_generated_session_title("```JSON\tHello```").unwrap(), "Hello");
        assert_eq!(parse_generated_session_title("```text\nHello\n```").unwrap(), "Hello");
        // A non-fence stays as text.
        assert_eq!(parse_generated_session_title("plain").unwrap(), "plain");
    }

    #[test]
    fn a_json_object_reply_uses_its_title_string_only() {
        assert_eq!(
            parse_generated_session_title("{\"title\":\"Hello\",\"other\":1}").unwrap(),
            "Hello"
        );
        assert_eq!(
            parse_generated_session_title("{\"title\":\"a\\nb\"}").unwrap(),
            "a"
        );
        assert_eq!(
            parse_generated_session_title("{\"other\":\"x\"}").unwrap(),
            "{\"other\":\"x\"}"
        );
    }

    #[test]
    fn the_cleanup_takes_the_first_line_strips_quotes_and_trailing_punctuation() {
        assert_eq!(
            parse_generated_session_title("\"A title\"\r\nsecond").unwrap(),
            "A title"
        );
        assert_eq!(parse_generated_session_title("A  title\there").unwrap(), "A title here");
        assert_eq!(parse_generated_session_title("A title.").unwrap(), "A title");
        assert_eq!(parse_generated_session_title("A title!!。").unwrap(), "A title");
        assert_eq!(parse_generated_session_title("“A title”").unwrap(), "A title");
        assert_eq!(parse_generated_session_title("「A title」").unwrap(), "A title");
        // A lone CR is whitespace inside the line, not a break.
        assert_eq!(parse_generated_session_title("A\rB").unwrap(), "A B");
        assert!(parse_generated_session_title("　。.").is_err());
        assert!(parse_generated_session_title("").is_err());
    }

    #[test]
    fn a_long_title_is_clipped_to_eighty_code_points() {
        let title = parse_generated_session_title(&"中".repeat(100)).unwrap();
        assert_eq!(title.chars().count(), MAX_TITLE_LENGTH);
        // An emoji is neither a letter nor a number, so it is not a usable title.
        assert!(parse_generated_session_title(&"😀".repeat(100)).is_err());
        assert_eq!(MAX_TITLE_LENGTH, 80);
    }

    #[test]
    fn the_transcript_keeps_the_first_goal_and_last_answer() {
        let messages = vec![
            message("user", "the goal"),
            message("assistant", "early answer"),
            message("user", "follow up"),
            message("assistant", "final answer"),
        ];
        assert_eq!(
            build_title_transcript(&messages),
            "User: the goal\n\nAssistant: early answer\n\nUser: follow up\n\nAssistant: final answer"
        );
        // A hidden extension message never names the session; a shown one does when
        // there are no user words.
        let hidden = TitleMessage {
            role: "custom".into(),
            content: JsonValue::Text("notice".into()),
            command: None,
            summary: None,
            display: None,
        };
        let shown = TitleMessage {
            display: Some(true),
            ..hidden.clone()
        };
        assert_eq!(build_title_transcript(&[hidden.clone()]), "");
        assert_eq!(
            build_title_transcript(&[shown.clone()]),
            "[Extension message] notice"
        );
        let user = message("user", "words");
        assert_eq!(
            build_title_transcript(&[user, shown]),
            "User: words"
        );
    }

    #[test]
    fn long_transcripts_keep_both_ends_under_the_budget() {
        let lines: Vec<String> = (0..3).map(|index| format!("line {index}")).collect();
        assert_eq!(bound_transcript(&lines), "line 0\n\nline 1\n\nline 2");
        // A single line is never split even when over the budget.
        let huge = vec!["x".repeat(TRANSCRIPT_CHARS + 1)];
        assert_eq!(bound_transcript(&huge), huge[0]);
        // The elision marker appears when the middle is dropped.
        let many: Vec<String> = (0..2000).map(|index| format!("{} {index}", "a".repeat(80))).collect();
        let bounded = bound_transcript(&many);
        assert!(bounded.contains(ELISION));
        assert!(bounded.starts_with(&many[0]));
        assert!(bounded.ends_with(&many[1999]));
        assert!(bounded.encode_utf16().count() <= TRANSCRIPT_CHARS + 200);
    }
}
