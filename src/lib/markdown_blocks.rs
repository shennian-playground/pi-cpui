//! Translated from pi-web lib/markdown-blocks.ts.
//!
//! Splits streaming Markdown before top-level blocks that cannot belong to the
//! block above, and recognizes a block that is one fenced code block.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fence {
    pub marker: char,
    pub size: usize,
    /// Prefix columns (a list item's marker run) before the fence.
    pub indent: usize,
}

/// `FENCE = /^ {0,3}(`{3,}(?!.*`)|~{3,})/`.
fn fence_at(line: &str) -> Option<(char, usize, usize)> {
    let chars: Vec<char> = line.chars().collect();
    let mut spaces = 0usize;
    while spaces < chars.len() && chars[spaces] == ' ' && spaces < 3 {
        spaces += 1;
    }
    let marker = *chars.get(spaces)?;
    if marker != '`' && marker != '~' {
        return None;
    }
    let size = chars[spaces..].iter().take_while(|character| **character == marker).count();
    if size < 3 {
        return None;
    }
    if marker == '`' && chars[spaces + size..].contains(&'`') {
        return None;
    }
    Some((marker, size, spaces))
}

fn is_list_item(line: &str) -> bool {
    let chars: Vec<char> = line.chars().collect();
    let mut index = 0usize;
    match chars.first() {
        Some('*') | Some('+') | Some('-') => index = 1,
        Some(character) if character.is_ascii_digit() => {
            while index < chars.len() && chars[index].is_ascii_digit() && index < 9 {
                index += 1;
            }
            if !matches!(chars.get(index), Some('.') | Some(')')) {
                return false;
            }
            index += 1;
        }
        _ => return false,
    }
    matches!(chars.get(index), Some(' ') | Some('\t') | None)
}

/// `LIST_ITEM_FENCE`: one or more list markers each followed by 1–4 spaces,
/// then a fence.
fn list_item_fence(line: &str) -> Option<(usize, char, usize)> {
    let chars: Vec<char> = line.chars().collect();
    let mut cursor = 0usize;
    loop {
        let start = cursor;
        let mut spaces = 0usize;
        while cursor < chars.len() && chars[cursor] == ' ' && spaces < 3 {
            cursor += 1;
            spaces += 1;
        }
        let Some(marker) = chars.get(cursor).copied() else {
            return None;
        };
        let is_bullet = matches!(marker, '-' | '+' | '*');
        let mut digits = 0usize;
        if !is_bullet {
            if !marker.is_ascii_digit() {
                break;
            }
            while cursor < chars.len() && chars[cursor].is_ascii_digit() && digits < 9 {
                cursor += 1;
                digits += 1;
            }
            if !matches!(chars.get(cursor), Some('.') | Some(')')) {
                break;
            }
            cursor += 1;
        } else {
            cursor += 1;
        }
        let spacing_start = cursor;
        while cursor < chars.len() && chars[cursor] == ' ' && cursor - spacing_start < 4 {
            cursor += 1;
        }
        if cursor == spacing_start {
            // Not a list marker: backtrack to the start of this attempt.
            cursor = start;
            break;
        }
        // Look for a fence right here; else another marker may follow.
        let rest: String = chars[cursor..].iter().collect();
        if let Some((marker, size, spaces)) = fence_at(&rest) {
            let _ = spaces;
            return Some((cursor, marker, size));
        }
        if cursor >= chars.len() {
            break;
        }
    }
    None
}

