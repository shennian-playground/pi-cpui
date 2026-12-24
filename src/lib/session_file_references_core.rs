//! Translated from pi-web lib/session-file-references-core.ts, function by
//! function.
//!
//! Which files a session's log may authorize: the deferred image and thinking
//! routes only serve a path a session's own entries mention, so that a session id
//! alone cannot read an arbitrary file. The rules decide whose text may authorize
//! a path: a coding tool's own result, or a script's spilled output, but never a
//! remote party's text relayed through an MCP result.
//!
//! The source walks `SessionEntry` objects (raw JSONL records). Rust has no JSON
//! value here, so [`SessionEntryRecord`] is the same record with the fields these
//! rules read plus the strings they walk; `session_reader.rs` fills it.

/// The four subagent tools, spelled out rather than imported: `subagents.ts`
/// loads the SDK, and this module stays importable on its own.
pub const SUBAGENT_TOOL_NAMES: &[&str] = &[
    "Agent",
    "get_subagent_result",
    "steer_subagent",
    "stop_subagent",
];

/// pi's coding tools, as `CODING_TOOL_NAMES` in rpc-manager.ts lists them.
pub const CODING_TOOL_NAMES: &[&str] = &[
    "read",
    "bash",
    "powershell",
    "edit",
    "write",
    "grep",
    "find",
    "ls",
];

/// The codemode extension's script store (`CODEMODE_STORE_ENTRY_TYPE` in the
/// SDK): values a script saved, often straight from MCP results.
pub const CODEMODE_STORE_ENTRY_TYPE: &str = "codemode-store";

/// Tools whose result text may authorize a path it mentions: the coding tools and
/// Pi Web's subagent tools. Every other result (MCP, codemode, third-party
/// extensions) relays text a remote party controls.
pub fn is_path_reporting_tool(name: &str) -> bool {
    CODING_TOOL_NAMES.contains(&name) || SUBAGENT_TOOL_NAMES.contains(&name)
}

/// `CODING_TOOL_NAMES.has(name)`, for the nested-call rule.
pub fn is_coding_tool(name: &str) -> bool {
    CODING_TOOL_NAMES.contains(&name)
}

/// A JSON value as a session record carries it (the source's untyped walk).
#[derive(Clone, Debug, PartialEq)]
pub enum EntryValue {
    Null,
    Bool(bool),
    Number(f64),
    Text(String),
    Array(Vec<EntryValue>),
    Object(Vec<(String, EntryValue)>),
}

impl EntryValue {
    /// `value[key]` for an object; `undefined` otherwise.
    pub fn field(&self, key: &str) -> Option<&EntryValue> {
        match self {
            EntryValue::Object(entries) => entries
                .iter()
                .find(|(entry_key, _)| entry_key == key)
                .map(|(_, value)| value),
            _ => None,
        }
    }
}

/// `recordField(value, key)`: a non-array object's field.
pub fn record_field<'a>(value: Option<&'a EntryValue>, key: &str) -> Option<&'a EntryValue> {
    match value {
        Some(EntryValue::Object(_)) => value.and_then(|value| value.field(key)),
        _ => None,
    }
}

/// One `ctx.executeTool()` call the SDK records under `nestedCalls.calls`.
#[derive(Clone, Debug, PartialEq)]
pub struct NestedToolCall {
    pub name: Option<String>,
    pub arguments: Option<EntryValue>,
}

/// A `message` entry's record.
#[derive(Clone, Debug, PartialEq)]
pub struct MessageRecord {
    pub role: Option<String>,
    pub tool_name: Option<String>,
    /// `message.details`: where a tool spilled its full output, among other things.
    pub details: Option<EntryValue>,
    pub nested_calls: Vec<NestedToolCall>,
    /// `message.fullOutputPath` (a `bashExecution` message's).
    pub full_output_path: Option<String>,
    /// Every string the message object carries.
    pub strings: Vec<String>,
}

/// A session entry as these rules see it.
#[derive(Clone, Debug, PartialEq)]
pub struct SessionEntryRecord {
    pub entry_type: String,
    pub custom_type: Option<String>,
    /// A `custom` entry's `data` (what a tool selection or a codemode store value
    /// carries).
    pub data: Option<EntryValue>,
    pub message: Option<MessageRecord>,
    /// Every string the entry object carries outside `message`.
    pub strings: Vec<String>,
}

/// `/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i`.
pub fn is_valid_session_id(session_id: Option<&str>) -> bool {
    let Some(session_id) = session_id else {
        return false;
    };
    let bytes = session_id.as_bytes();
    if bytes.len() != 36 {
        return false;
    }
    for (index, byte) in bytes.iter().enumerate() {
        let expected_dash = matches!(index, 8 | 13 | 18 | 23);
        if expected_dash {
            if *byte != b'-' {
                return false;
            }
        } else if !byte.is_ascii_hexdigit() {
            return false;
        }
    }
    true
}

