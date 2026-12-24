//! Translated from pi-web lib/session-reference-block.ts, function by function.
//!
//! Reading a sent message's `<session-reference>` blocks back: the server writes
//! one into the text for every # reference (lib/session-reference.ts), so a
//! message that quoted other sessions carries their whole transcript. The chat
//! shows each block as one collapsed line — its title, its message count and a
//! link to that session — and only expands to the text the model actually read.
//!
//! A block's body is plain text, so the whole message stays one string on disk and
//! a nested block (a quoted message that quoted another session) reads back as
//! body text inside the outer one.
//!
//! The source's three RegExps are hand-written scanners below (no `regex`
//! dependency is available). This module is also the home of
//! [`SESSION_REFERENCE_TAG`], which `session_reference.rs` re-exports.

/// `SESSION_REFERENCE_TAG`: the element name the expanded block opens and closes
/// with.
pub const SESSION_REFERENCE_TAG: &str = "session-reference";

/// The full closing tag, as written.
pub fn closing_tag() -> String {
    format!("</{}>", SESSION_REFERENCE_TAG)
}

/// `interface SessionReferenceView`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionReferenceView {
    pub title: String,
    pub id: String,
    /// The referenced session file, as the block recorded it.
    pub path: String,
    /// Its project folder, as the block recorded it; empty when it recorded none.
    pub cwd: String,
    /// When the session file last changed, ISO; empty when the block recorded none.
    pub modified: String,
    /// Messages on the referenced branch; `None` when the block records no count.
    pub messages: Option<i64>,
    /// Messages the transcript left out of its middle; 0 when it kept them all.
    pub omitted: i64,
    /// What the model read: the text between the tags, minus its outer newlines.
    pub body: String,
    /// The tag pair as stored, for a copy that keeps the message whole.
    pub raw: String,
}

/// `type MessageSegment = MessageTextSegment | SessionReferenceView`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MessageSegment {
    Text(String),
    Reference(SessionReferenceView),
}

/// `unescapeAttribute()`: `&lt;`, `&gt;`, `&quot;`, `&#39;` and `&amp;`, in that
/// order (so `&amp;lt;` stays `&lt;`).
pub fn unescape_attribute(value: &str) -> String {
    value
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

/// `attributesOf()`: `([a-zA-Z-]+)="([^"]*)"` over a tag, unescaped. A repeated
/// name keeps its last value, as the source's `Map` does.
pub fn attributes_of(source: &str) -> Vec<(String, String)> {
    let bytes = source.as_bytes();
    let mut attributes: Vec<(String, String)> = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        let name_start = index;
        let mut name_end = index;
        while name_end < bytes.len()
            && (bytes[name_end].is_ascii_alphabetic() || bytes[name_end] == b'-')
        {
            name_end += 1;
        }
        if name_end == name_start {
            index += 1;
            continue;
        }
        if name_end + 1 < bytes.len() && bytes[name_end] == b'=' && bytes[name_end + 1] == b'"' {
            let value_start = name_end + 2;
            match source[value_start..].find('"') {
                Some(offset) => {
                    let value_end = value_start + offset;
                    attributes.push((
                        source[name_start..name_end].to_string(),
                        unescape_attribute(&source[value_start..value_end]),
                    ));
                    index = value_end + 1;
                    continue;
                }
                None => break,
            }
        }
        index = name_end;
    }
    attributes
}

fn attribute<'a>(attributes: &'a [(String, String)], key: &str) -> Option<&'a str> {
    attributes
        .iter()
        .rev()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value.as_str())
}

