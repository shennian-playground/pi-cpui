//! Translated from pi-web lib/compaction-summary.ts.
//!
//! A compaction summary may end with `<read-files>` / `<modified-files>`
//! metadata sections. They are stripped from the body and their trimmed,
//! non-empty lines collected per section.

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct ParsedCompactionSummary {
    pub body: String,
    pub read_files: Vec<String>,
    pub modified_files: Vec<String>,
}

fn section_tag(text: &str, position: usize) -> Option<&'static str> {
    if text[position..].starts_with("<read-files>") {
        Some("read-files")
    } else if text[position..].starts_with("<modified-files>") {
        Some("modified-files")
    } else {
        None
    }
}

fn skip_spaces_tabs(text: &str, mut position: usize) -> usize {
    let bytes = text.as_bytes();
    while position < bytes.len() && (bytes[position] == b' ' || bytes[position] == b'\t') {
        position += 1;
    }
    position
}

fn skip_newline(text: &str, position: usize) -> usize {
    if text[position..].starts_with("\r\n") {
        position + 2
    } else if text[position..].starts_with('\n') {
        position + 1
    } else {
        position
    }
}

/// Parse one `<tag>…</tag>` section at `position`; returns (tag, content, next).
fn parse_section(text: &str, position: usize) -> Option<(&'static str, String, usize)> {
    let tag_start = skip_spaces_tabs(text, position);
    let tag = section_tag(text, tag_start)?;
    let mut cursor = tag_start + format!("<{tag}>").len();
    cursor = skip_spaces_tabs(text, cursor);
    let after_newline = skip_newline(text, cursor);
    if after_newline == cursor {
        return None;
    }
    let content_start = after_newline;
    let close = format!("</{tag}>");
    let close_at = text[content_start..].find(&close)? + content_start;
    let content = text[content_start..close_at].trim_end().to_string();
    let mut next = skip_spaces_tabs(text, close_at + close.len());
    next = skip_newline(text, next);
    Some((tag, content, next))
}

/// Parse the complete trailing metadata block at `position`: one or more
/// sections followed only by whitespace.
fn parse_trailing_sections(text: &str, position: usize) -> Option<Vec<(&'static str, String)>> {
    let mut cursor = position;
    let mut sections = Vec::new();
    loop {
        while cursor < text.len() && text[cursor..].chars().next().map(char::is_whitespace).unwrap_or(false) {
            cursor += text[cursor..].chars().next().unwrap().len_utf8();
        }
        let Some((tag, content, next)) = parse_section(text, cursor) else { break };
        sections.push((tag, content));
        cursor = next;
    }
    if sections.is_empty() || !text[cursor..].chars().all(char::is_whitespace) {
        return None;
    }
    Some(sections)
}

/// The start of the line holding `tag_position` when only spaces/tabs precede
/// the tag, and that line is preceded by a run of at least two newlines.
fn metadata_start(text: &str, tag_position: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut indent_start = tag_position;
    while indent_start > 0 && (bytes[indent_start - 1] == b' ' || bytes[indent_start - 1] == b'\t') {
        indent_start -= 1;
    }
    // The indent must begin a line: either the start of text or after a newline.
    let mut cursor = indent_start;
    let mut newlines = 0;
    while cursor > 0 && bytes[cursor - 1] == b'\n' {
        newlines += 1;
        cursor -= 1;
        if cursor > 0 && bytes[cursor - 1] == b'\r' {
            cursor -= 1;
        }
    }
    if newlines < 2 {
        return None;
    }
    Some(indent_start)
}

