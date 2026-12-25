//! Translated from pi-web lib/subagent-prompt.ts, function by function.
//!
//! What a child is told: the prompt plan (its profile's body, the parent's inherited
//! context, the delegated task) and the parent conversation it inherits, cut to a
//! budget so none of it crowds out the request that led to the child (#2005).
//!
//! `convertToLlm()` is the SDK's: the messages given to `parent_context_messages()`
//! are the ones it renders.

use crate::lib::tool_fields::{json_stringify, JsonValue};

/// `SubagentPromptPlan`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SubagentPromptPlan {
    pub chat_only: bool,
    pub append_system_prompt: Vec<String>,
    pub delegated_task: String,
    pub exact_system_prompt: Option<String>,
}

/// `buildSubagentPromptPlan()`.
pub fn build_subagent_prompt_plan(
    profile_system_prompt: &str,
    tools: &[String],
    load_skills: bool,
    load_extensions: bool,
    prompt_mode: Option<&str>,
    task: &str,
    inherited_parent_context: Option<&str>,
) -> SubagentPromptPlan {
    let chat_only = tools.is_empty() && !load_skills && !load_extensions;
    let exact_prompt = chat_only || prompt_mode == Some("replace");
    let mut append_system_prompt = vec![profile_system_prompt.to_string()];
    // An exact prompt sends the profile body alone, never `appendSystemPrompt`, so
    // inherited context travels with the task there (#2005).
    if let Some(context) = inherited_parent_context.filter(|context| !context.is_empty()) {
        if !exact_prompt {
            append_system_prompt.push(context.to_string());
        }
    }
    SubagentPromptPlan {
        chat_only,
        append_system_prompt,
        delegated_task: match inherited_parent_context.filter(|context| !context.is_empty()) {
            Some(context) if exact_prompt => format!("{}\n\n{}", task, context),
            _ => task.to_string(),
        },
        exact_system_prompt: if exact_prompt {
            Some(profile_system_prompt.to_string())
        } else {
            None
        },
    }
}

/// `PARENT_TOOL_TEXT_LIMIT`: a tool's text (a read file, a written one, command
/// output) is kept to its start and end — the child can read the file again, while one
/// such text could otherwise fill the whole budget and push out the request that led to
/// it (#2005).
pub const PARENT_TOOL_TEXT_LIMIT: usize = 4_000;

/// `clipToolText()`: `text` cut to `PARENT_TOOL_TEXT_LIMIT` around a note, keeping
/// every character (a surrogate pair in the source) whole.
pub fn clip_tool_text(text: &str) -> String {
    // `text.length` is UTF-16 units; the surrogate checks keep both halves of a
    // pair on the same side of the cut.
    let units: Vec<u16> = text.encode_utf16().collect();
    if units.len() <= PARENT_TOOL_TEXT_LIMIT {
        return text.to_string();
    }
    let keep = PARENT_TOOL_TEXT_LIMIT / 2;
    let mut head = keep;
    let mut tail = units.len() - keep;
    if (0xd800..=0xdbff).contains(&units[head - 1]) {
        head -= 1;
    }
    if (0xdc00..=0xdfff).contains(&units[tail]) {
        tail += 1;
    }
    format!(
        "{}[… {} characters omitted …]{}",
        String::from_utf16_lossy(&units[..head]),
        tail - head,
        String::from_utf16_lossy(&units[tail..])
    )
}

/// `clipToolArguments()`: tool-call arguments with every long string clipped.
pub fn clip_tool_arguments(value: &JsonValue) -> JsonValue {
    match value {
        JsonValue::Text(text) => JsonValue::Text(clip_tool_text(text)),
        JsonValue::Array(items) => {
            JsonValue::Array(items.iter().map(clip_tool_arguments).collect())
        }
        JsonValue::Object(entries) => JsonValue::Object(
            entries
                .iter()
                .map(|(key, value)| (key.clone(), clip_tool_arguments(value)))
                .collect(),
        ),
        other => other.clone(),
    }
}