/// A `%` that is no escape, as in "50% done": `decodeURIComponent()` throws on
/// the whole text.
fn has_stray_percent(value: &str) -> bool {
    let bytes = value.as_bytes();
    for (index, byte) in bytes.iter().enumerate() {
        if *byte != b'%' {
            continue;
        }
        let escaped = bytes
            .get(index + 1)
            .is_some_and(|next| next.is_ascii_hexdigit())
            && bytes
                .get(index + 2)
                .is_some_and(|next| next.is_ascii_hexdigit());
        if !escaped {
            return true;
        }
    }
    false
}

/// `decodeURIComponent()`: `None` where it throws (a broken escape, or bytes
/// that are not UTF-8).
pub fn decode_uri_component(value: &str) -> Option<String> {
    let bytes = value.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            let hex = std::str::from_utf8(bytes.get(index + 1..index + 3)?).ok()?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            index += 3;
        } else {
            out.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// `safeDecode()`: prose and program output are full of stray `%`, and each throw
/// costs far more than this look.
pub fn safe_decode(value: &str) -> String {
    if !value.contains('%') || has_stray_percent(value) {
        return value.to_string();
    }
    decode_uri_component(value).unwrap_or_else(|| value.to_string())
}

/// `normalizeSlashes()`.
pub fn normalize_slashes(value: &str) -> String {
    if value.contains('\\') {
        value.replace('\\', "/")
    } else {
        value.to_string()
    }
}

/// `/[A-Za-z0-9._~+%@/\\:-]/`.
fn is_path_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric()
        || matches!(ch, '.' | '_' | '~' | '+' | '%' | '@' | '/' | '\\' | ':' | '-')
}

/// `hasReferenceBoundaryAfter()`.
fn has_reference_boundary_after(text: &str, index: usize) -> bool {
    let mut chars = text[index..].chars();
    match chars.next() {
        None => true,
        Some(':') => chars.next().is_some_and(|next| next.is_ascii_digit()),
        Some(ch) => !is_path_char(ch),
    }
}

/// `containsExactPathReference()`: the path as a whole token of `text`, with a
/// boundary before and after it, `file://` allowed in front of an absolute path.
pub fn contains_exact_path_reference(text: &str, file_path: &str) -> bool {
    let target = normalize_slashes(file_path);
    let targets: Vec<String> = if target.starts_with('/') {
        vec![target.clone(), format!("file://{}", target)]
    } else {
        vec![target.clone()]
    };
    let decoded = safe_decode(text);
    let haystacks: Vec<String> = if decoded == text {
        vec![normalize_slashes(text)]
    } else {
        vec![normalize_slashes(text), normalize_slashes(&decoded)]
    };

    for haystack in &haystacks {
        for target in &targets {
            let mut from = 0;
            while let Some(offset) = haystack[from..].find(target.as_str()) {
                let index = from + offset;
                let before_ok = index == 0
                    || !haystack[..index]
                        .chars()
                        .next_back()
                        .is_some_and(is_path_char);
                if before_ok && has_reference_boundary_after(haystack, index + target.len()) {
                    return true;
                }
                from = index + 1;
                if from >= haystack.len() {
                    break;
                }
            }
        }
    }
    false
}

/// `collectStrings()`: every string of a JSON value, in walk order.
pub fn collect_strings(value: &EntryValue, out: &mut Vec<String>) {
    match value {
        EntryValue::Text(text) => out.push(text.clone()),
        EntryValue::Array(items) => {
            for item in items {
                collect_strings(item, out);
            }
        }
        EntryValue::Object(entries) => {
            for (_, item) in entries {
                collect_strings(item, out);
            }
        }
        EntryValue::Null | EntryValue::Bool(_) | EntryValue::Number(_) => {}
    }
}

/// What the result of a tool outside the path-reporting set still authorizes: the
/// file its full output was spilled to, and the arguments of the coding-tool
/// calls it made through `ctx.executeTool()`. Its other nested calls are left
/// out: script code passes one MCP result straight into the next MCP call without
/// the model reading it, so their arguments are as remote-controlled as the
/// result.
pub fn collect_untrusted_tool_result_strings(message: &MessageRecord, out: &mut Vec<String>) {
    if let Some(EntryValue::Text(path)) = record_field(message.details.as_ref(), "fullOutputPath") {
        out.push(path.clone());
    }
    for call in &message.nested_calls {
        if call.name.as_deref().is_some_and(is_coding_tool) {
            if let Some(arguments) = &call.arguments {
                collect_strings(arguments, out);
            }
        }
    }
}