/// `<session-reference(?:\s+[a-zA-Z-]+="[^"]*")+\s*>`: only a tag carrying
/// attributes opens a block. The server always writes `title`, `id`, `path` and
/// `messages`, while a conversation *about* this feature writes the bare name in
/// prose — reading that as an opening tag would swallow the message.
pub fn match_open_tag(text: &str, start: usize) -> Option<usize> {
    let rest = &text[start..];
    let opening = format!("<{}", SESSION_REFERENCE_TAG);
    if !rest.starts_with(&opening) {
        return None;
    }
    let bytes = rest.as_bytes();
    let mut index = opening.len();
    let mut attributes = 0;
    loop {
        while index < bytes.len() && (bytes[index] as char).is_whitespace() {
            index += 1;
        }
        if index < bytes.len() && bytes[index] == b'>' {
            return if attributes > 0 {
                Some(start + index + 1)
            } else {
                None
            };
        }
        let name_start = index;
        while index < bytes.len() && (bytes[index].is_ascii_alphabetic() || bytes[index] == b'-') {
            index += 1;
        }
        if index == name_start || index >= bytes.len() || bytes[index] != b'=' {
            return None;
        }
        index += 1;
        if index >= bytes.len() || bytes[index] != b'"' {
            return None;
        }
        index += 1;
        while index < bytes.len() && bytes[index] != b'"' {
            index += 1;
        }
        if index >= bytes.len() {
            return None;
        }
        index += 1;
        attributes += 1;
    }
}

/// The next tag at or after `from`: `(index, is_closing, end)`.
fn next_tag(text: &str, from: usize) -> Option<(usize, bool, usize)> {
    let closing = closing_tag();
    let mut index = from;
    while let Some(offset) = text[index..].find('<') {
        let at = index + offset;
        if text[at..].starts_with(&closing) {
            return Some((at, true, at + closing.len()));
        }
        if let Some(end) = match_open_tag(text, at) {
            return Some((at, false, end));
        }
        index = at + 1;
        if index >= text.len() {
            break;
        }
    }
    None
}

/// The next opening tag at or after `from`: `(index, end)`.
fn next_open_tag(text: &str, from: usize) -> Option<(usize, usize)> {
    let mut index = from;
    while let Some(offset) = text[index..].find('<') {
        let at = index + offset;
        if let Some(end) = match_open_tag(text, at) {
            return Some((at, end));
        }
        index = at + 1;
        if index >= text.len() {
            break;
        }
    }
    None
}

/// `closingTagIndex()`: the index of the `</session-reference>` that closes the
/// block opened before `from`, counting the blocks nested inside it. The fallback
/// covers a body that carries a complete block written by hand but no closing tag
/// of its own (a conversation about this feature); `None` when no tag closes it.
pub fn closing_tag_index(text: &str, from: usize) -> Option<usize> {
    let mut cursor = from;
    let mut depth = 1i32;
    let mut first_close: Option<usize> = None;
    while let Some((at, is_closing, end)) = next_tag(text, cursor) {
        if is_closing {
            if first_close.is_none() {
                first_close = Some(at);
            }
            depth -= 1;
            if depth == 0 {
                return Some(at);
            }
        } else {
            depth += 1;
        }
        cursor = end;
    }
    first_close
}

/// `pushText()`: a text segment without its leading newlines and trailing
/// whitespace, dropped when nothing is left.
fn push_text(segments: &mut Vec<MessageSegment>, value: &str) {
    let trimmed = value.trim_start_matches('\n').trim_end();
    if !trimmed.is_empty() {
        segments.push(MessageSegment::Text(trimmed.to_string()));
    }
}

/// `Number.parseInt(value, 10)`: `None` where it yields `NaN`.
fn parse_int_prefix(value: &str) -> Option<i64> {
    let trimmed = value.trim_start();
    let bytes = trimmed.as_bytes();
    let mut index = 0;
    let mut negative = false;
    if index < bytes.len() && (bytes[index] == b'+' || bytes[index] == b'-') {
        negative = bytes[index] == b'-';
        index += 1;
    }
    let digits_start = index;
    while index < bytes.len() && bytes[index].is_ascii_digit() {
        index += 1;
    }
    if index == digits_start {
        return None;
    }
    let parsed: i64 = trimmed[digits_start..index].parse().ok()?;
    Some(if negative { -parsed } else { parsed })
}