/// `visibleContent()`: a message's content as the child reads it — text, and a
/// placeholder for an image.
pub fn visible_content(content: &JsonValue, clip: impl Fn(&str) -> String) -> JsonValue {
    match content {
        JsonValue::Text(text) => JsonValue::Text(clip(text)),
        JsonValue::Array(blocks) => JsonValue::Array(
            blocks
                .iter()
                .filter_map(|block| {
                    let JsonValue::Object(entries) = block else {
                        return None;
                    };
                    let field = |key: &str| {
                        entries
                            .iter()
                            .find(|(name, _)| name == key)
                            .map(|(_, value)| value)
                    };
                    match field("type") {
                        Some(JsonValue::Text(block_type)) if block_type == "text" => {
                            let text = match field("text") {
                                Some(JsonValue::Text(text)) => clip(text),
                                _ => String::new(),
                            };
                            Some(JsonValue::Object(vec![
                                ("type".to_string(), JsonValue::Text("text".to_string())),
                                ("text".to_string(), JsonValue::Text(text)),
                            ]))
                        }
                        Some(JsonValue::Text(block_type)) if block_type == "image" => {
                            let mime_type = match field("mimeType") {
                                Some(JsonValue::Text(mime_type)) => mime_type.clone(),
                                _ => String::new(),
                            };
                            Some(JsonValue::Object(vec![
                                ("type".to_string(), JsonValue::Text("text".to_string())),
                                (
                                    "text".to_string(),
                                    JsonValue::Text(format!("[{} image omitted]", mime_type)),
                                ),
                            ]))
                        }
                        _ => None,
                    }
                })
                .collect(),
        ),
        _ => JsonValue::Text(String::new()),
    }
}

/// The conversation the parent's model sees, as `convertToLlm()` renders it: text, tool
/// calls and tool result text. System messages, thinking, signatures, `details`, usage
/// and model fields are dropped and images become a placeholder, and a tool's long text
/// keeps its start and end.
#[derive(Clone, Debug, PartialEq)]
pub enum ParentMessage {
    User {
        /// `string | (TextContent | ImageContent)[]`.
        content: JsonValue,
    },
    Assistant {
        content: Vec<JsonValue>,
    },
    ToolResult {
        tool_call_id: String,
        tool_name: Option<String>,
        is_error: bool,
        content: JsonValue,
    },
    /// A message the child is not shown.
    Other,
}

fn block_field<'a>(entries: &'a [(String, JsonValue)], key: &str) -> Option<&'a JsonValue> {
    entries
        .iter()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value)
}

fn text_of(value: Option<&JsonValue>) -> String {
    match value {
        Some(JsonValue::Text(text)) => text.clone(),
        _ => String::new(),
    }
}

/// `parentContextMessages()`: the parent's visible conversation.
pub fn parent_context_messages(messages: &[ParentMessage]) -> Vec<JsonValue> {
    let mut out: Vec<JsonValue> = Vec::new();
    for message in messages {
        match message {
            ParentMessage::User { content } => out.push(JsonValue::Object(vec![
                ("role".to_string(), JsonValue::Text("user".to_string())),
                (
                    "content".to_string(),
                    visible_content(content, |text| text.to_string()),
                ),
            ])),
            ParentMessage::Assistant { content } => {
                let mut blocks: Vec<JsonValue> = Vec::new();
                for block in content {
                    let JsonValue::Object(entries) = block else {
                        continue;
                    };
                    match block_field(entries, "type") {
                        Some(JsonValue::Text(block_type)) if block_type == "text" => {
                            blocks.push(JsonValue::Object(vec![
                                ("type".to_string(), JsonValue::Text("text".to_string())),
                                (
                                    "text".to_string(),
                                    JsonValue::Text(text_of(block_field(entries, "text"))),
                                ),
                            ]));
                        }
                        Some(JsonValue::Text(block_type)) if block_type == "toolCall" => {
                            let id = text_of(block_field(entries, "id"));
                            let name = text_of(block_field(entries, "name"));
                            let arguments = match block_field(entries, "arguments") {
                                Some(arguments) => clip_tool_arguments(arguments),
                                None => JsonValue::Object(Vec::new()),
                            };
                            blocks.push(JsonValue::Object(vec![
                                (
                                    "type".to_string(),
                                    JsonValue::Text("toolCall".to_string()),
                                ),
                                ("id".to_string(), JsonValue::Text(id)),
                                ("name".to_string(), JsonValue::Text(name)),
                                ("arguments".to_string(), arguments),
                            ]));
                        }
                        _ => {}
                    }
                }
                if !blocks.is_empty() {
                    out.push(JsonValue::Object(vec![
                        (
                            "role".to_string(),
                            JsonValue::Text("assistant".to_string()),
                        ),
                        ("content".to_string(), JsonValue::Array(blocks)),
                    ]));
                }
            }
            ParentMessage::ToolResult {
                tool_call_id,
                tool_name,
                is_error,
                content,
            } => {
                let mut object = vec![
                    (
                        "role".to_string(),
                        JsonValue::Text("toolResult".to_string()),
                    ),
                    (
                        "toolCallId".to_string(),
                        JsonValue::Text(tool_call_id.clone()),
                    ),
                ];
                // `toolName: undefined` is dropped by `JSON.stringify`.
                if let Some(name) = tool_name {
                    object.push(("toolName".to_string(), JsonValue::Text(name.clone())));
                }
                if *is_error {
                    object.push(("isError".to_string(), JsonValue::Bool(true)));
                }
                object.push((
                    "content".to_string(),
                    visible_content(content, clip_tool_text),
                ));
                out.push(JsonValue::Object(object));
            }
            ParentMessage::Other => {}
        }
    }
    out
}

