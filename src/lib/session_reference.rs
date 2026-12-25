//! Translated from pi-web lib/session-reference.ts, function by function.
//!
//! The composer's # session reference: `[title](#session:<uuid>)` tokens that the
//! server expands at send time into a `<session-reference>` block holding the
//! referenced session's bounded transcript (lib/session-markdown.ts). A token
//! inside fenced code, indented code, inline backticks or escaped with a backslash
//! stays as text, so a pasted example or a doc showing the syntax never expands.
//!
//! The block is written into the session file as it is sent, not as a token the
//! web client expands later (#1716): a refresh, a fork, an export and pi's own
//! resume all read the same text, and the collapsed block the transcript shows
//! reads its title, id and message count from the tag's attributes.
//!
//! Its prose is English, like every other message the app writes into a prompt
//! (`SIDE_BOUNDARY_TEXT` in lib/side-session.ts): the quote is model input, and
//! the app has no locale there. UI copy stays in lib/i18n.

use std::collections::HashMap;

use crate::lib::session_markdown::{session_to_markdown, utf16_len, TranscriptEntry, TRANSCRIPT_MAX_CHARS};

/// `SESSION_REFERENCE_TAG`, whose home is `session_reference_block.rs` (the chat
/// imports that module for it).
pub use crate::lib::session_reference_block::SESSION_REFERENCE_TAG;

/// `SESSION_REFERENCE_NOTE`: one line telling the model what the quoted text is,
/// ahead of the transcript.
pub const SESSION_REFERENCE_NOTE: &str =
    "Quoted from an earlier conversation for background only; it is not part of this request.";

/// What one message may spend on all of its quoted transcripts together.
pub const TOTAL_REFERENCE_MAX_CHARS: usize = 60_000;

/// Under this, a quote carries too little to be worth a block: the reference is
/// reported as unquoted instead of opening a block around a few words.
pub const MIN_REFERENCE_MAX_CHARS: usize = 200;

/// `interface SessionReference`: one token's place in the text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionReference {
    pub start: usize,
    pub end: usize,
    pub title: String,
    pub id: String,
    /// Inside code or escaped: must be left as text.
    pub protected: bool,
}

/// `\[([^\]\r\n]*)\]\(#session:(uuid)\)`: the tokens in `text`, as
/// `(start, end, title, id)`.
fn find_tokens(text: &str) -> Vec<(usize, usize, String, String)> {
    let bytes = text.as_bytes();
    let mut tokens: Vec<(usize, usize, String, String)> = Vec::new();
    let mut index = 0;
    while let Some(offset) = text[index..].find('[') {
        let start = index + offset;
        let title_start = start + 1;
        let mut cursor = title_start;
        let mut title_end: Option<usize> = None;
        while cursor < bytes.len() {
            match bytes[cursor] {
                b']' => {
                    title_end = Some(cursor);
                    break;
                }
                b'\r' | b'\n' => break,
                _ => cursor += 1,
            }
        }
        let Some(title_end) = title_end else {
            index = start + 1;
            if index >= text.len() {
                break;
            }
            continue;
        };
        // The token text includes the `]`, as the source regex does.
        let after = title_end;
        if !text[after..].starts_with("](#session:") {
            index = start + 1;
            if index >= text.len() {
                break;
            }
            continue;
        }
        let id_start = after + "](#session:".len();
        let id_end = id_start + 36;
        if text.get(id_start..id_end).is_some_and(is_reference_session_id)
            && text.get(id_end..).is_some_and(|rest| rest.starts_with(')'))
        {
            tokens.push((
                start,
                id_end + 1,
                text[title_start..title_end].to_string(),
                text[id_start..id_end].to_string(),
            ));
            index = id_end + 1;
        } else {
            index = start + 1;
        }
        if index >= text.len() {
            break;
        }
    }
    tokens
}

/// `[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}`.
fn is_reference_session_id(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 36 {
        return false;
    }
    bytes.iter().enumerate().all(|(index, byte)| {
        if matches!(index, 8 | 13 | 18 | 23) {
            *byte == b'-'
        } else {
            byte.is_ascii_hexdigit()
        }
    })
}

