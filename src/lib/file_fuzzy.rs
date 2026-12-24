//! Translated from pi-web lib/file-fuzzy.ts.
//!
//! Pure helpers for the chat input's @ file autocomplete: token detection,
//! server-listing narrowing, the TUI's scoreEntry ranking ladder, and the
//! insertion texts.

use crate::lib::at_path::{split_at_path, AtPathPrefix};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AtFolderContext {
    /// The text before the token.
    pub before: String,
    /// What the row inserted, up to the caret.
    pub inserted: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AtQueryMatch {
    pub start: usize,
    pub query: String,
    pub quoted: bool,
    pub folder: Option<AtFolderContext>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileIndexEntry {
    pub path: String,
    pub is_dir: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct PathListingResponse {
    pub entries: Option<Vec<FileIndexEntry>>,
    pub truncated: Option<bool>,
}

fn is_space(character: char) -> bool {
    character.is_whitespace()
}

/// `extractAtQuery`: an @ token immediately before the cursor, at the start or
/// after whitespace; supports `@"quoted dir/fi`.
pub fn extract_at_query(text_before_cursor: &str) -> Option<AtQueryMatch> {
    let chars: Vec<char> = text_before_cursor.chars().collect();
    for index in (0..chars.len()).rev() {
        if chars[index] != '@' {
            continue;
        }
        if index > 0 && !is_space(chars[index - 1]) {
            continue;
        }
        let rest: String = chars[index + 1..].iter().collect();
        if rest.starts_with('"') {
            let inner: String = rest[1..].to_string();
            if !inner.contains('"') && !inner.contains('\n') {
                return Some(AtQueryMatch {
                    start: index,
                    query: inner,
                    quoted: true,
                    folder: None,
                });
            }
            continue;
        }
        if rest.contains(char::is_whitespace) || rest.contains('"') {
            continue;
        }
        return Some(AtQueryMatch {
            start: index,
            query: rest,
            quoted: false,
            folder: None,
        });
    }
    None
}

/// `nextAtQuery`: keep a just-inserted folder's token while the text still
/// continues it; otherwise detect an @ token.
pub fn next_at_query(previous: Option<&AtQueryMatch>, text: &str, caret: usize) -> Option<AtQueryMatch> {
    let chars: Vec<char> = text.chars().collect();
    let caret = caret.min(chars.len());
    let before_caret: String = chars[..caret].iter().collect();
    if let Some(folder) = previous.and_then(|previous| previous.folder.as_ref()) {
        let prefix = format!("{}{}", folder.before, folder.inserted);
        if before_caret.starts_with(&prefix) {
            let token: String = chars[folder.before.chars().count()..].iter().collect();
            let quoted = folder.inserted.starts_with('"') || token.starts_with('"');
            let tail: String = chars[folder.before.chars().count() + folder.inserted.chars().count()..].iter().collect();
            let valid = if quoted {
                !token[1..].contains('"') && !token[1..].contains('\n')
            } else {
                !token.trim().contains(char::is_whitespace) && !token.contains('"')
            };
            if valid {
                return Some(AtQueryMatch {
                    start: folder.before.chars().count(),
                    query: tail,
                    quoted,
                    folder: Some(folder.clone()),
                });
            }
        }
    }
    extract_at_query(&before_caret)
}

/// `narrowPathListing`: earlier entries narrowed by the begun segment while the
/// same directory's new listing is in flight.
pub fn narrow_path_listing(
    query: &str,
    last: Option<&(String, PathListingResponse)>,
) -> Vec<FileIndexEntry> {
    let Some(begun) = split_at_path(query) else {
        return Vec::new();
    };
    let Some((last_query, last_data)) = last else {
        return Vec::new();
    };
    let Some(listed) = split_at_path(last_query) else {
        return Vec::new();
    };
    if listed.display_base != begun.display_base {
        return Vec::new();
    }
    filter_path_entries(
        last_data.entries.as_deref().unwrap_or(&[]),
        &begun.display_base,
        &begun.name_prefix,
    )
}

fn path_depth(path: &str) -> usize {
    path.chars().filter(|character| *character == '/').count()
}

/// `buildEntriesFromFiles`: derive directory entries from file paths; base
/// order shallow-first then alphabetical.
pub fn build_entries_from_files(files: &[String]) -> Vec<FileIndexEntry> {
    let mut dirs: Vec<String> = Vec::new();
    for file in files {
        let mut search_from = 0usize;
        while let Some(offset) = file[search_from..].find('/') {
            let index = search_from + offset;
            let dir = file[..index].to_string();
            if !dirs.contains(&dir) {
                dirs.push(dir);
            }
            search_from = index + 1;
        }
    }
    let mut by_depth: Vec<Vec<FileIndexEntry>> = Vec::new();
    let mut add = |path: &str, is_dir: bool| {
        let depth = path_depth(path);
        if by_depth.len() <= depth {
            by_depth.resize_with(depth + 1, Vec::new);
        }
        by_depth[depth].push(FileIndexEntry { path: path.to_string(), is_dir });
    };
    for dir in &dirs {
        add(dir, true);
    }
    for file in files {
        if !file.is_empty() {
            add(file, false);
        }
    }
    by_depth
        .into_iter()
        .flat_map(|mut entries| {
            entries.sort_by(|a, b| a.path.cmp(&b.path));
            entries
        })
        .collect()
}

fn is_subsequence(needle: &str, haystack: &str) -> bool {
    if needle.is_empty() {
        return true;
    }
    let mut needle_chars = needle.chars();
    let mut wanted = needle_chars.next();
    for character in haystack.chars() {
        if Some(character) == wanted {
            wanted = needle_chars.next();
            if wanted.is_none() {
                return true;
            }
        }
    }
    wanted.is_none()
}

/// The TUI `scoreEntry` ladder (exact 100 / prefix 80 / substring 50 / path
/// substring 30, directories +10) plus a subsequence fallback of 10.
pub fn score_entry(entry: &FileIndexEntry, lower_query: &str) -> i32 {
    let lower_path = entry.path.to_lowercase();
    let mut score = 0;
    if lower_query.contains('/') {
        if lower_path == lower_query { score = 100; }
        else if lower_path.starts_with(lower_query) { score = 80; }
        else if lower_path.contains(lower_query) { score = 50; }
        else if is_subsequence(lower_query, &lower_path) { score = 10; }
    } else {
        let lower_name = match lower_path.rfind('/') {
            Some(index) => &lower_path[index + 1..],
            None => lower_path.as_str(),
        };
        if lower_name == lower_query { score = 100; }
        else if lower_name.starts_with(lower_query) { score = 80; }
        else if lower_name.contains(lower_query) { score = 50; }
        else if lower_path.contains(lower_query) { score = 30; }
        else if is_subsequence(lower_query, &lower_path) { score = 10; }
    }
    if entry.is_dir && score > 0 { score += 10; }
    score
}

pub const AT_RESULT_LIMIT: usize = 20;

/// `filterFileEntries`: best matches in index order (shallow then alphabetical),
/// grouped by descending score.
pub fn filter_file_entries(entries: &[FileIndexEntry], query: &str, limit: usize) -> Vec<FileIndexEntry> {
    let lower_query = query.to_lowercase();
    if lower_query.is_empty() {
        return entries.iter().take(limit).cloned().collect();
    }
    let mut by_score: Vec<(i32, Vec<FileIndexEntry>)> = Vec::new();
    for entry in entries {
        let score = score_entry(entry, &lower_query);
        if score == 0 { continue; }
        match by_score.iter_mut().find(|(existing, _)| *existing == score) {
            Some((_, found)) => {
                if found.len() < limit { found.push(entry.clone()); }
            }
            None => by_score.push((score, vec![entry.clone()])),
        }
    }
    by_score.sort_by(|a, b| b.0.cmp(&a.0));
    by_score.into_iter().flat_map(|(_, found)| found).take(limit).collect()
}

/// `filterPathEntries`: folders first, better name match, then alphabetical.
pub fn filter_path_entries(
    entries: &[FileIndexEntry],
    display_base: &str,
    segment: &str,
) -> Vec<FileIndexEntry> {
    let lower_query = segment.to_lowercase();
    let mut scored: Vec<(FileIndexEntry, i32)> = entries
        .iter()
        .filter_map(|entry| {
            let relative = entry.path.get(display_base.len()..).unwrap_or("");
            let score = score_entry(&FileIndexEntry { path: relative.to_string(), is_dir: false }, &lower_query);
            (score > 0).then_some((entry.clone(), score))
        })
        .collect();
    scored.sort_by(|(left_entry, left_score), (right_entry, right_score)| {
        right_entry
            .is_dir
            .cmp(&left_entry.is_dir)
            .then_with(|| right_score.cmp(left_score))
            .then_with(|| left_entry.path.cmp(&right_entry.path))
    });
    scored.into_iter().map(|(entry, _)| entry).collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AtInsertion {
    pub text: String,
    pub cursor_offset: usize,
}

/// `pathText`: quote whitespace and a root-level slash command; prefix a
/// leading `!` so it does not read as a shell command.
fn path_text(path: &str, force_quotes: bool) -> String {
    let text = if path.starts_with('!') { format!("./{path}") } else { path.to_string() };
    let root_level = text.len() > 1 && text.starts_with('/') && !text[1..].contains('/');
    if force_quotes || text.chars().any(char::is_whitespace) || root_level {
        format!("\"{text}\"")
    } else {
        text
    }
}

/// `buildAtInsertText`: files close with a space; directories keep the menu
/// open (no trailing space, caret inside a closing quote).
pub fn build_at_insert_text(entry_path: &str, is_dir: bool, force_quotes: bool) -> AtInsertion {
    let path = if is_dir { format!("{entry_path}/") } else { entry_path.to_string() };
    let text = path_text(&path, force_quotes);
    if is_dir {
        let cursor_offset = if text.ends_with('"') { text.chars().count() - 1 } else { text.chars().count() };
        AtInsertion { text, cursor_offset }
    } else {
        AtInsertion { text: format!("{text} "), cursor_offset: text.chars().count() + 1 }
    }
}

/// `buildAtMentionText`: a closed mention, directories included.
pub fn build_at_mention_text(entry_path: &str, is_dir: bool) -> String {
    let path = if is_dir { format!("{entry_path}/") } else { entry_path.to_string() };
    format!("{} ", path_text(&path, false))
}

/// `buildFileLineMentionText`: one logical line or an inclusive range.
pub fn build_file_line_mention_text(entry_path: &str, start_line: i64, end_line: i64) -> String {
    let first_line = 1i64.max(start_line.min(end_line));
    let last_line = 1i64.max(start_line.max(end_line));
    let suffix = if first_line == last_line { format!(":{first_line}") } else { format!(":{first_line}-{last_line}") };
    format!("{}{suffix} ", path_text(entry_path, false))
}

/// `buildAtMentionsText`.
pub fn build_at_mentions_text(entries: &[FileIndexEntry]) -> String {
    entries.iter().map(|entry| build_at_mention_text(&entry.path, entry.is_dir)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(path: &str, is_dir: bool) -> FileIndexEntry {
        FileIndexEntry { path: path.into(), is_dir }
    }

    fn files(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn at_query_requires_start_or_whitespace() {
        assert_eq!(extract_at_query("@src"), Some(AtQueryMatch { start: 0, query: "src".into(), quoted: false, folder: None }));
        assert_eq!(extract_at_query("hi @src/a").unwrap().query, "src/a");
        assert_eq!(extract_at_query("foo@bar"), None);
        assert_eq!(extract_at_query("hi @"), Some(AtQueryMatch { start: 3, query: "".into(), quoted: false, folder: None }));
        assert_eq!(extract_at_query("hi"), None);
    }

    #[test]
    fn quoted_at_query_runs_to_the_cursor() {
        assert_eq!(
            extract_at_query("hi @\"my dir/fi"),
            Some(AtQueryMatch { start: 3, query: "my dir/fi".into(), quoted: true, folder: None })
        );
        assert_eq!(extract_at_query("@\"open"), Some(AtQueryMatch { start: 0, query: "open".into(), quoted: true, folder: None }));
        assert_eq!(extract_at_query("@\"a\"b"), None);
    }

    #[test]
    fn next_query_keeps_a_folder_token() {
        let previous = AtQueryMatch {
            start: 0,
            query: "src".into(),
            quoted: false,
            folder: Some(AtFolderContext { before: "see ".into(), inserted: "src/".into() }),
        };
        let next = next_at_query(Some(&previous), "see src/ma", 10).unwrap();
        assert_eq!(next.start, 4);
        assert_eq!(next.query, "ma");
        assert!(next.folder.is_some());
        // Changing the text before the folder falls back to @ detection.
        assert_eq!(next_at_query(Some(&previous), "see x/src/ma", 12), None);
    }

    #[test]
    fn next_query_handles_quoted_folders() {
        let previous = AtQueryMatch {
            start: 0,
            query: String::new(),
            quoted: true,
            folder: Some(AtFolderContext { before: "x ".into(), inserted: "\"my dir/".into() }),
        };
        let next = next_at_query(Some(&previous), "x \"my dir/fi", 11).unwrap();
        assert_eq!(next.query, "fi");
        assert!(next.quoted);
    }

    #[test]
    fn build_entries_derives_directories_shallow_first() {
        let entries = build_entries_from_files(&files(&["src/a.ts", "src/lib/b.ts", "README.md"]));
        let paths: Vec<(&str, bool)> = entries.iter().map(|entry| (entry.path.as_str(), entry.is_dir)).collect();
        assert_eq!(paths, vec![
            ("README.md", false),
            ("src", true),
            ("src/a.ts", false),
            ("src/lib", true),
            ("src/lib/b.ts", false),
        ]);
    }

    #[test]
    fn narrowing_requires_the_same_directory() {
        let last = (
            "src/".to_string(),
            PathListingResponse {
                entries: Some(vec![entry("src/main.rs", false), entry("src/lib", true)]),
                truncated: None,
            },
        );
        let narrowed = narrow_path_listing("src/ma", Some(&last));
        assert_eq!(narrowed, vec![entry("src/main.rs", false)]);
        assert!(narrow_path_listing("lib/ma", Some(&last)).is_empty());
        assert!(narrow_path_listing("src/ma", None).is_empty());
        assert!(narrow_path_listing("src", Some(&last)).is_empty());
    }

    #[test]
    fn scores_follow_the_tui_ladder() {
        assert_eq!(score_entry(&entry("src/a.rs", false), "a.rs"), 100);
        assert_eq!(score_entry(&entry("src/abc.rs", false), "ab"), 80);
        assert_eq!(score_entry(&entry("src/xabc.rs", false), "ab"), 50);
        assert_eq!(score_entry(&entry("src/xabc.rs", false), "src/x"), 80);
        assert_eq!(score_entry(&entry("src/xabc.rs", false), "xabc"), 80);
        assert_eq!(score_entry(&entry("abc", true), "ab"), 90);
    }

    #[test]
    fn subsequence_fallback_finds_fuzzy_paths() {
        assert!(is_subsequence("chinp", "components/chatinput.tsx"));
        assert!(score_entry(&entry("components/ChatInput.tsx", false), "chinp") >= 10);
    }

    #[test]
    fn filtering_orders_by_score_and_keeps_index_order_within() {
        let entries = vec![
            entry("src/a.rs", false),
            entry("src/abc.rs", false),
            entry("a.rs", false),
            entry("other.rs", false),
        ];
        let found = filter_file_entries(&entries, "a.rs", AT_RESULT_LIMIT);
        assert_eq!(found[0].path, "src/a.rs");
        assert_eq!(found[1].path, "a.rs");
        assert!(!found.iter().any(|entry| entry.path == "other.rs"));
    }

    #[test]
    fn empty_query_shows_the_first_limit_entries() {
        let entries: Vec<FileIndexEntry> = (0..30).map(|index| entry(&format!("{index}"), false)).collect();
        assert_eq!(filter_file_entries(&entries, "", 5).len(), 5);
    }

    #[test]
    fn path_filter_puts_directories_first() {
        let entries = vec![entry("src/ab", false), entry("src/abc", true), entry("src/ax", false)];
        let found = filter_path_entries(&entries, "src/", "a");
        assert_eq!(found[0].path, "src/abc");
        assert_eq!(found.len(), 3);
    }

    #[test]
    fn insertion_texts_quote_and_close_like_the_tui() {
        let file = build_at_insert_text("src/a.ts", false, false);
        assert_eq!(file, AtInsertion { text: "src/a.ts ".into(), cursor_offset: 9 });
        let dir = build_at_insert_text("src", true, false);
        assert_eq!(dir, AtInsertion { text: "src/".into(), cursor_offset: 4 });
        let quoted_dir = build_at_insert_text("my dir", true, false);
        assert_eq!(quoted_dir.text, "\"my dir/\"");
        assert_eq!(quoted_dir.cursor_offset, 8);
        assert_eq!(build_at_insert_text("!date", false, false).text, "./!date ");
        assert_eq!(build_at_insert_text("/export", false, false).text, "\"/export\" ");
    }

    #[test]
    fn mention_texts_include_directories_and_line_ranges() {
        assert_eq!(build_at_mention_text("src/main.rs", false), "src/main.rs ");
        assert_eq!(build_at_mention_text("src", true), "src/ ");
        assert_eq!(build_file_line_mention_text("a.ts", 5, 5), "a.ts:5 ");
        assert_eq!(build_file_line_mention_text("a.ts", 10, 5), "a.ts:5-10 ");
        assert_eq!(build_file_line_mention_text("a.ts", 0, 0), "a.ts:1 ");
        assert_eq!(
            build_at_mentions_text(&[entry("a", false), entry("b", true)]),
            "a b/ "
        );
    }
}