/// `older()`: `12 older messages`.
fn older(count: usize) -> String {
    format!(
        "{} older {}",
        count,
        if count == 1 { "message" } else { "messages" }
    )
}

/// `serializeParentContext()`: the parent's visible conversation as JSON within
/// `limit` characters. Over it, the newest whole messages are kept and a line says how
/// many older ones were cut: the latest turns are the ones a delegated task follows
/// from (#2005). A newest message larger than the limit keeps its end.
pub fn serialize_parent_context(messages: &[ParentMessage], limit: usize) -> String {
    let visible = parent_context_messages(messages);
    let whole = json_stringify(&JsonValue::Array(visible.clone()));
    let units = |value: &str| value.encode_utf16().count();
    if units(&whole) <= limit {
        return whole;
    }
    let mut kept: Vec<String> = Vec::new();
    let mut size = 2usize;
    let mut index = visible.len();
    while index > 0 {
        index -= 1;
        let item = json_stringify(&visible[index]);
        let next = size + units(&item) + if kept.is_empty() { 0 } else { 1 };
        if next > limit {
            break;
        }
        kept.push(item);
        size = next;
    }
    if !kept.is_empty() {
        let kept_count = kept.len();
        kept.reverse();
        return format!(
            "[Parent context truncated: {} omitted]\n[{}]",
            older(visible.len() - kept_count),
            kept.join(",")
        );
    }
    let newest = match visible.last() {
        Some(newest) => json_stringify(newest),
        None => "null".to_string(),
    };
    let newest_units: Vec<u16> = newest.encode_utf16().collect();
    // Never start on the second half of a pair (an emoji cut in two).
    let mut start = newest_units.len().saturating_sub(limit);
    if newest_units
        .get(start)
        .is_some_and(|unit| (0xdc00..=0xdfff).contains(unit))
    {
        start += 1;
    }
    format!(
        "[Parent context truncated: {} omitted, and the start of the latest one]\n…{}",
        older(visible.len().saturating_sub(1)),
        String::from_utf16_lossy(&newest_units[start..])
    )
}

/// What `subagentPromptLoaderOptions()` sets on a child's resource loader.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SubagentPromptLoaderOptions {
    pub no_prompt_templates: bool,
    pub no_themes: bool,
    pub no_context_files: bool,
    /// A space, for an exact prompt: pi then has no prompt of its own to add.
    pub system_prompt: Option<String>,
    /// `() => undefined`: no override.
    pub system_prompt_override: Option<()>,
    pub append_system_prompt: Vec<String>,
}