/// `collectEntryStrings()`: the strings of one entry the rules below admit.
pub fn collect_entry_strings(entry: &SessionEntryRecord, out: &mut Vec<String>) {
    if entry.entry_type == "custom"
        && entry.custom_type.as_deref() == Some(CODEMODE_STORE_ENTRY_TYPE)
    {
        return;
    }
    // Replaces an earlier entry's model context, often with a trimmed tool
    // result. The UI never renders it, so counting it could only re-admit text
    // the rules below refuse.
    if entry.entry_type == "context_edit" {
        return;
    }
    if entry.entry_type == "message" {
        if let Some(message) = &entry.message {
            // Provider input: the prompt sections and every tool's schema, never a link.
            if message.role.as_deref() == Some("system") {
                return;
            }
            if message.role.as_deref() == Some("toolResult")
                && !message
                    .tool_name
                    .as_deref()
                    .is_some_and(is_path_reporting_tool)
            {
                collect_untrusted_tool_result_strings(message, out);
                return;
            }
        }
    }
    out.extend(entry.strings.iter().cloned());
    if let Some(message) = &entry.message {
        out.extend(message.strings.iter().cloned());
    }
}

/// `isFilePathReferencedByEntries()`: whether any entry's admitted text mentions
/// `file_path` as a whole path.
pub fn is_file_path_referenced_by_entries(file_path: &str, entries: &[SessionEntryRecord]) -> bool {
    for entry in entries {
        let mut strings: Vec<String> = Vec::new();
        collect_entry_strings(entry, &mut strings);
        if strings
            .iter()
            .any(|text| contains_exact_path_reference(text, file_path))
        {
            return true;
        }
    }
    false
}