/// `/^ {0,3}(`{3,}|~{3,})(.*)$/`: a fence line's marker character, its run length
/// and what follows it.
fn fence_line(line: &str) -> Option<(char, usize, &str)> {
    let mut index = 0;
    while index < 3 && line.as_bytes().get(index) == Some(&b' ') {
        index += 1;
    }
    let marker = *line.as_bytes().get(index)? as char;
    if marker != '`' && marker != '~' {
        return None;
    }
    let run_start = index;
    while line.as_bytes().get(index) == Some(&(marker as u8)) {
        index += 1;
    }
    let run = index - run_start;
    if run < 3 {
        return None;
    }
    Some((marker, run, &line[index..]))
}

/// `codeRanges()`: the range of the text that Markdown treats as code — fenced
/// blocks, lines indented 4 spaces or a tab, and inline backtick spans.
pub fn code_ranges(text: &str) -> Vec<(usize, usize)> {
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    let mut fence: Option<(char, usize, usize)> = None;
    let mut offset = 0;
    for line in text.split('\n') {
        if fence.is_none() && (line.starts_with("    ") || line.starts_with('\t')) {
            ranges.push((offset, offset + line.len()));
        }
        if let Some((marker, run, rest)) = fence_line(line) {
            match fence {
                None => {
                    if marker != '`' || !rest.contains('`') {
                        fence = Some((marker, run, offset));
                    }
                }
                Some((fence_marker, fence_run, fence_start)) => {
                    if marker == fence_marker && run >= fence_run && rest.trim().is_empty() {
                        ranges.push((fence_start, offset + line.len()));
                        fence = None;
                    }
                }
            }
        }
        offset += line.len() + 1;
    }
    if let Some((_, _, fence_start)) = fence {
        ranges.push((fence_start, text.len()));
    }

    // Inline backtick spans: a run opens at the next run of the same length that is
    // not already inside a code range.
    let mut runs: Vec<(usize, usize)> = Vec::new();
    let bytes = text.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'`' {
            let start = index;
            while bytes.get(index) == Some(&b'`') {
                index += 1;
            }
            runs.push((start, index - start));
        } else {
            index += 1;
        }
    }
    let inside = |position: usize, ranges: &[(usize, usize)]| {
        ranges
            .iter()
            .any(|(start, end)| position >= *start && position < *end)
    };
    let mut open_index = 0;
    while open_index < runs.len() {
        let (open_start, open_length) = runs[open_index];
        if inside(open_start, &ranges) {
            open_index += 1;
            continue;
        }
        let mut close_index = open_index + 1;
        while close_index < runs.len() {
            let (close_start, close_length) = runs[close_index];
            if inside(close_start, &ranges) {
                break;
            }
            if close_length == open_length {
                ranges.push((open_start, close_start + close_length));
                open_index = close_index + 1;
                break;
            }
            close_index += 1;
        }
        if close_index >= runs.len() {
            open_index += 1;
        }
    }
    ranges
}

/// `findSessionReferences()`.
pub fn find_session_references(text: &str) -> Vec<SessionReference> {
    let ranges = code_ranges(text);
    let is_protected = |start: usize| {
        ranges
            .iter()
            .any(|(range_start, range_end)| start >= *range_start && start < *range_end)
    };
    let is_escaped = |start: usize| {
        let bytes = text.as_bytes();
        let mut cursor = start;
        let mut count = 0;
        while cursor > 0 {
            cursor -= 1;
            if bytes[cursor] == b'\\' {
                count += 1;
            } else {
                break;
            }
        }
        count % 2 == 1
    };
    find_tokens(text)
        .into_iter()
        .map(|(start, end, title, id)| SessionReference {
            start,
            end,
            protected: is_protected(start) || is_escaped(start),
            title,
            id,
        })
        .collect()
}

/// `interface ReferenceSession`: the resolved session a block is built from.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReferenceSession {
    pub id: String,
    /// The session file the quote was read from: the agent can `read` it for detail.
    pub path: String,
    pub title: Option<String>,
    /// The session's project folder, for the block's tooltip.
    pub cwd: Option<String>,
    /// When the session file last changed, ISO, for the block's tooltip.
    pub modified: Option<String>,
    pub markdown: String,
    /// Messages on the referenced branch, the elided ones included.
    pub message_count: usize,
    /// Messages the transcript leaves out of its middle.
    pub omitted_messages: usize,
}