/// `subagentPromptLoaderOptions()`: prompt resource-loader options for a child, shared
/// by spawn and reopen. Append-mode children assemble Pi's prompt and discover context
/// files from their cwd; Chat-only and `prompt_mode: replace` children carry an
/// `exactSystemPrompt` and load none (ADR 0002).
pub fn subagent_prompt_loader_options(
    append_system_prompt: &[String],
    exact_system_prompt: Option<&str>,
) -> SubagentPromptLoaderOptions {
    let exact = exact_system_prompt.is_some();
    SubagentPromptLoaderOptions {
        no_prompt_templates: true,
        no_themes: true,
        no_context_files: exact,
        system_prompt: if exact {
            Some(" ".to_string())
        } else {
            None
        },
        system_prompt_override: if exact { Some(()) } else { None },
        append_system_prompt: append_system_prompt.to_vec(),
    }
}

// TODO(untranslated): `convertToLlm()` and the `DefaultResourceLoader` construction
// itself — the SDK's. The plan, the clipping, the visible conversation and its budget
// are above.

#[cfg(test)]
mod tests {
    use super::*;

    fn text_block(text: &str) -> JsonValue {
        JsonValue::Object(vec![
            ("type".to_string(), JsonValue::Text("text".to_string())),
            ("text".to_string(), JsonValue::Text(text.to_string())),
        ])
    }

    #[test]
    fn a_chat_only_child_gets_the_profile_body_alone() {
        let plan = build_subagent_prompt_plan(
            "You are a reviewer.",
            &[],
            false,
            false,
            None,
            "review it",
            Some("the parent's context"),
        );
        assert!(plan.chat_only);
        assert_eq!(plan.append_system_prompt, vec!["You are a reviewer."]);
        // The inherited context travels with the task.
        assert_eq!(
            plan.delegated_task,
            "review it\n\nthe parent's context"
        );
        assert_eq!(
            plan.exact_system_prompt.as_deref(),
            Some("You are a reviewer.")
        );
    }

    #[test]
    fn an_append_mode_child_appends_the_parents_context_to_its_prompt() {
        let plan = build_subagent_prompt_plan(
            "You are a reviewer.",
            &["read".to_string()],
            false,
            false,
            Some("append"),
            "review it",
            Some("the parent's context"),
        );
        assert!(!plan.chat_only);
        assert_eq!(
            plan.append_system_prompt,
            vec!["You are a reviewer.", "the parent's context"]
        );
        assert_eq!(plan.delegated_task, "review it");
        assert_eq!(plan.exact_system_prompt, None);
    }

    #[test]
    fn skills_or_extensions_make_a_child_more_than_chat_only() {
        let plan = build_subagent_prompt_plan("p", &[], true, false, None, "t", None);
        assert!(!plan.chat_only);
        assert_eq!(plan.exact_system_prompt, None);
        // `prompt_mode: replace` is exact even with tools.
        let replaced = build_subagent_prompt_plan(
            "p",
            &["bash".to_string()],
            false,
            false,
            Some("replace"),
            "t",
            None,
        );
        assert_eq!(replaced.exact_system_prompt.as_deref(), Some("p"));
        assert_eq!(replaced.append_system_prompt, vec!["p"]);
    }

    #[test]
    fn a_long_tool_text_keeps_its_start_and_its_end() {
        let text = "a".repeat(PARENT_TOOL_TEXT_LIMIT);
        assert_eq!(clip_tool_text(&text), text);
        let long = format!("{}middle{}", "a".repeat(3000), "b".repeat(3000));
        let clipped = clip_tool_text(&long);
        assert!(clipped.starts_with(&"a".repeat(2000)));
        assert!(clipped.ends_with(&"b".repeat(2000)));
        // 6006 characters cut to 2000 + 2000: 2006 go.
        assert!(clipped.contains("[… 2006 characters omitted …]"));
        assert_eq!(PARENT_TOOL_TEXT_LIMIT, 4000);
    }