/// `splitSessionReferences()`: split a message's text at its reference blocks —
/// what the user typed around them, and one segment per block, in order. An
/// unclosed tag is left as text, so a message that only mentions the syntax never
/// loses its tail.
pub fn split_session_references(text: &str) -> Vec<MessageSegment> {
    let mut segments: Vec<MessageSegment> = Vec::new();
    let closing = closing_tag();
    let mut cursor = 0;
    let mut search_from = 0;
    while let Some((open_at, open_end)) = next_open_tag(text, search_from) {
        if open_at < cursor {
            search_from = open_at + 1;
            continue;
        }
        let body_start = open_end;
        let Some(close_at) = closing_tag_index(text, body_start) else {
            break;
        };
        let attributes = attributes_of(&text[open_at..open_end]);
        let messages = attribute(&attributes, "messages").and_then(parse_int_prefix);
        let omitted = attribute(&attributes, "omitted")
            .and_then(parse_int_prefix)
            .filter(|omitted| *omitted > 0)
            .unwrap_or(0);
        push_text(&mut segments, &text[cursor..open_at]);
        let body = text[body_start..close_at]
            .trim_start_matches('\n')
            .trim_end_matches('\n');
        let raw_end = close_at + closing.len();
        segments.push(MessageSegment::Reference(SessionReferenceView {
            title: attribute(&attributes, "title").unwrap_or("").to_string(),
            id: attribute(&attributes, "id").unwrap_or("").to_string(),
            path: attribute(&attributes, "path").unwrap_or("").to_string(),
            cwd: attribute(&attributes, "cwd").unwrap_or("").to_string(),
            modified: attribute(&attributes, "modified").unwrap_or("").to_string(),
            messages,
            omitted,
            body: body.to_string(),
            raw: text[open_at..raw_end].to_string(),
        }));
        cursor = raw_end;
        search_from = cursor;
    }
    push_text(&mut segments, &text[cursor..]);
    segments
}

