//! Translated from pi-web lib/session-search.ts, function by function, as far as it
//! is not the file system.
//!
//! Searching session transcripts: the terms a query is split into, the lines of a
//! session file that are searched, and where a hit sits. The reading itself
//! (`createReadStream`, the scan cache's `stat`s, the deadline) is the host's; the
//! cache's bookkeeping is translated as the pure part it is.

use crate::lib::session_family::{
    SessionInfo, SessionRelation, SIDE_BOUNDARY_MESSAGE_TYPE, SIDE_SESSION_NAME,
};
use crate::lib::text_cut::slice_text;
use crate::lib::tool_fields::JsonValue;

/// `MAX_RESULTS`.
pub const MAX_RESULTS: usize = 30;
/// `MAX_FILE_BYTES`: also what bounds a single line — a pasted image or a tool result
/// with one is megabytes of base64. 64 MB.
pub const MAX_FILE_BYTES: usize = 64 * 1024 * 1024;
/// `TIME_BUDGET_MS`: only a cold cache comes near this — the first search after a
/// start.
pub const TIME_BUDGET_MS: f64 = 10_000.0;
/// `ALWAYS_SEARCHED`: the newest sessions are searched whether or not the cache can
/// hold them. Past these, a full cache ends the search: what it cannot keep would be
/// read from disk again on every keystroke.
pub const ALWAYS_SEARCHED: usize = 500;
/// `RESUME_SAMPLE_BYTES`.
pub const RESUME_SAMPLE_BYTES: usize = 512;
/// `CACHE_TEXT_CHARS`: 32 Mi units of text plus the flat per-message and per-block
/// allowance, about three times the largest library measured.
pub const CACHE_TEXT_CHARS: usize = 32 * 1024 * 1024;

/// `SessionSearchResult`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionSearchResult {
    pub session: SessionInfo,
    pub entry_id: Option<String>,
    pub block_index: usize,
    /// A title hit has no message entry to reveal.
    pub title_match: bool,
    pub before: String,
    pub match_text: String,
    pub after: String,
}

/// `SessionSearchResponse`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SessionSearchResponse {
    pub results: Vec<SessionSearchResult>,
    pub truncated: bool,
}

/// `SessionMessage["blocks"]`: a text block with its index in the original content
/// array.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchBlock {
    pub block_index: usize,
    pub text: String,
}

/// `SessionMessage`: one message's searchable text, with the content-array indexes the
/// viewer needs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SearchMessage {
    pub entry_id: Option<String>,
    pub blocks: Vec<SearchBlock>,
}