    #[test]
    fn tool_arguments_are_clipped_wherever_a_string_sits() {
        let value = JsonValue::Object(vec![
            ("command".to_string(), JsonValue::Text("x".repeat(5000))),
            (
                "list".to_string(),
                JsonValue::Array(vec![JsonValue::Text("y".repeat(5000))]),
            ),
            ("number".to_string(), JsonValue::Number(1.0)),
        ]);
        let clipped = clip_tool_arguments(&value);
        let JsonValue::Object(entries) = &clipped else {
            panic!("expected an object");
        };
        match &entries[0].1 {
            JsonValue::Text(text) => assert!(text.contains("characters omitted")),
            other => panic!("expected text, got {other:?}"),
        }
        match &entries[1].1 {
            JsonValue::Array(items) => match &items[0] {
                JsonValue::Text(text) => assert!(text.contains("characters omitted")),
                other => panic!("expected text, got {other:?}"),
            },
            other => panic!("expected an array, got {other:?}"),
        }
        assert_eq!(entries[2].1, JsonValue::Number(1.0));
    }

    #[test]
    fn only_the_visible_parts_of_the_parent_conversation_are_kept() {
        let messages = vec![
            ParentMessage::User {
                content: JsonValue::Array(vec![
                    text_block("do it"),
                    JsonValue::Object(vec![
                        (
                            "type".to_string(),
                            JsonValue::Text("image".to_string()),
                        ),
                        (
                            "mimeType".to_string(),
                            JsonValue::Text("image/png".to_string()),
                        ),
                    ]),
                    JsonValue::Object(vec![(
                        "type".to_string(),
                        JsonValue::Text("thinking".to_string()),
                    )]),
                ]),
            },
            ParentMessage::Assistant {
                content: vec![
                    text_block("done"),
                    JsonValue::Object(vec![
                        (
                            "type".to_string(),
                            JsonValue::Text("toolCall".to_string()),
                        ),
                        ("id".to_string(), JsonValue::Text("c1".to_string())),
                        ("name".to_string(), JsonValue::Text("bash".to_string())),
                        (
                            "arguments".to_string(),
                            JsonValue::Object(vec![(
                                "command".to_string(),
                                JsonValue::Text("ls".to_string()),
                            )]),
                        ),
                    ]),
                    JsonValue::Object(vec![(
                        "type".to_string(),
                        JsonValue::Text("thinking".to_string()),
                    )]),
                ],
            },
            ParentMessage::ToolResult {
                tool_call_id: "c1".to_string(),
                tool_name: Some("bash".to_string()),
                is_error: true,
                content: JsonValue::Text("output".to_string()),
            },
            ParentMessage::Other,
        ];
        let visible = parent_context_messages(&messages);
        assert_eq!(visible.len(), 3);
        assert_eq!(
            json_stringify(&visible[0]),
            "{\"role\":\"user\",\"content\":[{\"type\":\"text\",\"text\":\"do it\"},{\"type\":\"text\",\"text\":\"[image/png image omitted]\"}]}"
        );
        assert_eq!(
            json_stringify(&visible[1]),
            "{\"role\":\"assistant\",\"content\":[{\"type\":\"text\",\"text\":\"done\"},{\"type\":\"toolCall\",\"id\":\"c1\",\"name\":\"bash\",\"arguments\":{\"command\":\"ls\"}}]}"
        );
        assert_eq!(
            json_stringify(&visible[2]),
            "{\"role\":\"toolResult\",\"toolCallId\":\"c1\",\"toolName\":\"bash\",\"isError\":true,\"content\":\"output\"}"
        );
        // An assistant message with nothing visible is dropped.
        assert!(parent_context_messages(&[ParentMessage::Assistant {
            content: vec![JsonValue::Object(vec![(
                "type".to_string(),
                JsonValue::Text("thinking".to_string()),
            )])]
        }])
        .is_empty());
    }

    #[test]
    fn the_parent_context_is_cut_to_its_budget_newest_first() {
        let messages: Vec<ParentMessage> = (0..5)
            .map(|index| ParentMessage::User {
                content: JsonValue::Text(format!("message {}", index)),
            })
            .collect();
        let full = serialize_parent_context(&messages, 10_000);
        assert!(full.starts_with("[{\"role\":\"user\""));
        // A small budget keeps the newest whole messages and says what went.
        let cut = serialize_parent_context(&messages, 120);
        assert!(cut.starts_with("[Parent context truncated: "));
        assert!(cut.contains("older messages omitted]"));
        assert!(cut.contains("message 4"));
        // A newest message larger than the limit keeps its end.
        let huge = vec![ParentMessage::User {
            content: JsonValue::Text("z".repeat(500)),
        }];
        let tail = serialize_parent_context(&huge, 60);
        assert!(tail.contains("and the start of the latest one]"));
        // The end of the message's JSON: its last characters, closing quote included.
        assert!(tail.ends_with("\"}"));
    }