/// `sessionReferencesAsMentions()`: a message's text as a label reads it — each
/// quoted session as `#title`, not its transcript.
pub fn session_references_as_mentions(text: &str) -> String {
    let needle = format!("<{} ", SESSION_REFERENCE_TAG);
    if !text.contains(&needle) {
        return text.to_string();
    }
    let segments = split_session_references(text);
    if !segments
        .iter()
        .any(|segment| matches!(segment, MessageSegment::Reference(_)))
    {
        return text.to_string();
    }
    let mentions: Vec<String> = segments
        .iter()
        .map(|segment| match segment {
            MessageSegment::Text(text) => text.clone(),
            MessageSegment::Reference(view) => {
                let title = view.title.trim();
                if title.is_empty() {
                    format!("#{}", view.id.chars().take(8).collect::<String>())
                } else {
                    format!("#{}", title)
                }
            }
        })
        .collect();
    mentions.join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "550e8400-e29b-41d4-a716-446655440000";

    fn block() -> String {
        format!(
            "<{} title=\"Fix &amp; ship\" id=\"{}\" path=\"/tmp/s.jsonl\" messages=\"3\" cwd=\"/home/me\" modified=\"2026-01-02T03:04:05.000Z\">\n\nquoted text\n\n</{}>",
            SESSION_REFERENCE_TAG, ID, SESSION_REFERENCE_TAG
        )
    }

    #[test]
    fn a_block_reads_back_with_its_attributes_and_body() {
        let segments = split_session_references(&block());
        assert_eq!(segments.len(), 1);
        let MessageSegment::Reference(view) = &segments[0] else {
            panic!("expected a reference");
        };
        assert_eq!(view.title, "Fix & ship");
        assert_eq!(view.id, ID);
        assert_eq!(view.path, "/tmp/s.jsonl");
        assert_eq!(view.cwd, "/home/me");
        assert_eq!(view.modified, "2026-01-02T03:04:05.000Z");
        assert_eq!(view.messages, Some(3));
        assert_eq!(view.omitted, 0);
        assert_eq!(view.body, "quoted text");
        assert_eq!(view.raw, block());
    }

    #[test]
    fn the_text_around_a_block_is_kept() {
        let text = format!("before\n\n{}\n\nafter", block());
        let segments = split_session_references(&text);
        assert_eq!(segments.len(), 3);
        assert_eq!(segments[0], MessageSegment::Text("before".into()));
        assert!(matches!(segments[1], MessageSegment::Reference(_)));
        assert_eq!(segments[2], MessageSegment::Text("after".into()));
    }

    #[test]
    fn an_unclosed_tag_is_left_as_text() {
        let text = "<session-reference title=\"t\" id=\"i\" path=\"p\" messages=\"1\">body only";
        assert_eq!(
            split_session_references(text),
            vec![MessageSegment::Text(text.into())]
        );
    }

    #[test]
    fn a_bare_tag_name_is_prose_not_a_block() {
        let text = "we write <session-reference> blocks";
        assert_eq!(
            split_session_references(text),
            vec![MessageSegment::Text(text.into())]
        );
    }

    #[test]
    fn a_nested_block_is_body_text_of_the_outer_one() {
        let inner = block();
        let outer = format!(
            "<{} title=\"Outer\" id=\"{}\" path=\"/tmp/o.jsonl\" messages=\"1\">\n\n{}\n\n</{}>",
            SESSION_REFERENCE_TAG, ID, inner, SESSION_REFERENCE_TAG
        );
        let segments = split_session_references(&outer);
        assert_eq!(segments.len(), 1);
        let MessageSegment::Reference(view) = &segments[0] else {
            panic!("expected a reference");
        };
        assert_eq!(view.title, "Outer");
        assert!(view.body.contains(&inner));
    }

    #[test]
    fn mentions_read_as_hash_titles() {
        let text = format!("before\n\n{}\n\nafter", block());
        assert_eq!(session_references_as_mentions(&text), "before\n\n#Fix & ship\n\nafter");
        let untitled = format!(
            "<{} title=\" \" id=\"{}\" path=\"/tmp/s.jsonl\" messages=\"1\"></{}>",
            SESSION_REFERENCE_TAG, ID, SESSION_REFERENCE_TAG
        );
        assert_eq!(session_references_as_mentions(&untitled), "#550e8400");
        // Nothing to read: the text comes back untouched.
        assert_eq!(session_references_as_mentions("plain"), "plain");
        assert_eq!(
            session_references_as_mentions("about <session-reference title=\"x\"> here"),
            "about <session-reference title=\"x\"> here"
        );
    }

    #[test]
    fn omitted_counts_only_when_positive() {
        let text = format!(
            "<{} title=\"t\" id=\"i\" path=\"p\" messages=\"10\" omitted=\"4\">b</{}>",
            SESSION_REFERENCE_TAG, SESSION_REFERENCE_TAG
        );
        let MessageSegment::Reference(view) = &split_session_references(&text)[0] else {
            panic!("expected a reference");
        };
        assert_eq!(view.messages, Some(10));
        assert_eq!(view.omitted, 4);

        let zero = text.replace("omitted=\"4\"", "omitted=\"0\"");
        let MessageSegment::Reference(view) = &split_session_references(&zero)[0] else {
            panic!("expected a reference");
        };
        assert_eq!(view.omitted, 0);

        let none = format!(
            "<{} title=\"t\" id=\"i\" path=\"p\">b</{}>",
            SESSION_REFERENCE_TAG, SESSION_REFERENCE_TAG
        );
        let MessageSegment::Reference(view) = &split_session_references(&none)[0] else {
            panic!("expected a reference");
        };
        assert_eq!(view.messages, None);
    }

    #[test]
    fn attributes_are_unescaped_and_last_wins() {
        let attributes = attributes_of("<session-reference title=\"a &lt;b&gt;\" title=\"c &quot;d&quot;\">");
        assert_eq!(attribute(&attributes, "title"), Some("c \"d\""));
        assert_eq!(unescape_attribute("&amp;lt;"), "&lt;");
        assert_eq!(unescape_attribute("&#39;"), "'");
        assert_eq!(parse_int_prefix(" 42abc"), Some(42));
        assert_eq!(parse_int_prefix("-7"), Some(-7));
        assert_eq!(parse_int_prefix("abc"), None);
    }
}