/// `isBashOutputPathReferencedByEntries()`: a `bashExecution` message that
/// recorded this exact spilled-output path.
pub fn is_bash_output_path_referenced_by_entries(
    file_path: &str,
    entries: &[SessionEntryRecord],
) -> bool {
    entries.iter().any(|entry| {
        entry.entry_type == "message"
            && entry.message.as_ref().is_some_and(|message| {
                message.role.as_deref() == Some("bashExecution")
                    && message.full_output_path.as_deref() == Some(file_path)
            })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message_entry(role: &str, tool_name: Option<&str>, strings: &[&str]) -> SessionEntryRecord {
        SessionEntryRecord {
            entry_type: "message".into(),
            custom_type: None,
            data: None,
            message: Some(MessageRecord {
                role: Some(role.into()),
                tool_name: tool_name.map(str::to_string),
                details: None,
                nested_calls: Vec::new(),
                full_output_path: None,
                strings: strings.iter().map(|text| text.to_string()).collect(),
            }),
            strings: Vec::new(),
        }
    }

    #[test]
    fn session_ids_are_uuid_shaped_case_insensitive() {
        assert!(is_valid_session_id(Some("550e8400-e29b-41d4-a716-446655440000")));
        assert!(is_valid_session_id(Some("550E8400-E29B-41D4-A716-446655440000")));
        assert!(!is_valid_session_id(Some("550e8400e29b41d4a716446655440000")));
        assert!(!is_valid_session_id(Some("550e8400-e29b-41d4-a716-44665544000g")));
        assert!(!is_valid_session_id(Some("")));
        assert!(!is_valid_session_id(None));
    }

    #[test]
    fn safe_decode_leaves_stray_percent_and_broken_escapes_alone() {
        assert_eq!(safe_decode("50% done"), "50% done");
        assert_eq!(safe_decode("/a/%20b.rs"), "/a/ b.rs");
        assert_eq!(safe_decode("/a/%2Gb.rs"), "/a/%2Gb.rs");
        assert_eq!(safe_decode("/a/%FFb.rs"), "/a/%FFb.rs");
        assert_eq!(normalize_slashes("a\\b\\c"), "a/b/c");
        assert_eq!(normalize_slashes("a/b"), "a/b");
    }

    #[test]
    fn a_reference_needs_a_boundary_on_both_sides() {
        assert!(contains_exact_path_reference("look at /a/b.rs", "/a/b.rs"));
        assert!(contains_exact_path_reference("/a/b.rs:12:3", "/a/b.rs"));
        assert!(contains_exact_path_reference("(/a/b.rs)", "/a/b.rs"));
        assert!(contains_exact_path_reference("\"/a/b.rs\"", "/a/b.rs"));
        assert!(contains_exact_path_reference("file:///a/b.rs", "/a/b.rs"));
        assert!(!contains_exact_path_reference("/a/b.rsx", "/a/b.rs"));
        assert!(!contains_exact_path_reference("x/a/b.rs", "/a/b.rs"));
        assert!(!contains_exact_path_reference("/a/b.rs:abc", "/a/b.rs"));
        // A backslash path reads as the same path.
        assert!(contains_exact_path_reference("C:\\a\\b.rs", "C:\\a\\b.rs"));
        assert!(contains_exact_path_reference("C:/a/b.rs", "C:\\a\\b.rs"));
    }

    #[test]
    fn an_encoded_path_still_matches() {
        assert!(contains_exact_path_reference("/a/%20b.rs", "/a/ b.rs"));
        assert!(contains_exact_path_reference("/a/%20b.rs", "/a/%20b.rs"));
    }

    #[test]
    fn codemode_store_and_context_edit_entries_authorize_nothing() {
        let store = SessionEntryRecord {
            entry_type: "custom".into(),
            custom_type: Some(CODEMODE_STORE_ENTRY_TYPE.into()),
            data: None,
            message: None,
            strings: vec!["/a/b.rs".into()],
        };
        assert!(!is_file_path_referenced_by_entries("/a/b.rs", &[store]));

        let context_edit = SessionEntryRecord {
            entry_type: "context_edit".into(),
            custom_type: None,
            data: None,
            message: None,
            strings: vec!["/a/b.rs".into()],
        };
        assert!(!is_file_path_referenced_by_entries("/a/b.rs", &[context_edit]));

        let custom = SessionEntryRecord {
            entry_type: "custom".into(),
            custom_type: Some("other".into()),
            data: None,
            message: None,
            strings: vec!["/a/b.rs".into()],
        };
        assert!(is_file_path_referenced_by_entries("/a/b.rs", &[custom]));
    }

    #[test]
    fn a_system_message_never_authorizes_a_path() {
        let system = message_entry("system", None, &["/a/b.rs"]);
        assert!(!is_file_path_referenced_by_entries("/a/b.rs", &[system]));
    }

    #[test]
    fn a_coding_tools_result_authorizes_its_text() {
        let read = message_entry("toolResult", Some("read"), &["/a/b.rs"]);
        assert!(is_file_path_referenced_by_entries("/a/b.rs", &[read]));
        let subagent = message_entry("toolResult", Some("get_subagent_result"), &["/a/b.rs"]);
        assert!(is_file_path_referenced_by_entries("/a/b.rs", &[subagent]));
    }

    #[test]
    fn an_untrusted_result_authorizes_only_its_spill_and_coding_nested_calls() {
        let mut result = message_entry("toolResult", Some("mcp_search"), &["/a/b.rs"]);
        assert!(!is_file_path_referenced_by_entries("/a/b.rs", &[result.clone()]));

        result.message.as_mut().unwrap().details = Some(EntryValue::Object(vec![(
            "fullOutputPath".into(),
            EntryValue::Text("/a/spill.rs".into()),
        )]));
        assert!(is_file_path_referenced_by_entries("/a/spill.rs", &[result.clone()]));

        result.message.as_mut().unwrap().nested_calls = vec![
            NestedToolCall {
                name: Some("read".into()),
                arguments: Some(EntryValue::Object(vec![(
                    "path".into(),
                    EntryValue::Text("/a/nested.rs".into()),
                )])),
            },
            NestedToolCall {
                name: Some("mcp_other".into()),
                arguments: Some(EntryValue::Object(vec![(
                    "path".into(),
                    EntryValue::Text("/a/remote.rs".into()),
                )])),
            },
        ];
        assert!(is_file_path_referenced_by_entries("/a/nested.rs", &[result.clone()]));
        assert!(!is_file_path_referenced_by_entries("/a/remote.rs", &[result]));
    }

    #[test]
    fn a_bash_output_path_is_matched_exactly() {
        let mut entry = message_entry("bashExecution", None, &["/a/b.rs"]);
        entry.message.as_mut().unwrap().full_output_path = Some("/tmp/out.txt".into());
        assert!(is_bash_output_path_referenced_by_entries("/tmp/out.txt", &[entry.clone()]));
        assert!(!is_bash_output_path_referenced_by_entries("/tmp/other.txt", &[entry.clone()]));
        assert!(!is_bash_output_path_referenced_by_entries("/a/b.rs", &[entry.clone()]));
        // Only a bashExecution message counts, not a tool result mentioning it.
        let result = message_entry("toolResult", Some("bash"), &["/tmp/out.txt"]);
        assert!(!is_bash_output_path_referenced_by_entries("/tmp/out.txt", &[result]));
    }
}