/// `parseCompactionSummary`.
pub fn parse_compaction_summary(summary: &str) -> ParsedCompactionSummary {
    let mut metadata_sections: Option<Vec<(&'static str, String)>> = None;
    let mut body_end = summary.len();

    let mut search_from = 0usize;
    while let Some(offset) = summary[search_from..].find('<') {
        let tag_position = search_from + offset;
        if let Some(indent_start) = metadata_start(summary, tag_position) {
            if let Some(sections) = parse_trailing_sections(summary, indent_start) {
                body_end = indent_start;
                metadata_sections = Some(sections);
                break;
            }
        }
        search_from = tag_position + 1;
        if search_from >= summary.len() {
            break;
        }
    }

    let mut read_files = Vec::new();
    let mut modified_files = Vec::new();
    for (tag, content) in metadata_sections.unwrap_or_default() {
        let files: Vec<String> = content
            .split('\n')
            .map(|line| line.strip_suffix('\r').unwrap_or(line).trim().to_string())
            .filter(|line| !line.is_empty())
            .collect();
        if tag == "read-files" {
            read_files.extend(files);
        } else {
            modified_files.extend(files);
        }
    }

    ParsedCompactionSummary {
        body: summary[..body_end].trim().to_string(),
        read_files,
        modified_files,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_a_summary_without_metadata() {
        let parsed = parse_compaction_summary("  Just a summary.\n");
        assert_eq!(parsed, ParsedCompactionSummary {
            body: "Just a summary.".into(),
            read_files: vec![],
            modified_files: vec![],
        });
    }

    #[test]
    fn strips_trailing_sections_and_collects_files() {
        let summary = "Body text.\n\n<read-files>\n src/a.rs \n\nsrc/b.rs\n</read-files>\n\n<modified-files>\nsrc/c.rs\r\n</modified-files>";
        let parsed = parse_compaction_summary(summary);
        assert_eq!(parsed.body, "Body text.");
        assert_eq!(parsed.read_files, vec!["src/a.rs", "src/b.rs"]);
        assert_eq!(parsed.modified_files, vec!["src/c.rs"]);
    }

    #[test]
    fn requires_a_blank_line_before_the_block() {
        let summary = "Body\n<read-files>\na\n</read-files>";
        let parsed = parse_compaction_summary(summary);
        assert_eq!(parsed.body, "Body\n<read-files>\na\n</read-files>");
        assert!(parsed.read_files.is_empty());
    }

    #[test]
    fn indented_sections_are_recognised() {
        let summary = "Body\n\n  <read-files>\n  a\n  </read-files>\n";
        let parsed = parse_compaction_summary(summary);
        assert_eq!(parsed.body, "Body");
        assert_eq!(parsed.read_files, vec!["a"]);
    }

    #[test]
    fn sections_in_any_order_and_repeated_are_all_read() {
        let summary = "B\n\n<modified-files>\nm1\n</modified-files>\n<read-files>\nr1\n</read-files>\n<read-files>\nr2\n</read-files>";
        let parsed = parse_compaction_summary(summary);
        assert_eq!(parsed.body, "B");
        assert_eq!(parsed.read_files, vec!["r1", "r2"]);
        assert_eq!(parsed.modified_files, vec!["m1"]);
    }

    #[test]
    fn unclosed_or_trailing_text_keeps_the_summary_whole() {
        let unclosed = "Body\n\n<read-files>\na";
        let parsed = parse_compaction_summary(unclosed);
        assert_eq!(parsed.body, unclosed);
        assert!(parsed.read_files.is_empty());

        let trailing = "Body\n\n<read-files>\na\n</read-files>\ntail";
        let parsed = parse_compaction_summary(trailing);
        assert_eq!(parsed.body, trailing);
    }

    #[test]
    fn a_lone_section_needs_the_newline_after_the_open_tag() {
        let summary = "Body\n\n<read-files>a\n</read-files>";
        let parsed = parse_compaction_summary(summary);
        assert_eq!(parsed.body, summary);
        assert!(parsed.read_files.is_empty());
    }

    #[test]
    fn blank_lines_inside_a_section_are_dropped() {
        let summary = "B\n\n<read-files>\n\n a \n \n b \n\n</read-files>\n";
        let parsed = parse_compaction_summary(summary);
        assert_eq!(parsed.read_files, vec!["a", "b"]);
        assert_eq!(parsed.body, "B");
    }

    #[test]
    fn metadata_block_may_end_with_a_newline() {
        let summary = "B\n\n<read-files>\na\n</read-files>\n";
        let parsed = parse_compaction_summary(summary);
        assert_eq!(parsed.body, "B");
        assert_eq!(parsed.read_files, vec!["a"]);
    }
}