    #[test]
    fn an_exact_prompt_loads_nothing_and_appends_its_own_lines() {
        let append = subagent_prompt_loader_options(&["a".to_string()], None);
        assert!(append.no_prompt_templates);
        assert!(append.no_themes);
        assert!(!append.no_context_files);
        assert_eq!(append.system_prompt, None);
        assert_eq!(append.system_prompt_override, None);
        assert_eq!(append.append_system_prompt, vec!["a".to_string()]);
        let exact = subagent_prompt_loader_options(&[], Some("body"));
        assert!(exact.no_context_files);
        assert_eq!(exact.system_prompt.as_deref(), Some(" "));
        assert_eq!(exact.system_prompt_override, Some(()));
    }
}

#[cfg(test)]
mod subagent_prompt_depth_tests {
    use super::*;

    fn object(pairs: Vec<(&str, JsonValue)>) -> JsonValue {
        JsonValue::Object(
            pairs
                .into_iter()
                .map(|(key, value)| (key.to_string(), value))
                .collect(),
        )
    }

    fn text(value: &str) -> JsonValue {
        JsonValue::Text(value.to_string())
    }

    #[test]
    fn an_exact_prompt_sends_the_profile_body_alone() {
        let plan = build_subagent_prompt_plan(
            "profile",
            &[],
            false,
            false,
            None,
            "task",
            Some("context"),
        );
        assert!(plan.chat_only);
        assert_eq!(plan.append_system_prompt, vec!["profile"]);
        assert_eq!(plan.delegated_task, "task\n\ncontext");
        assert_eq!(plan.exact_system_prompt.as_deref(), Some("profile"));
        // Replace mode with tools behaves the same way.
        let plan = build_subagent_prompt_plan(
            "profile",
            &["read".to_string()],
            false,
            false,
            Some("replace"),
            "task",
            Some("ctx"),
        );
        assert!(!plan.chat_only);
        assert_eq!(plan.exact_system_prompt.as_deref(), Some("profile"));
        // Append mode keeps the context in the system prompt and the task alone.
        let plan = build_subagent_prompt_plan(
            "profile",
            &["read".to_string()],
            false,
            false,
            Some("append"),
            "task",
            Some("ctx"),
        );
        assert_eq!(plan.append_system_prompt, vec!["profile", "ctx"]);
        assert_eq!(plan.delegated_task, "task");
        assert_eq!(plan.exact_system_prompt, None);
        // An empty context is the same as none.
        let plan = build_subagent_prompt_plan(
            "profile",
            &[],
            false,
            false,
            None,
            "task",
            Some(""),
        );
        assert_eq!(plan.delegated_task, "task");
    }

    #[test]
    fn a_long_tool_text_keeps_the_start_and_end_in_utf16_units() {
        let short = "a".repeat(PARENT_TOOL_TEXT_LIMIT);
        assert_eq!(clip_tool_text(&short), short);
        let long = "a".repeat(PARENT_TOOL_TEXT_LIMIT + 100);
        let clipped = clip_tool_text(&long);
        assert!(clipped.starts_with("a".repeat(2000).as_str()));
        assert!(clipped.ends_with("a".repeat(2000).as_str()));
        assert!(clipped.contains("[… 100 characters omitted …]"));
        // A pair straddling the cut stays whole.
        let text = format!("{}😀{}", "a".repeat(1999), "a".repeat(2100));
        let clipped = clip_tool_text(&text);
        assert!(!clipped.contains('\u{FFFD}'));
        // Emoji count as two units each.
        let emoji = format!("{}b", "😀".repeat(2001));
        let clipped = clip_tool_text(&emoji);
        assert!(clipped.contains("characters omitted"));
    }