fn is_blank_or_spaces(line: &str) -> bool {
    line.chars().all(|character| character == ' ' || character == '\t' || character == '\r')
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FenceState {
    marker: char,
    size: usize,
    indent: usize,
}

fn advance_fence(state: Option<FenceState>, line: &str) -> Option<FenceState> {
    let blank = line.trim().is_empty();
    let mut state = state;
    if let Some(current) = state {
        let tabbed = line.trim_start_matches(' ').starts_with('\t');
        let first_non_space = line.chars().position(|character| character != ' ').unwrap_or(line.len());
        if !blank && !tabbed && first_non_space < current.indent {
            state = None;
        }
    }
    let list_fence = if state.is_none() { list_item_fence(line) } else { None };
    let fence_line_start = match (list_fence, state) {
        (Some((prefix, _, _)), _) => prefix,
        (None, Some(current)) => current.indent,
        _ => 0,
    };
    let fence_line: String = line.chars().skip(fence_line_start).collect();
    if let Some((marker, size, _)) = fence_at(&fence_line) {
        match state {
            None => {
                return Some(FenceState {
                    marker,
                    size,
                    indent: list_fence.map(|(prefix, _, _)| prefix).unwrap_or(0),
                })
            }
            Some(current) => {
                let trimmed = fence_line.trim_start_matches(' ');
                let after: String = trimmed.chars().skip(size).collect();
                if marker == current.marker && size >= current.size && is_blank_or_spaces(&after) {
                    return None;
                }
                return Some(current);
            }
        }
    }
    state
}

fn strip_inline_code(line: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = line.chars().collect();
    let mut index = 0usize;
    while index < chars.len() {
        if chars[index] == '`' {
            let mut cursor = index + 1;
            while cursor < chars.len() && chars[cursor] != '`' {
                cursor += 1;
            }
            if cursor < chars.len() {
                out.push_str(&" ".repeat(cursor - index + 1));
                index = cursor + 1;
                continue;
            }
        }
        out.push(chars[index]);
        index += 1;
    }
    out
}

fn prose_has_html_tag(line: &str) -> bool {
    let prose = strip_inline_code(line);
    let chars: Vec<char> = prose.chars().collect();
    chars.windows(2).any(|pair| pair[0] == '<' && (pair[1].is_ascii_alphabetic() || matches!(pair[1], '!' | '/' | '?')))
}

fn is_definition(line: &str) -> bool {
    let trimmed = line.trim_start_matches(' ');
    line.chars().count() - trimmed.chars().count() <= 3
        && trimmed.starts_with('[')
        && trimmed.contains("]:")
}

/// `splitMarkdownBlocks`.
pub fn split_markdown_blocks(markdown: &str) -> Vec<String> {
    let lines: Vec<&str> = markdown.split('\n').collect();
    let mut blocks: Vec<String> = Vec::new();
    let mut current: Vec<&str> = Vec::new();
    let mut fence: Option<FenceState> = None;
    let mut in_math = false;
    let mut raw_html = false;
    let mut after_blank = false;
    for line in &lines {
        let blank = line.trim().is_empty();
        let split_here = after_blank
            && !blank
            && fence.is_none()
            && !in_math
            && !raw_html
            && !current.is_empty()
            && !line.starts_with([' ', '\t'])
            && !is_list_item(line);
        if split_here {
            blocks.push(format!("{}\n", current.join("\n")));
            current.clear();
        }
        current.push(line);
        let was_fenced = fence.is_some();
        fence = advance_fence(fence, line);
        let is_fence_line = was_fenced || fence.is_some();
        if !is_fence_line && fence.is_none() {
            if is_definition(line) {
                return vec![markdown.to_string()];
            }
            let prose = strip_inline_code(line);
            if prose_has_html_tag(&prose) {
                raw_html = true;
            }
            if prose.matches("$$").count() % 2 == 1 {
                in_math = !in_math;
            }
        }
        after_blank = blank;
    }
    blocks.push(current.join("\n"));
    blocks
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FenceBlock {
    pub lang: String,
    pub code: String,
    pub closed: bool,
}

/// `FENCE_OPEN = /^(`{3,}|~{3,})[ \t]*([^`\s]*)[^`]*$/`.
fn fence_open(line: &str) -> Option<(char, usize, String)> {
    let chars: Vec<char> = line.chars().collect();
    let marker = *chars.first()?;
    if marker != '`' && marker != '~' {
        return None;
    }
    let size = chars.iter().take_while(|character| **character == marker).count();
    if size < 3 {
        return None;
    }
    let rest: String = chars[size..].iter().collect();
    let rest = rest.trim_start_matches([' ', '\t']);
    if rest.contains('`') {
        return None;
    }
    let info: String = rest.chars().take_while(|character| !character.is_whitespace()).collect();
    // `[^`]*$` allows trailing text, but an info string with a backtick was
    // already refused above.
    Some((marker, size, info))
}

/// `parseFenceBlock`: a block that is one fenced code block and nothing else.
pub fn parse_fence_block(block: &str) -> Option<FenceBlock> {
    if block.contains('\r') {
        return None;
    }
    let lines: Vec<&str> = block.split('\n').collect();
    let open = fence_open(lines.first()?)?;
    if open.2.contains(['\\', '&']) {
        return None;
    }
    let mut close: Option<usize> = None;
    for (index, line) in lines.iter().enumerate().skip(1) {
        if let Some((marker, size, _)) = fence_open(line) {
            let after: String = line.chars().skip(size).collect();
            if marker == open.0 && size >= open.1 && is_blank_or_spaces(&after) {
                close = Some(index);
                break;
            }
        }
    }
    if let Some(close) = close {
        if lines[close + 1..].iter().any(|line| !line.trim().is_empty()) {
            return None;
        }
    }
    let lang = open.2.to_lowercase();
    if lang == "math" {
        return None;
    }
    let closed = close.is_some();
    let end = match close {
        Some(close) => close,
        None if lines.len() > 1 && lines.last() == Some(&"") => lines.len() - 1,
        None => lines.len(),
    };
    Some(FenceBlock { lang, code: lines[1..end].join("\n"), closed })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_at_top_level_blocks_and_joins_back() {
        let markdown = "para one\n\npara two";
        let blocks = split_markdown_blocks(markdown);
        assert_eq!(blocks, vec!["para one\n\n", "para two"]);
        assert_eq!(blocks.concat(), markdown);
    }

    #[test]
    fn fences_keep_their_contents_together() {
        let markdown = "```rust\ncode\n\nstill code\n```\n\nafter";
        let blocks = split_markdown_blocks(markdown);
        assert_eq!(blocks.len(), 2);
        assert!(blocks[0].contains("still code"));
    }

    #[test]
    fn definitions_keep_the_message_whole() {
        let markdown = "[guide]: https://x\n\ntext";
        assert_eq!(split_markdown_blocks(markdown), vec![markdown]);
        let footnote = "[^1]: note\n\ntext";
        assert_eq!(split_markdown_blocks(footnote), vec![footnote]);
    }

    #[test]
    fn raw_html_blocks_splitting() {
        let markdown = "<details>\n\ninside\n\n</details>\n\nafter";
        assert_eq!(split_markdown_blocks(markdown), vec![markdown]);
        // A tag in inline code does not count.
        let markdown = "use `<b>` here\n\nnext";
        assert_eq!(split_markdown_blocks(markdown).len(), 2);
    }

    #[test]
    fn math_blocks_stay_together() {
        let markdown = "$$\nx\n\ny\n$$\n\nafter";
        assert_eq!(split_markdown_blocks(markdown).len(), 2);
        assert!(split_markdown_blocks(markdown)[0].contains("$$"));
    }

    #[test]
    fn list_items_do_not_start_a_new_block() {
        let markdown = "- one\n\n- two";
        assert_eq!(split_markdown_blocks(markdown), vec![markdown]);
    }

    #[test]
    fn a_fence_inside_a_list_item_is_tracked() {
        let markdown = "- item\n  ```\n  code\n\n  still\n  ```\n\nafter";
        let blocks = split_markdown_blocks(markdown);
        assert_eq!(blocks.len(), 2);
        assert!(blocks[0].contains("still"));
    }

    #[test]
    fn parses_a_fenced_code_block() {
        let fence = parse_fence_block("```rust\nfn main() {}\n```").unwrap();
        assert_eq!(fence, FenceBlock { lang: "rust".into(), code: "fn main() {}".into(), closed: true });
        let open = parse_fence_block("```js\nline").unwrap();
        assert!(!open.closed);
        assert_eq!(open.code, "line");
    }

    #[test]
    fn refused_fence_blocks() {
        assert_eq!(parse_fence_block("```math\nx\n```"), None);
        assert_eq!(parse_fence_block("```rust\nx\n```\ntrailing"), None);
        assert_eq!(parse_fence_block("  ```rust\nx\n```"), None);
        assert_eq!(parse_fence_block("```a\\b\nx\n```"), None);
        assert_eq!(parse_fence_block("```\r\nx\r\n```"), None);
        assert_eq!(parse_fence_block("plain"), None);
    }

    #[test]
    fn a_blank_last_line_belongs_to_a_closed_fence() {
        let fence = parse_fence_block("```\na\n\n```").unwrap();
        assert_eq!(fence.code, "a\n");
        assert!(fence.closed);
    }
}