/// `attribute()`: a value inside a double-quoted attribute — no markup, no line
/// breaks.
pub fn attribute(value: &str) -> String {
    let escaped = value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;");
    let mut collapsed = String::with_capacity(escaped.len());
    let mut in_break = false;
    for ch in escaped.chars() {
        if ch == '\r' || ch == '\n' {
            if !in_break {
                collapsed.push(' ');
                in_break = true;
            }
        } else {
            collapsed.push(ch);
            in_break = false;
        }
    }
    collapsed.trim().to_string()
}

/// `buildReferenceBlock()`: the block one token becomes — the tag naming the source
/// session, a line marking the quote as background, and the bounded transcript.
pub fn build_reference_block(reference: &ReferenceSession, token_title: &str) -> String {
    // `(ref.title || tokenTitle || "").trim() || "(untitled session)"`: the
    // `||` runs before `trim()`, so a whitespace-only ref title does not fall
    // back to the token's title — it becomes the untitled placeholder.
    let chosen = match reference.title.as_deref() {
        Some(title) if !title.is_empty() => title,
        _ if !token_title.is_empty() => token_title,
        _ => "",
    };
    let title = match chosen.trim() {
        "" => "(untitled session)".to_string(),
        title => title.to_string(),
    };
    let mut attributes = vec![
        format!("title=\"{}\"", attribute(&title)),
        format!("id=\"{}\"", attribute(&reference.id)),
        format!("path=\"{}\"", attribute(&reference.path)),
    ];
    if let Some(cwd) = reference.cwd.as_deref() {
        if !cwd.is_empty() {
            attributes.push(format!("cwd=\"{}\"", attribute(cwd)));
        }
    }
    if let Some(modified) = reference.modified.as_deref() {
        if !modified.is_empty() {
            attributes.push(format!("modified=\"{}\"", attribute(modified)));
        }
    }
    attributes.push(format!("messages=\"{}\"", reference.message_count));
    attributes.push(format!("omitted=\"{}\"", reference.omitted_messages));

    let body = if reference.markdown.is_empty() {
        "(no user or assistant messages on this branch)"
    } else {
        reference.markdown.as_str()
    };
    [
        format!("<{} {}>", SESSION_REFERENCE_TAG, attributes.join(" ")),
        // The path in the body, not only in the tag: the expanded block shows the
        // body, so the user sees the file the agent is told it may read.
        format!(
            "{} The whole session is in {}",
            SESSION_REFERENCE_NOTE, reference.path
        ),
        String::new(),
        body.to_string(),
        format!("</{}>", SESSION_REFERENCE_TAG),
    ]
    .join("\n")
}

/// `expandSessionReferences()`: replace every unprotected # session reference in
/// `text`.
///
/// A reference whose session cannot be resolved becomes an explicit unavailable
/// note instead of a dead token; protected ones are left untouched. The references
/// share one character budget (`max_chars`, `TOTAL_REFERENCE_MAX_CHARS` by
/// default) taken in order, and one that arrives with too little left is named as
/// unquoted rather than silently dropped.
// TODO(untranslated): expandSessionReferences is `async` and awaits `resolve()`
// (a disk read through the SDK); the host resolves and this function stays
// synchronous. A resolver that throws is `None` here.
pub fn expand_session_references(
    text: &str,
    resolve: &mut dyn FnMut(&str, usize) -> Option<ReferenceSession>,
    max_chars: Option<usize>,
) -> String {
    let references = find_session_references(text);
    if references.is_empty() {
        return text.to_string();
    }
    let mut remaining = max_chars.unwrap_or(TOTAL_REFERENCE_MAX_CHARS);
    let mut resolved: HashMap<String, Option<ReferenceSession>> = HashMap::new();
    let mut result = String::new();
    let mut position = 0;
    for reference in &references {
        result.push_str(&text[position..reference.start]);
        position = reference.end;
        if reference.protected {
            result.push_str(&text[reference.start..reference.end]);
            continue;
        }
        let name = if reference.title.is_empty() {
            reference.id.clone()
        } else {
            reference.title.clone()
        };
        if remaining < MIN_REFERENCE_MAX_CHARS {
            result.push_str(&format!(
                "(A referenced session was not quoted: this message's reference budget is used up: {}.)",
                name
            ));
            continue;
        }
        if !resolved.contains_key(&reference.id) {
            let answer = resolve(&reference.id, remaining);
            resolved.insert(reference.id.clone(), answer);
        }
        let session = resolved.get(&reference.id).cloned().flatten();
        let Some(session) = session else {
            result.push_str(&format!(
                "(A referenced session could not be read: {}.)",
                name
            ));
            continue;
        };
        let block = build_reference_block(&session, &reference.title);
        result.push_str(&block);
        // What the message grew by is what the reference spent; the tag and its
        // attributes are part of that, so the budget bounds the expanded text.
        remaining = remaining.saturating_sub(utf16_len(&block));
    }
    result.push_str(&text[position..]);
    result
}