/// `textBlocks()`: the text blocks of a message, with their index in the original
/// content array.
pub fn text_blocks(content: &JsonValue) -> Vec<SearchBlock> {
    match content {
        JsonValue::Text(text) => vec![SearchBlock {
            block_index: 0,
            text: text.clone(),
        }],
        JsonValue::Array(blocks) => blocks
            .iter()
            .enumerate()
            .filter_map(|(block_index, block)| {
                let JsonValue::Object(entries) = block else {
                    return None;
                };
                let field = |key: &str| {
                    entries
                        .iter()
                        .find(|(name, _)| name == key)
                        .map(|(_, value)| value)
                };
                match (field("type"), field("text")) {
                    (Some(JsonValue::Text(block_type)), Some(JsonValue::Text(text)))
                        if block_type == "text" =>
                    {
                        Some(SearchBlock {
                            block_index,
                            text: text.clone(),
                        })
                    }
                    _ => None,
                }
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// `messageText()`: the blocks' text, joined the way the transcript shows them.
pub fn message_text(message: &SearchMessage) -> String {
    if message.blocks.len() == 1 {
        return message.blocks[0].text.clone();
    }
    message
        .blocks
        .iter()
        .map(|block| block.text.as_str())
        .collect::<Vec<&str>>()
        .join("\n")
}

/// `\s+` folded to one space, as the snippet does.
pub fn fold_whitespace(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_space = false;
    for ch in text.chars() {
        if ch.is_whitespace() {
            if !in_space {
                out.push(' ');
                in_space = true;
            }
        } else {
            out.push(ch);
            in_space = false;
        }
    }
    out
}

/// A term, matched the way `new RegExp(escaped, "i")` matches it: literally, without
/// case. Offsets are character offsets into the original text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchMatcher {
    pub term: String,
}

impl SearchMatcher {
    pub fn new(term: &str) -> Self {
        Self {
            term: term.to_string(),
        }
    }

    /// The first match: its character offset and length.
    pub fn find(&self, text: &str) -> Option<(usize, usize)> {
        let haystack: Vec<char> = text.chars().collect();
        let needle: Vec<char> = self.term.chars().collect();
        if needle.is_empty() {
            return Some((0, 0));
        }
        if needle.len() > haystack.len() {
            return None;
        }
        for start in 0..=(haystack.len() - needle.len()) {
            let matches = (0..needle.len()).all(|offset| {
                haystack[start + offset]
                    .to_lowercase()
                    .eq(needle[offset].to_lowercase())
            });
            if matches {
                return Some((start, needle.len()));
            }
        }
        None
    }

    /// `matcher.test(text)`.
    pub fn test(&self, text: &str) -> bool {
        self.find(text).is_some()
    }
}

/// `snippet()`: where a match sits — its block, plus 80 characters either side with
/// whitespace folded.
pub fn snippet(
    text: &str,
    start: usize,
    length: usize,
    blocks: &[SearchBlock],
) -> (usize, String, String, String) {
    let end = start + length;
    let mut block_offset = 0;
    let mut block_index = blocks.first().map(|block| block.block_index).unwrap_or(0);
    for block in blocks {
        let block_end = block_offset + block.text.chars().count();
        block_offset = block_end + 1;
        if start <= block_end {
            block_index = block.block_index;
            break;
        }
    }
    let before = format!(
        "{}{}",
        if start > 80 { "..." } else { "" },
        fold_whitespace(&slice_text(text, start.saturating_sub(80) as i64, Some(start as i64))).trim_start()
    );
    let match_text = fold_whitespace(&slice_text(text, start as i64, Some(end as i64)));
    let after = format!(
        "{}{}",
        fold_whitespace(&slice_text(text, end as i64, Some((end + 80) as i64))).trim_end(),
        if end + 80 < text.chars().count() {
            "..."
        } else {
            ""
        }
    );
    (block_index, before, match_text, after)
}

/// `sessionMatcher()`: matches one session's messages, from a fresh scan or from the
/// cache — the row shows the first term's first hit, the other terms only have to
/// appear somewhere.
#[derive(Clone, Debug)]
pub struct SessionMatcher {
    pub matchers: Vec<SearchMatcher>,
    hit: Option<SessionSearchResult>,
    pending: Vec<usize>,
    session: SessionInfo,
}

impl SessionMatcher {
    pub fn new(session: SessionInfo, matchers: Vec<SearchMatcher>) -> Self {
        let pending = (1..matchers.len()).collect();
        Self {
            matchers,
            hit: None,
            pending,
            session,
        }
    }

    /// `step()`: `true` once every term has been seen.
    pub fn step(&mut self, message: &SearchMessage) -> bool {
        let text = message_text(message);
        self.pending.retain(|index| !self.matchers[*index].test(&text));
        if self.hit.is_none() {
            if let Some((start, length)) = self.matchers.first().and_then(|matcher| matcher.find(&text)) {
                let (block_index, before, match_text, after) = snippet(&text, start, length, &message.blocks);
                self.hit = Some(SessionSearchResult {
                    session: self.session.clone(),
                    entry_id: message.entry_id.clone(),
                    block_index,
                    title_match: false,
                    before,
                    match_text,
                    after,
                });
            }
        }
        self.hit.is_some() && self.pending.is_empty()
    }

    /// `result()`: the hit, once every term was found.
    pub fn result(&self) -> Option<&SessionSearchResult> {
        self.hit.as_ref().filter(|_| self.pending.is_empty())
    }
}

/// The entry `lineMessage()` reads, as the host's `JSON.parse` gives it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SearchLineEntry {
    pub entry_type: Option<String>,
    pub custom_type: Option<String>,
    pub id: Option<String>,
    pub message_role: Option<String>,
    pub content: JsonValue,
}

/// `lineMessage()`: the searchable message on one line of a session file, or `None`;
/// `past_boundary` learns of the boundary. `parse` is the host's `JSON.parse`.
pub fn line_message(
    line: &str,
    past_boundary: &mut bool,
    parse: impl Fn(&str) -> Option<SearchLineEntry>,
) -> Option<SearchMessage> {
    if !*past_boundary && !line.contains(SIDE_BOUNDARY_MESSAGE_TYPE) {
        return None;
    }
    let entry = parse(line)?;
    // The boundary itself is boilerplate, never a hit.
    if entry.entry_type.as_deref() == Some("custom_message")
        && entry.custom_type.as_deref() == Some(SIDE_BOUNDARY_MESSAGE_TYPE)
    {
        *past_boundary = true;
        return None;
    }
    if !*past_boundary {
        return None;
    }
    if entry.entry_type.as_deref() != Some("message")
        || !matches!(entry.message_role.as_deref(), Some("user") | Some("assistant"))
    {
        return None;
    }
    let blocks = text_blocks(&entry.content);
    if blocks.is_empty() {
        return None;
    }
    Some(SearchMessage {
        entry_id: entry.id,
        blocks,
    })
}

/// `parseTerms()`: whitespace separates terms and every term must appear somewhere in
/// the session; a double-quoted run stays one exact phrase. A quote opens a phrase only
/// at the start of a term, so `foo"bar` stays literal; an unclosed quote reads to the
/// end of the query.
pub fn parse_terms(query: &str) -> Vec<String> {
    let mut terms: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    for ch in query.chars() {
        if ch == '"' && (quoted || current.is_empty()) {
            if quoted && !current.is_empty() {
                terms.push(current.clone());
            }
            if quoted {
                current.clear();
            }
            quoted = !quoted;
        } else if !quoted && ch.is_whitespace() {
            if !current.is_empty() {
                terms.push(current.clone());
                current.clear();
            }
        } else {
            current.push(ch);
        }
    }
    if !current.is_empty() {
        terms.push(current);
    }
    terms
}

/// The query's terms, deduped: a query of nothing but quotes (`""`) holds no term and
/// is searched as one literal string.
pub fn search_terms(needle: &str) -> Vec<String> {
    let terms = parse_terms(needle);
    let mut unique: Vec<String> = Vec::new();
    for term in if terms.is_empty() { vec![needle.to_string()] } else { terms } {
        if !unique.contains(&term) {
            unique.push(term);
        }
    }
    unique
}

/// `searchSessionContents()`'s guard on the query: `Err` is the `RangeError` it throws.
pub fn validate_query(query: &str) -> Result<String, String> {
    let needle = query.trim().to_string();
    // `needle.length` is UTF-16 units.
    if needle.encode_utf16().count() > 200 {
        return Err("Search query exceeds 200 characters".to_string());
    }
    Ok(needle)
}

/// The sessions a search looks at: the listing's, minus the ones it cannot open,
/// newest first.
pub fn search_candidates(sessions: &[SessionInfo], transient_ids: &[String]) -> Vec<SessionInfo> {
    let session_ids: Vec<&str> = sessions.iter().map(|session| session.id.as_str()).collect();
    let mut candidates: Vec<SessionInfo> = sessions
        .iter()
        .filter(|session| !transient_ids.contains(&session.id) && !session.path.is_empty())
        // A side chat whose parent is gone has no family row in the sidebar either: a
        // hit here could not be opened.
        .filter(|session| match &session.relation {
            Some(SessionRelation::Side { parent_session_id }) => {
                session_ids.contains(&parent_session_id.as_str())
            }
            _ => true,
        })
        .cloned()
        .collect();
    candidates.sort_by(|left, right| right.modified.cmp(&left.modified));
    candidates
}

/// The title a session's name comes from, as a title hit searches it: a side chat's
/// `firstMessage` is its inherited first question, and its name may still be the app's
/// placeholder — neither stands in for a title hit.
pub fn search_title(session: &SessionInfo) -> String {
    match &session.relation {
        Some(SessionRelation::Side { .. }) => match &session.name {
            Some(name) if !name.is_empty() && name != SIDE_SESSION_NAME => name.clone(),
            _ => String::new(),
        },
        _ => match &session.name {
            Some(name) if !name.is_empty() => name.clone(),
            _ => session.first_message.clone(),
        },
    }
}

/// The title hit a session without a body hit reports: every term has to be in the
/// title too — half the terms there and half in the body is no hit.
pub fn title_hit(session: &SessionInfo, matchers: &[SearchMatcher]) -> Option<SessionSearchResult> {
    let title = search_title(session);
    if !matchers.iter().all(|matcher| matcher.test(&title)) {
        return None;
    }
    let (start, length) = matchers.first()?.find(&title)?;
    let characters: Vec<char> = title.chars().collect();
    Some(SessionSearchResult {
        session: session.clone(),
        entry_id: None,
        block_index: 0,
        title_match: true,
        before: characters[..start].iter().collect(),
        match_text: characters[start..start + length].iter().collect(),
        after: characters[start + length..].iter().collect(),
    })
}

/// `textSize()`: what the messages cost to hold — their text, plus an allowance for each
/// message and block, so a file of one-word messages cannot hide its overhead behind a
/// small character count.
pub fn text_size(messages: &[SearchMessage]) -> usize {
    messages
        .iter()
        .map(|message| {
            64 + message.entry_id.as_ref().map(|id| id.chars().count()).unwrap_or(0)
                + message
                    .blocks
                    .iter()
                    .map(|block| 16 + block.text.chars().count())
                    .sum::<usize>()
        })
        .sum()
}

// TODO(untranslated): the scan itself — `createReadStream`/`open`/`stat`, the resume
// sample comparison, `readOn()`'s chunk loop and deadline, the `CachedSession` maps and
// `rememberScan()`'s eviction, and `searchSessionContents()`'s order of reads, abort
// signal and `truncated` flag. Every rule those apply (the terms, the matchers, the
// snippet, the line filter, the title hit, the candidates and their order) is above.

#[cfg(test)]
mod tests {
    use super::*;

    fn session(id: &str, modified: &str) -> SessionInfo {
        SessionInfo {
            path: format!("/s/{}.jsonl", id),
            id: id.to_string(),
            modified: modified.to_string(),
            first_message: "first question".to_string(),
            ..Default::default()
        }
    }

    fn message(text: &str) -> SearchMessage {
        SearchMessage {
            entry_id: Some("e1".to_string()),
            blocks: vec![SearchBlock {
                block_index: 0,
                text: text.to_string(),
            }],
        }
    }

    #[test]
    fn the_query_is_split_into_terms_with_phrases_kept_whole() {
        assert_eq!(parse_terms("fix  the bug"), vec!["fix", "the", "bug"]);
        assert_eq!(parse_terms("\"fix the bug\""), vec!["fix the bug"]);
        assert_eq!(parse_terms("a \"b c\" d"), vec!["a", "b c", "d"]);
        // A quote only opens a phrase at the start of a term.
        assert_eq!(parse_terms("foo\"bar"), vec!["foo\"bar"]);
        // An unclosed quote reads to the end.
        assert_eq!(parse_terms("\"unclosed phrase"), vec!["unclosed phrase"]);
        // Nothing but quotes holds no term: the query itself is the term.
        assert_eq!(parse_terms("\"\""), Vec::<String>::new());
        assert_eq!(search_terms("\"\""), vec!["\"\""]);
        assert_eq!(search_terms("a a b"), vec!["a", "b"]);
    }

    #[test]
    fn the_query_is_bounded_at_two_hundred_characters() {
        assert_eq!(validate_query("  fix  ").unwrap(), "fix");
        assert_eq!(validate_query("").unwrap(), "");
        assert!(validate_query(&"x".repeat(200)).is_ok());
        assert_eq!(
            validate_query(&"x".repeat(201)).unwrap_err(),
            "Search query exceeds 200 characters"
        );
    }

    #[test]
    fn a_term_matches_without_case_and_with_its_offsets() {
        let matcher = SearchMatcher::new("BUG");
        assert_eq!(matcher.find("a bug here"), Some((2, 3)));
        assert_eq!(matcher.find("nothing"), None);
        assert!(matcher.test("A Bug"));
        // A phrase matches across whitespace as written.
        let phrase = SearchMatcher::new("fix the bug");
        assert_eq!(phrase.find("please fix the bug now"), Some((7, 11)));
        assert_eq!(SearchMatcher::new("").find("x"), Some((0, 0)));
    }

    #[test]
    fn a_hit_sits_in_its_block_with_a_snippet_around_it() {
        let blocks = vec![
            SearchBlock {
                block_index: 0,
                text: "first block".to_string(),
            },
            SearchBlock {
                block_index: 2,
                text: "second block has the term".to_string(),
            },
        ];
        let text = message_text(&SearchMessage {
            entry_id: None,
            blocks: blocks.clone(),
        });
        assert_eq!(text, "first block\nsecond block has the term");
        let start = text.find("the term").unwrap();
        let (block_index, before, match_text, after) = snippet(&text, start, "the term".len(), &blocks);
        assert_eq!(block_index, 2);
        assert_eq!(match_text, "the term");
        // `trimStart` only: the space before the hit stays.
        assert_eq!(before, "first block second block has ");
        assert_eq!(after, "");
    }

    #[test]
    fn a_long_snippet_is_cut_with_ellipses() {
        let blocks = vec![SearchBlock {
            block_index: 0,
            text: format!("{}needle{}", "a".repeat(200), "b".repeat(200)),
        }];
        let text = &blocks[0].text;
        let start = text.find("needle").unwrap();
        let (_, before, match_text, after) = snippet(text, start, 6, &blocks);
        assert!(before.starts_with("..."));
        assert!(before.ends_with('a'));
        assert_eq!(match_text, "needle");
        assert!(after.ends_with("..."));
        assert_eq!(before.chars().filter(|c| *c == 'a').count(), 80);
    }

    #[test]
    fn the_first_term_makes_the_hit_and_the_rest_must_appear() {
        let mut matcher = SessionMatcher::new(
            session("s1", "2026-01-01"),
            vec![SearchMatcher::new("bug"), SearchMatcher::new("login")],
        );
        // One message holding every term already completes the match.
        assert!(matcher.step(&message("the bug is in login")));
        let hit = matcher.result().unwrap();
        assert_eq!(hit.entry_id.as_deref(), Some("e1"));
        assert_eq!(hit.match_text, "bug");
        assert_eq!(hit.block_index, 0);
        assert!(!hit.title_match);

        // A session missing one term has no hit.
        let mut missing = SessionMatcher::new(
            session("s2", "2026-01-01"),
            vec![SearchMatcher::new("bug"), SearchMatcher::new("login")],
        );
        assert!(!missing.step(&message("the bug is elsewhere")));
        assert!(missing.result().is_none());
    }

    #[test]
    fn a_line_counts_only_after_a_side_chats_boundary() {
        let mut past_boundary = false;
        let parse = |line: &str| match line {
            line if line.contains(SIDE_BOUNDARY_MESSAGE_TYPE) => Some(SearchLineEntry {
                entry_type: Some("custom_message".into()),
                custom_type: Some(SIDE_BOUNDARY_MESSAGE_TYPE.into()),
                ..Default::default()
            }),
            "user" => Some(SearchLineEntry {
                entry_type: Some("message".into()),
                message_role: Some("user".into()),
                id: Some("e1".into()),
                content: JsonValue::Array(vec![JsonValue::Object(vec![
                    ("type".into(), JsonValue::Text("text".into())),
                    ("text".into(), JsonValue::Text("hello".into())),
                ])]),
                ..Default::default()
            }),
            _ => Some(SearchLineEntry::default()),
        };
        // Before the boundary, nothing is a message.
        assert!(line_message("user", &mut past_boundary, parse).is_none());
        assert!(!past_boundary);
        // The boundary itself is not a hit, but it opens the session.
        assert!(line_message("{\"customType\":\"pi-web:side-boundary\"}", &mut past_boundary, parse).is_none());
        assert!(past_boundary);
        let message = line_message("user", &mut past_boundary, parse).unwrap();
        assert_eq!(message.entry_id.as_deref(), Some("e1"));
        assert_eq!(message.blocks[0].text, "hello");
        // A role that is not searched, and a line that does not parse.
        assert!(line_message("other", &mut past_boundary, |_| Some(SearchLineEntry {
            entry_type: Some("message".into()),
            message_role: Some("toolResult".into()),
            ..Default::default()
        }))
        .is_none());
        assert!(line_message("broken", &mut past_boundary, |_| None).is_none());
    }

    #[test]
    fn the_candidates_are_the_openable_sessions_newest_first() {
        let mut side = session("side", "2026-01-03");
        side.relation = Some(SessionRelation::Side {
            parent_session_id: "root".into(),
        });
        let mut orphan_side = session("orphan", "2026-01-04");
        orphan_side.relation = Some(SessionRelation::Side {
            parent_session_id: "gone".into(),
        });
        let mut subagent = session("sub", "2026-01-02");
        subagent.relation = Some(SessionRelation::Subagent {
            parent_session_id: "root".into(),
            profile: "review".into(),
            description: "d".into(),
            status: crate::lib::session_family::SubagentSessionStatus::Running,
        });
        let mut transient = session("temp", "2026-01-05");
        transient.path = String::new();
        let sessions = vec![
            session("root", "2026-01-01"),
            side,
            orphan_side,
            subagent,
            transient,
        ];
        let candidates = search_candidates(&sessions, &["temp".to_string()]);
        assert_eq!(
            candidates.iter().map(|s| s.id.as_str()).collect::<Vec<&str>>(),
            vec!["side", "sub", "root"]
        );
    }

    #[test]
    fn a_title_hit_needs_every_term_and_names_the_side_chat() {
        let mut named = session("s1", "2026-01-01");
        named.name = Some("Fix the login bug".into());
        let matchers = vec![SearchMatcher::new("login"), SearchMatcher::new("bug")];
        let hit = title_hit(&named, &matchers).unwrap();
        assert!(hit.title_match);
        assert_eq!(hit.match_text, "login");
        assert_eq!(hit.before, "Fix the ");
        assert_eq!(hit.after, " bug");
        assert!(title_hit(&named, &[SearchMatcher::new("login"), SearchMatcher::new("signup")]).is_none());

        // Without a name, the first message is the title.
        let unnamed = session("s2", "2026-01-01");
        assert_eq!(search_title(&unnamed), "first question");
        assert!(title_hit(&unnamed, &[SearchMatcher::new("question")]).is_some());

        // A side chat keeps its own name, never the app's placeholder or the parent's
        // first question.
        let mut side = session("s3", "2026-01-01");
        side.relation = Some(SessionRelation::Side {
            parent_session_id: "root".into(),
        });
        side.name = Some(SIDE_SESSION_NAME.into());
        assert_eq!(search_title(&side), "");
        side.name = Some("Side: my question".into());
        assert_eq!(search_title(&side), "Side: my question");
    }

    #[test]
    fn the_size_of_a_scan_has_its_flat_allowances() {
        let message = SearchMessage {
            entry_id: Some("e1".to_string()),
            blocks: vec![
                SearchBlock {
                    block_index: 0,
                    text: "abcd".to_string(),
                },
                SearchBlock {
                    block_index: 1,
                    text: "ef".to_string(),
                },
            ],
        };
        // 64 + 2 for the id, and 16 + 4, 16 + 2 for the blocks.
        assert_eq!(text_size(&[message]), 64 + 2 + 20 + 18);
        assert_eq!(text_size(&[]), 0);
        assert_eq!(MAX_RESULTS, 30);
        assert_eq!(MAX_FILE_BYTES, 64 * 1024 * 1024);
        assert_eq!(ALWAYS_SEARCHED, 500);
        assert_eq!(RESUME_SAMPLE_BYTES, 512);
        assert_eq!(CACHE_TEXT_CHARS, 32 * 1024 * 1024);
    }
}

#[cfg(test)]
mod session_search_depth_tests {
    use super::*;
    use crate::lib::session_family::{SessionInfo, SessionRelation};

    #[test]
    fn terms_split_on_whitespace_and_respect_quotes() {
        assert_eq!(parse_terms("a b"), vec!["a", "b"]);
        assert_eq!(parse_terms("  a   b  "), vec!["a", "b"]);
        assert_eq!(parse_terms("\"a b\" c"), vec!["a b", "c"]);
        // An unterminated quote keeps its content as one term.
        assert_eq!(parse_terms("\"a b"), vec!["a b"]);
        // A quote in the middle of a word is literal.
        assert_eq!(parse_terms("a\"b"), vec!["a\"b"]);
        // `""` holds no term.
        assert!(parse_terms("\"\"").is_empty());
    }

    #[test]
    fn search_terms_dedupes_and_falls_back_to_the_whole_needle() {
        assert_eq!(search_terms("a a b"), vec!["a", "b"]);
        assert_eq!(search_terms("\"\""), vec!["\"\""]);
        assert_eq!(search_terms("x"), vec!["x"]);
    }

    #[test]
    fn the_query_limit_counts_utf16_units() {
        assert!(validate_query(&"a".repeat(200)).is_ok());
        assert!(validate_query(&"a".repeat(201)).is_err());
        // 101 astral characters are 202 UTF-16 units.
        assert!(validate_query(&"😀".repeat(101)).is_err());
        assert_eq!(validate_query("  hi  ").unwrap(), "hi");
    }

    #[test]
    fn whitespace_folds_to_single_spaces_without_trimming() {
        assert_eq!(fold_whitespace(" a\t\n b "), " a b ");
        assert_eq!(fold_whitespace(""), "");
    }

    #[test]
    fn a_snippet_names_the_first_block_holding_the_start() {
        let blocks = vec![
            SearchBlock { block_index: 0, text: "abc".into() },
            SearchBlock { block_index: 2, text: "def".into() },
        ];
        // Positions: "abc def" — start 3 is still <= block 0's end (3).
        let (index, before, matched, after) = snippet("abc def", 3, 1, &blocks);
        assert_eq!(index, 0);
        assert_eq!(before, "abc");
        assert_eq!(matched, " ");
        assert_eq!(after, "def");
        // Start 4 falls into block 2.
        let (index, _, matched, _) = snippet("abc def", 4, 3, &blocks);
        assert_eq!(index, 2);
        assert_eq!(matched, "def");
        // A long prefix gets the ellipsis.
        let text = format!("{}x", "a".repeat(100));
        let (_, before, _, _) = snippet(&text, 100, 1, &[]);
        assert!(before.starts_with("..."));
    }

    fn session(id: &str, modified: &str, relation: Option<SessionRelation>) -> SessionInfo {
        SessionInfo {
            id: id.into(),
            path: format!("/s/{id}.jsonl"),
            modified: modified.into(),
            first_message: "first".into(),
            relation,
            ..Default::default()
        }
    }

    #[test]
    fn candidates_drop_transient_and_orphaned_sides_and_sort_newest_first() {
        let sessions = vec![
            session("a", "2024-01-01", None),
            session("b", "2024-01-03", None),
            session("side", "2024-01-02", Some(SessionRelation::Side {
                parent_session_id: "a".into(),
            })),
            session("orphan", "2024-01-04", Some(SessionRelation::Side {
                parent_session_id: "gone".into(),
            })),
            SessionInfo { path: String::new(), ..session("nopath", "2024-01-05", None) },
        ];
        let candidates = search_candidates(&sessions, &["b".to_string()]);
        assert_eq!(
            candidates.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(),
            vec!["side", "a"]
        );
    }

    #[test]
    fn a_side_chats_placeholder_name_is_not_a_title_hit() {
        let mut side = session("s", "", Some(SessionRelation::Side {
            parent_session_id: "p".into(),
        }));
        side.name = Some(SIDE_SESSION_NAME.into());
        assert_eq!(search_title(&side), "");
        side.name = Some("Named".into());
        assert_eq!(search_title(&side), "Named");
        let mut plain = session("p", "", None);
        plain.name = None;
        assert_eq!(search_title(&plain), "first");
    }

    #[test]
    fn the_line_reader_skips_everything_before_a_side_boundary() {
        let mut past = false;
        let parse = |line: &str| match line {
            "pi-web:side-boundary" => Some(SearchLineEntry {
                entry_type: Some("custom_message".into()),
                custom_type: Some(SIDE_BOUNDARY_MESSAGE_TYPE.into()),
                id: None,
                message_role: None,
                content: JsonValue::Null,
            }),
            "user" => Some(SearchLineEntry {
                entry_type: Some("message".into()),
                custom_type: None,
                id: Some("e".into()),
                message_role: Some("user".into()),
                content: JsonValue::Text("hit".into()),
            }),
            _ => None,
        };
        // Before the boundary nothing is parsed at all.
        assert_eq!(line_message("user", &mut past, parse), None);
        assert_eq!(line_message("pi-web:side-boundary", &mut past, parse), None);
        assert!(past);
        let message = line_message("user", &mut past, parse).unwrap();
        assert_eq!(message.entry_id.as_deref(), Some("e"));
        assert_eq!(message.blocks[0].text, "hit");
    }
}