    #[test]
    fn arguments_clip_every_nested_string() {
        let long = "x".repeat(PARENT_TOOL_TEXT_LIMIT + 1);
        let value = object(vec![
            ("a", text(&long)),
            ("b", JsonValue::Array(vec![text(&long), JsonValue::Number(1.0)])),
        ]);
        let clipped = clip_tool_arguments(&value);
        let JsonValue::Object(entries) = &clipped else { panic!() };
        assert!(matches!(&entries[0].1, JsonValue::Text(text) if text.contains("characters omitted")));
        let JsonValue::Array(items) = &entries[1].1 else { panic!() };
        assert!(matches!(&items[0], JsonValue::Text(text) if text.contains("characters omitted")));
        assert_eq!(items[1], JsonValue::Number(1.0));
    }

    #[test]
    fn visible_content_names_text_and_omits_images() {
        let content = JsonValue::Array(vec![
            object(vec![("type", text("text")), ("text", text("hi"))]),
            object(vec![("type", text("image")), ("mimeType", text("image/png"))]),
            object(vec![("type", text("thinking")), ("thinking", text("t"))]),
            JsonValue::Text("loose".to_string()),
        ]);
        assert_eq!(
            visible_content(&content, |value| value.to_string()),
            JsonValue::Array(vec![
                object(vec![("type", text("text")), ("text", text("hi"))]),
                object(vec![("type", text("text")), ("text", text("[image/png image omitted]"))]),
            ])
        );
        assert_eq!(
            visible_content(&text("a"), |value| format!("[{value}]")),
            text("[a]")
        );
        assert_eq!(visible_content(&JsonValue::Null, |v| v.to_string()), text(""));
    }

    #[test]
    fn the_parent_conversation_drops_unknown_roles_and_absent_tool_names() {
        let messages = vec![
            ParentMessage::User {
                content: text("hello"),
            },
            ParentMessage::Assistant {
                content: vec![
                    object(vec![("type", text("text")), ("text", text("answer"))]),
                    object(vec![("type", text("thinking")), ("thinking", text("hidden"))]),
                ],
            },
            ParentMessage::ToolResult {
                tool_call_id: "call".into(),
                tool_name: None,
                is_error: true,
                content: text("out"),
            },
            ParentMessage::Other,
        ];
        let visible = parent_context_messages(&messages);
        assert_eq!(visible.len(), 3);
        assert_eq!(
            visible[0],
            object(vec![("role", text("user")), ("content", text("hello"))])
        );
        let JsonValue::Object(assistant) = &visible[1] else { panic!() };
        let JsonValue::Array(blocks) = &assistant[1].1 else { panic!() };
        assert_eq!(blocks.len(), 1);
        let JsonValue::Object(tool) = &visible[2] else { panic!() };
        assert!(!tool.iter().any(|(key, _)| key == "toolName"));
        assert!(tool.iter().any(|(key, value)| key == "isError" && *value == JsonValue::Bool(true)));
    }

    #[test]
    fn the_parent_context_keeps_the_newest_whole_messages() {
        let messages: Vec<ParentMessage> = (0..10)
            .map(|index| ParentMessage::User {
                content: text(&format!("message {index}")),
            })
            .collect();
        let whole = serialize_parent_context(&messages, 10_000);
        assert!(whole.starts_with('['));
        let limited = serialize_parent_context(&messages, 200);
        assert!(limited.starts_with("[Parent context truncated: "));
        assert!(limited.contains("older messages omitted]"));
        // The newest message is in the kept part.
        assert!(limited.contains("message 9"));
        // A single newest message larger than the limit keeps its end.
        let big = vec![ParentMessage::User {
            content: text(&"z".repeat(500)),
        }];
        let limited = serialize_parent_context(&big, 100);
        assert!(limited.contains("and the start of the latest one"));
    }

    #[test]
    fn the_exact_loader_has_no_prompt_of_its_own() {
        let append = subagent_prompt_loader_options(&["p".to_string()], None);
        assert!(!append.no_context_files);
        assert_eq!(append.system_prompt, None);
        assert_eq!(append.system_prompt_override, None);
        let exact = subagent_prompt_loader_options(&["p".to_string()], Some("body"));
        assert!(exact.no_context_files);
        assert_eq!(exact.system_prompt.as_deref(), Some(" "));
        assert_eq!(exact.system_prompt_override, Some(()));
        assert!(exact.no_prompt_templates && exact.no_themes);
    }
}