/// `interface SessionManagerLike`: the minimal `SessionManager` surface the
/// send-time resolver needs.
pub trait SessionManagerLike {
    fn get_entries(&self) -> Vec<TranscriptEntry>;
    fn get_leaf_id(&self) -> Option<String>;
    fn get_session_name(&self) -> Option<String>;
    /// `{ cwd?, timestamp? }`, `None` when the file has no header.
    fn get_header(&self) -> Option<SessionHeaderLike>;
}

/// The header fields the resolver reads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SessionHeaderLike {
    pub cwd: Option<String>,
    pub timestamp: Option<String>,
}

/// `interface SessionReferenceSendDeps`: what the send-time resolver reads besides
/// the reference itself. Injected so this module stays free of node imports.
pub struct SessionReferenceSendDeps<'a> {
    pub open_session_manager: &'a dyn Fn(&str) -> Box<dyn SessionManagerLike>,
    pub resolve_session_path: &'a dyn Fn(&str) -> Option<String>,
    /// The session file's last change, ISO, for the block's tooltip; unknown is fine.
    pub modified_at: Option<&'a dyn Fn(&str) -> Option<String>>,
}

/// `resolveSessionReferenceForSend()`: the send-time resolver for pi-web — read the
/// referenced session file from disk and render its active branch as bounded
/// Markdown. Never starts a wrapper; a file that vanished answers `None`.
/// `max_chars` is what the message's shared budget has left, capped at one
/// transcript's own limit.
pub fn resolve_session_reference_for_send(
    id: &str,
    deps: &SessionReferenceSendDeps<'_>,
    max_chars: Option<usize>,
) -> Option<ReferenceSession> {
    let max_chars = max_chars.unwrap_or(TRANSCRIPT_MAX_CHARS);
    let file_path = (deps.resolve_session_path)(id)?;
    let manager = (deps.open_session_manager)(&file_path);
    let entries = manager.get_entries();
    let rendered = session_to_markdown(
        &entries,
        manager.get_leaf_id().as_deref(),
        None,
        Some(max_chars.min(TRANSCRIPT_MAX_CHARS)),
    );
    let header = manager.get_header();
    let modified = deps
        .modified_at
        .and_then(|modified_at| modified_at(&file_path));
    Some(ReferenceSession {
        id: id.to_string(),
        path: file_path,
        title: manager.get_session_name(),
        cwd: header
            .as_ref()
            .and_then(|header| header.cwd.clone())
            .filter(|cwd| !cwd.is_empty()),
        modified,
        markdown: rendered.markdown,
        message_count: rendered.message_count,
        omitted_messages: rendered.omitted_messages,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lib::session_markdown::{ContentBlock, MarkdownMessage, MessageContent, TranscriptEntry};

    const ID: &str = "550e8400-e29b-41d4-a716-446655440000";
    const ID2: &str = "550e8400-e29b-41d4-a716-446655440001";

    fn token(title: &str, id: &str) -> String {
        format!("[{}](#session:{})", title, id)
    }

    fn reference(id: &str) -> ReferenceSession {
        ReferenceSession {
            id: id.to_string(),
            path: "/tmp/s.jsonl".into(),
            title: Some("Fix the bug".into()),
            cwd: Some("/home/me".into()),
            modified: Some("2026-01-02T03:04:05.000Z".into()),
            markdown: "User: hello\n\nAssistant: hi".into(),
            message_count: 2,
            omitted_messages: 0,
        }
    }

    #[test]
    fn tokens_are_found_with_their_title_and_id() {
        let text = format!("see {} now", token("Fix it", ID));
        let references = find_session_references(&text);
        assert_eq!(references.len(), 1);
        assert_eq!(references[0].title, "Fix it");
        assert_eq!(references[0].id, ID);
        assert!(!references[0].protected);
        assert_eq!(&text[references[0].start..references[0].end], token("Fix it", ID));
        // A malformed id is no token.
        assert!(find_session_references("[t](#session:not-a-uuid)").is_empty());
        assert!(find_session_references(&format!("[t](#session:{})", &ID[..35])).is_empty());
    }

    #[test]
    fn code_and_escapes_protect_a_token() {
        let token_text = token("t", ID);
        assert!(find_session_references(&format!("`{}`", token_text))[0].protected);
        assert!(find_session_references(&format!("```\n{}\n```", token_text))[0].protected);
        assert!(find_session_references(&format!("    {}", token_text))[0].protected);
        assert!(find_session_references(&format!("\\{}", token_text))[0].protected);
        assert!(!find_session_references(&format!("\\\\{}", token_text))[0].protected);
    }

    #[test]
    fn a_fence_only_closes_on_its_own_marker() {
        let token_text = token("t", ID);
        let text = format!("```\n{}\n~~~\nstill code\n```", token_text);
        let references = find_session_references(&text);
        assert_eq!(references.len(), 1);
        assert!(references[0].protected);
        // An indented line inside a fence is not its own range but is covered by it.
        let ranges = code_ranges("```\ncode\n```");
        assert_eq!(ranges, vec![(0, 12)]);
    }

    #[test]
    fn a_block_names_the_session_and_carries_the_transcript() {
        let block = build_reference_block(&reference(ID), "Fix it");
        assert!(block.starts_with(&format!("<session-reference title=\"Fix the bug\" id=\"{}\" path=\"/tmp/s.jsonl\" cwd=\"/home/me\" modified=\"2026-01-02T03:04:05.000Z\" messages=\"2\" omitted=\"0\">", ID)));
        assert!(block.contains(SESSION_REFERENCE_NOTE));
        assert!(block.contains("The whole session is in /tmp/s.jsonl"));
        assert!(block.ends_with("User: hello\n\nAssistant: hi\n</session-reference>"));
    }

    #[test]
    fn a_block_falls_back_for_a_missing_title_and_body() {
        let bare = ReferenceSession {
            id: ID.into(),
            path: "/tmp/s.jsonl".into(),
            title: None,
            cwd: None,
            modified: None,
            markdown: String::new(),
            message_count: 0,
            omitted_messages: 0,
        };
        let block = build_reference_block(&bare, "");
        assert!(block.contains("title=\"(untitled session)\""));
        assert!(!block.contains("cwd="));
        assert!(!block.contains("modified="));
        assert!(block.contains("(no user or assistant messages on this branch)"));
        assert!(build_reference_block(&bare, "From the token").contains("title=\"From the token\""));
    }

    #[test]
    fn attributes_are_escaped_and_one_line() {
        assert_eq!(attribute("a & b <c> \"d\""), "a &amp; b &lt;c&gt; &quot;d&quot;");
        assert_eq!(attribute("two\nlines"), "two lines");
        assert_eq!(attribute("  padded  "), "padded");
    }

    #[test]
    fn a_token_expands_to_a_block_and_a_protected_one_stays() {
        let text = format!("{} and `{}`", token("t", ID), token("t", ID2));
        let mut calls: Vec<String> = Vec::new();
        let expanded = expand_session_references(
            &text,
            &mut |id, _remaining| {
                calls.push(id.to_string());
                Some(reference(id))
            },
            None,
        );
        assert_eq!(calls, vec![ID.to_string()]);
        assert!(expanded.contains("<session-reference"));
        assert!(expanded.contains(&format!("`{}`", token("t", ID2))));
        assert!(expanded.contains(" and "));
    }

    #[test]
    fn an_unreadable_session_is_named() {
        let text = token("Gone", ID);
        let expanded = expand_session_references(&text, &mut |_, _| None, None);
        assert_eq!(
            expanded,
            "(A referenced session could not be read: Gone.)"
        );
        let untitled = token("", ID);
        assert_eq!(
            expand_session_references(&untitled, &mut |_, _| None, None),
            format!("(A referenced session could not be read: {}.)", ID)
        );
    }

    #[test]
    fn the_shared_budget_bounds_the_quotes() {
        let text = format!("{} {}", token("One", ID), token("Two", ID2));
        // 200 characters is the minimum a quote may start with.
        let expanded = expand_session_references(
            &text,
            &mut |id, remaining| {
                assert_eq!(remaining, 200);
                Some(reference(id))
            },
            Some(200),
        );
        assert!(expanded.contains("<session-reference"));
        assert!(expanded.contains(
            "(A referenced session was not quoted: this message's reference budget is used up: Two.)"
        ));
        // Nothing is expanded when the budget starts under the minimum.
        let nothing = expand_session_references(
            &token("One", ID),
            &mut |_, _| panic!("no resolve with no budget"),
            Some(199),
        );
        assert_eq!(
            nothing,
            "(A referenced session was not quoted: this message's reference budget is used up: One.)"
        );
    }

    #[test]
    fn a_session_is_resolved_once_per_id() {
        let text = format!("{} {}", token("One", ID), token("One", ID));
        let mut calls = 0;
        let expanded = expand_session_references(
            &text,
            &mut |id, _| {
                calls += 1;
                Some(reference(id))
            },
            None,
        );
        assert_eq!(calls, 1);
        assert_eq!(expanded.matches("<session-reference").count(), 2);
    }

    #[derive(Clone)]
    struct Manager {
        entries: Vec<TranscriptEntry>,
        leaf: Option<String>,
        name: Option<String>,
        header: Option<SessionHeaderLike>,
    }

    impl SessionManagerLike for Manager {
        fn get_entries(&self) -> Vec<TranscriptEntry> {
            self.entries.clone()
        }
        fn get_leaf_id(&self) -> Option<String> {
            self.leaf.clone()
        }
        fn get_session_name(&self) -> Option<String> {
            self.name.clone()
        }
        fn get_header(&self) -> Option<SessionHeaderLike> {
            self.header.clone()
        }
    }

    #[test]
    fn the_send_resolver_reads_the_file_and_renders_its_branch() {
        let manager = Manager {
            entries: vec![
                TranscriptEntry {
                    id: "u1".into(),
                    parent_id: None,
                    entry_type: "message".into(),
                    message: Some(MarkdownMessage {
                        role: Some("user".into()),
                        stop_reason: None,
                        content: Some(MessageContent::Blocks(vec![ContentBlock {
                            block_type: Some("text".into()),
                            text: Some("hello".into()),
                        }])),
                    }),
                },
                TranscriptEntry {
                    id: "a1".into(),
                    parent_id: Some("u1".into()),
                    entry_type: "message".into(),
                    message: Some(MarkdownMessage {
                        role: Some("assistant".into()),
                        stop_reason: None,
                        content: Some(MessageContent::Blocks(vec![ContentBlock {
                            block_type: Some("text".into()),
                            text: Some("hi".into()),
                        }])),
                    }),
                },
            ],
            leaf: Some("a1".into()),
            name: Some("Named".into()),
            header: Some(SessionHeaderLike {
                cwd: Some("/home/me".into()),
                timestamp: None,
            }),
        };
        let open = |_: &str| Box::new(manager.clone()) as Box<dyn SessionManagerLike>;
        let resolve_path = |id: &str| Some(format!("/tmp/{}.jsonl", id));
        let modified_at = |_: &str| Some("2026-01-02T03:04:05.000Z".to_string());
        let deps = SessionReferenceSendDeps {
            open_session_manager: &open,
            resolve_session_path: &resolve_path,
            modified_at: Some(&modified_at),
        };
        let resolved = resolve_session_reference_for_send(ID, &deps, None).unwrap();
        assert_eq!(resolved.id, ID);
        assert_eq!(resolved.path, format!("/tmp/{}.jsonl", ID));
        assert_eq!(resolved.title.as_deref(), Some("Named"));
        assert_eq!(resolved.cwd.as_deref(), Some("/home/me"));
        assert_eq!(resolved.modified.as_deref(), Some("2026-01-02T03:04:05.000Z"));
        assert_eq!(resolved.markdown, "User: hello\n\nAssistant: hi");
        assert_eq!(resolved.message_count, 2);

        // A file that vanished answers null.
        let missing = |_: &str| None;
        let deps = SessionReferenceSendDeps {
            open_session_manager: &open,
            resolve_session_path: &missing,
            modified_at: None,
        };
        assert_eq!(resolve_session_reference_for_send(ID, &deps, None), None);
    }
}

#[cfg(test)]
mod session_reference_depth_tests {
    use super::*;

    fn reference(title: Option<&str>, markdown: &str) -> ReferenceSession {
        ReferenceSession {
            id: "id<1>".into(),
            path: "/s/a&b.jsonl".into(),
            title: title.map(str::to_string),
            cwd: Some("/repo".into()),
            modified: None,
            markdown: markdown.into(),
            message_count: 2,
            omitted_messages: 1,
        }
    }

    #[test]
    fn attribute_escapes_markup_and_collapses_line_breaks() {
        assert_eq!(attribute("a & <b> \"c\"\r\n\r\nd"), "a &amp; &lt;b&gt; &quot;c&quot; d");
        assert_eq!(attribute("\n  x  \n"), "x");
        assert_eq!(attribute(""), "");
        assert_eq!(attribute("a\nb"), "a b");
    }

    #[test]
    fn a_blank_reference_title_does_not_fall_back_to_the_token_title() {
        let block = build_reference_block(&reference(Some("   "), "body"), "Token");
        assert!(block.starts_with("<session-reference title=\"(untitled session)\" "));
        let block = build_reference_block(&reference(None, "body"), "  Token  ");
        assert!(block.starts_with("<session-reference title=\"Token\" "));
        let block = build_reference_block(&reference(Some(""), ""), " ");
        assert!(block.starts_with("<session-reference title=\"(untitled session)\" "));
        assert!(block.contains("(no user or assistant messages on this branch)"));
    }

    #[test]
    fn the_block_attributes_are_in_the_sources_order() {
        let block = build_reference_block(&reference(Some("T"), "hello"), "");
        let first = block.lines().next().unwrap();
        assert_eq!(
            first,
            "<session-reference title=\"T\" id=\"id&lt;1&gt;\" path=\"/s/a&amp;b.jsonl\" cwd=\"/repo\" messages=\"2\" omitted=\"1\">"
        );
        // An empty cwd/modified attribute is omitted.
        let mut ref_without = reference(None, "x");
        ref_without.cwd = Some(String::new());
        ref_without.modified = Some(String::new());
        let block = build_reference_block(&ref_without, "T");
        assert!(!block.lines().next().unwrap().contains("cwd=\"\""));
        assert!(!block.lines().next().unwrap().contains("modified=\"\""));
    }

    #[test]
    fn code_ranges_cover_fences_indented_lines_and_inline_spans() {
        let text = "a `b` c\n```\nd\n```\n    e\n";
        let ranges = code_ranges(text);
        assert!(ranges.iter().any(|(start, end)| &text[*start..*end] == "`b`"));
        // "a `b` c" is 7 bytes, so the fence opens at offset 8.
        assert!(ranges.iter().any(|(start, _)| *start == 8));
        let text = "a `x` and ``y`` and `z`";
        let refs = find_session_references(text);
        assert!(refs.is_empty());
    }

    #[test]
    fn an_escaped_token_is_protected_and_a_token_in_code_too() {
        let token = "[T](#session:550e8400-e29b-41d4-a716-446655440000)";
        assert_eq!(find_session_references(token).len(), 1);
        assert!(!find_session_references(token)[0].protected);
        assert!(find_session_references(&format!("\\{}", token))[0].protected);
        assert!(find_session_references(&format!("`{}`", token))[0].protected);
        // Two backslashes are an escaped backslash, not an escape.
        assert!(!find_session_references(&format!("\\\\{}", token))[0].protected);
    }

    #[test]
    fn the_shared_budget_names_later_references_as_unquoted() {
        let text = "[A](#session:550e8400-e29b-41d4-a716-446655440000) [B](#session:550e8400-e29b-41d4-a716-446655440001)";
        let mut describe = |id: &str, _max: usize| {
            Some(ReferenceSession {
                id: id.into(),
                path: "/p".into(),
                title: None,
                cwd: None,
                modified: None,
                // A block a little over the 200-character floor.
                markdown: "x".repeat(300),
                message_count: 1,
                omitted_messages: 0,
            })
        };
        // The first block spends most of 350; the second sees under 200 left.
        let expanded = expand_session_references(text, &mut describe, Some(350));
        assert!(expanded.contains("<session-reference"));
        assert!(expanded.contains("budget is used up: B"));
        // With the default budget both are quoted.
        let expanded = expand_session_references(text, &mut describe, None);
        assert_eq!(expanded.matches("<session-reference").count(), 2);
        assert!(!expanded.contains("budget is used up"));
    }
}


/// `SESSION_REFERENCE_TOKEN_RE`, as the pattern text the scanner follows.
pub const SESSION_REFERENCE_TOKEN_RE: &str =
    r"\[([^\]\r\n]*)\]\(#session:([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12})\)";

