//! Translated from pi-web lib/markdown.ts (link/transform core).
//!
//! URL filters, external-link detection, fragment-jump decisions and the
//! display-math normaliser. KaTeX loading is bundler work:
//!
//! TODO(untranslated): loadKatex — dynamic `import()` of the KaTeX chunk.
//! TODO(untranslated): jumpToMarkdownFragment — `closest`, `querySelector` and
//! `scrollIntoView` are DOM APIs; `markdown_fragment_jump` is the decision.
//!
//! `normalize_display_math` below is the whole `$$`/fence/raw-HTML pass
//! over a Markdown document, line scanner included.

pub const MATH_CLASSES: [&str; 3] = ["language-math", "math-display", "math-inline"];
pub const BARE_FILE_LINE_PROTECTED: &str = "file:bare-file-line:";

/// Desktop-app link schemes that may open a note, file or meeting.
pub const APP_LINK_SCHEMES: [&str; 14] = [
    "obsidian", "logseq", "notion",
    "vscode", "vscode-insiders", "cursor", "zed", "jetbrains",
    "zoommtg", "zoomus", "msteams", "slack", "file", "mailto",
];

fn scheme_of(value: &str) -> Option<&str> {
    let colon = value.find(':')?;
    let scheme = &value[..colon];
    if scheme.is_empty()
        || !scheme.as_bytes()[0].is_ascii_alphabetic()
        || !scheme.chars().all(|character| character.is_ascii_alphanumeric() || matches!(character, '+' | '-' | '.'))
    {
        return None;
    }
    Some(scheme)
}

fn is_app_link(value: &str) -> bool {
    scheme_of(value)
        .map(|scheme| APP_LINK_SCHEMES.iter().any(|allowed| scheme.eq_ignore_ascii_case(allowed) && *allowed != "file" && *allowed != "mailto"))
        .unwrap_or(false)
}

fn default_url_transform(value: &str) -> Option<String> {
    let Some(scheme) = scheme_of(value) else {
        return Some(value.to_string());
    };
    let lower = scheme.to_lowercase();
    if matches!(lower.as_str(), "http" | "https" | "mailto" | "tel" | "irc" | "ircs" | "xmpp") {
        Some(value.to_string())
    } else {
        None
    }
}

/// `markdownAppUrlTransform`: app schemes pass; an image `file:` source passes;
/// otherwise react-markdown's own filter, with a refused URL left absent.
pub fn markdown_app_url_transform(value: &str, key: Option<&str>) -> Option<String> {
    if is_app_link(value) {
        return Some(value.to_string());
    }
    if key == Some("src") && value.to_lowercase().starts_with("file:") {
        return Some(value.to_string());
    }
    if !value.is_empty() && matches!(default_url_transform(value), None) {
        None
    } else {
        default_url_transform(value)
    }
}

/// `BARE_FILE_LINE_HREF = /^[^\s/:?#]+\.[a-zA-Z0-9]+:\d+(?:[:-]\d+)?(?:[?#]|$)/`.
pub fn is_bare_file_line_href(value: &str) -> bool {
    let Some(colon) = value.find(':') else { return false };
    let name = &value[..colon];
    if name.is_empty() || name.chars().any(|character| matches!(character, ' ' | '/' | '?' | '#')) {
        return false;
    }
    let Some(dot) = name.rfind('.') else { return false };
    if dot == 0 || dot + 1 == name.len() || !name[dot + 1..].chars().all(|character| character.is_ascii_alphanumeric()) {
        return false;
    }
    let mut rest = &value[colon + 1..];
    let digits = rest.chars().take_while(char::is_ascii_digit).count();
    if digits == 0 {
        return false;
    }
    rest = &rest[digits..];
    if let Some(after) = rest.strip_prefix(':').or_else(|| rest.strip_prefix('-')) {
        let more = after.chars().take_while(char::is_ascii_digit).count();
        if more == 0 {
            return false;
        }
        rest = &after[more..];
    }
    rest.is_empty() || rest.starts_with('?') || rest.starts_with('#')
}

/// `markdownUrlTransform`: `file:` and bare file-line links pass first.
pub fn markdown_url_transform(value: &str, key: Option<&str>) -> Option<String> {
    if value.to_lowercase().starts_with("file:") || is_bare_file_line_href(value) {
        Some(value.to_string())
    } else {
        markdown_app_url_transform(value, key)
    }
}

/// `isExternalMarkdownHref`: a scheme or a protocol-relative href.
pub fn is_external_markdown_href(href: Option<&str>) -> bool {
    let Some(href) = href else { return false };
    if href.starts_with("//") {
        return true;
    }
    scheme_of(href).is_some()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkdownFragmentClick {
    pub default_prevented: bool,
    pub button: i32,
    pub meta_key: bool,
    pub ctrl_key: bool,
    pub shift_key: bool,
    pub alt_key: bool,
    pub href: Option<String>,
}

/// `jumpToMarkdownFragment`'s decision: the fragment id to scroll to, if the
/// click is an unmodified primary click on a non-empty `#` link.
pub fn markdown_fragment_jump(event: &MarkdownFragmentClick) -> Option<String> {
    if event.default_prevented
        || event.button != 0
        || event.meta_key
        || event.ctrl_key
        || event.shift_key
        || event.alt_key
    {
        return None;
    }
    let href = event.href.as_deref()?;
    let fragment = href.strip_prefix('#')?;
    if fragment.is_empty() {
        return None;
    }
    Some(percent_decode_lenient(fragment))
}

// ---------------------------------------------------------------------------
// normalizeDisplayMath
// ---------------------------------------------------------------------------

/// The fence a code block opened: its marker, run size and the
/// column the run starts at (a list item's own line indents it).
#[derive(Clone, Debug, PartialEq, Eq)]
struct DisplayMathFence {
    marker: char,
    size: usize,
    indent: usize,
}

/// One `findDisplayMathClose` answer.
#[derive(Clone, Debug, PartialEq, Eq)]
struct DisplayMathClose {
    index: usize,
    content: String,
    glued: bool,
}

/// `markdown.split(/\r?\n/)`.
fn display_math_lines(markdown: &str) -> Vec<String> {
    markdown
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line).to_string())
        .collect()
}

/// `^ {0,3}`: the line's leading spaces, at most three; `None`
/// when a fourth follows.
fn up_to_three_spaces(line: &str) -> Option<usize> {
    let count = line.chars().take_while(|character| *character == ' ').take(4).count();
    if count <= 3 {
        Some(count)
    } else {
        None
    }
}

/// `^[ \t]{0,3}`: the same with tabs allowed.
fn up_to_three_blanks(line: &str) -> Option<usize> {
    let count = line
        .chars()
        .take_while(|character| *character == ' ' || *character == '\t')
        .take(4)
        .count();
    if count <= 3 {
        Some(count)
    } else {
        None
    }
}

/// `^ {0,3}(`{3,}(?!.*`)|~{3,})`: the fence marker, its run size
/// and the length of the whole match.
fn code_fence(line: &str) -> Option<(char, usize, usize)> {
    let indent = up_to_three_spaces(line)?;
    let rest = &line[indent..];
    let marker = rest.chars().next()?;
    if marker != '`' && marker != '~' {
        return None;
    }
    let size = rest.chars().take_while(|character| *character == marker).count();
    if size < 3 {
        return None;
    }
    if marker == '`' && rest[size..].contains('`') {
        return None;
    }
    Some((marker, size, indent + size))
}

/// `^( {0,3}(?:(?:[-+*]|\d{1,9}[.)]) {1,4})+)(`{3,}(?!.*`)|~{3,})`:
/// the list-marker prefix length, then the fence marker and size.
fn list_item_fence(line: &str) -> Option<(usize, char, usize)> {
    let chars: Vec<char> = line.chars().collect();
    let first_indent = chars
        .iter()
        .take_while(|character| **character == ' ')
        .take(4)
        .count();
    if first_indent > 3 {
        return None;
    }
    let mut cursor = first_indent;
    let mut items = 0usize;
    loop {
        let marker = *chars.get(cursor)?;
        let marker_len = match marker {
            '-' | '*' | '+' => 1,
            '0'..='9' => {
                let start = cursor;
                let mut end = cursor;
                while end < chars.len()
                    && chars[end].is_ascii_digit()
                    && end - start < 9
                {
                    end += 1;
                }
                match chars.get(end) {
                    Some('.' | ')') => end - start + 1,
                    _ => return None,
                }
            }
            _ => return None,
        };
        cursor += marker_len;
        // ` {1,4}` after the marker.
        let blanks = chars[cursor..]
            .iter()
            .take_while(|character| **character == ' ')
            .take(5)
            .count();
        if !(1..=4).contains(&blanks) {
            return None;
        }
        cursor += blanks;
        items += 1;
        match chars.get(cursor) {
            Some('-') | Some('*') | Some('+') | Some('0'..='9') => {}
            _ => break,
        }
    }
    let indent = cursor;
    let rest: String = chars[indent..].iter().collect();
    let (marker, size, _matched) = code_fence(&rest)?;
    Some((indent, marker, size))
}

/// `leavesListItem(line, indent)`: the line leaves the item the
/// fence sits in, ending the fence.
fn leaves_list_item(line: &str, indent: usize) -> bool {
    if line.trim().is_empty() {
        return false;
    }
    // `!/^ *\t/`: no run of spaces ending in a tab.
    let spaces = line.chars().take_while(|character| *character == ' ').count();
    if line.chars().nth(spaces) == Some('\t') {
        return false;
    }
    // `line.search(/[^ ]/) < indent`.
    line.chars()
        .position(|character| character != ' ')
        .map(|first| first < indent)
        .unwrap_or(false)
}

/// `(^|[^`])(`+)(?!`)[^\n]*?[^`\n]\2(?!`)` blanked: the code
/// span replaced by spaces, the character before it kept.
fn blank_inline_code_spans(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut out = String::with_capacity(line.len());
    let mut copied = 0usize;
    let mut index = 0usize;
    while index < chars.len() {
        // Group 1: start of line, or a non-backtick character.
        let before_len = if index == 0 { 0 } else { 1 };
        if index > 0 && chars[index - 1] == '`' {
            index += 1;
            continue;
        }
        let run_start = index + before_len;
        if run_start >= chars.len() {
            break;
        }
        let run_len = chars[run_start..]
            .iter()
            .take_while(|character| **character == '`')
            .count();
        if run_len == 0 {
            index += 1;
            continue;
        }
        // `(?!`)`: a longer run is a different marker.
        if chars.get(run_start + run_len) == Some(&'`') {
            index += 1;
            continue;
        }
        // `[ ^\n]*?[^`\n]` then `\2` then `(?!`)`: the
        // smallest content whose last character is plain.
        let content_start = run_start + run_len;
        let mut found: Option<usize> = None;
        let mut end = content_start + 1;
        while end + run_len <= chars.len() {
            if chars[content_start..end].contains(&'\n') {
                break;
            }
            if chars[end - 1] != '`' {
                let closing = &chars[end..end + run_len];
                if closing.iter().all(|character| *character == '`')
                    && chars.get(end + run_len) != Some(&'`')
                {
                    found = Some(end);
                    break;
                }
            }
            end += 1;
        }
        match found {
            Some(end) => {
                let span_len = end + run_len - index;
                out.extend(chars[copied..index].iter());
                if before_len == 1 {
                    out.push(chars[index]);
                }
                out.extend(std::iter::repeat(' ').take(span_len - before_len));
                copied = end + run_len;
                index = copied;
            }
            None => index += 1,
        }
    }
    out.extend(chars[copied..].iter());
    out
}

/// `updateInlineCodeMarker(line, initialMarkerSize)`: the backtick
/// run size that is open across the line, 0 when none.
fn update_inline_code_marker(line: &str, initial_marker_size: usize) -> usize {
    let chars: Vec<char> = line.chars().collect();
    let mut marker_size = initial_marker_size;
    let mut cursor = 0usize;
    while cursor < chars.len() {
        if chars[cursor] != '`' {
            cursor += 1;
            continue;
        }
        let mut end = cursor + 1;
        while end < chars.len() && chars[end] == '`' {
            end += 1;
        }
        let run_size = end - cursor;
        if marker_size == 0 {
            marker_size = run_size;
        } else if run_size == marker_size {
            marker_size = 0;
        }
        cursor = end;
    }
    marker_size
}

/// `/`((?:[^`\n]|\\`)*?[^\\`\n])`(?!`)/y` at the start of
/// `rest`: the span's content (with its escaped backticks) and
/// the whole match length.
fn escaped_inline_code_span(rest: &str) -> Option<(String, usize)> {
    let chars: Vec<char> = rest.chars().collect();
    if chars.first() != Some(&'`') {
        return None;
    }
    let mut cursor = 1usize;
    let mut last_plain: Option<usize> = None;
    while cursor < chars.len() {
        match chars[cursor] {
            '`' => break,
            '\\' if cursor + 1 < chars.len() && chars[cursor + 1] == '`' => cursor += 2,
            '\n' => return None,
            other => {
                if other != '\\' {
                    last_plain = Some(cursor);
                }
                cursor += 1;
            }
        }
    }
    let last = last_plain?;
    if chars.get(last + 1) != Some(&'`') {
        return None;
    }
    let close = last + 1;
    if chars.get(close + 1) == Some(&'`') {
        return None;
    }
    let content: String = chars[1..close].iter().collect();
    Some((content, close + 1))
}

/// `replaceNotPrecededBy(value, opener, notAfter, pattern, replace)`:
/// every `opener` whose preceding character is not in `notAfter`
/// starts a sticky `pattern` match, which `replace` answers;
/// the scan continues from the match's end.
fn replace_not_preceded_by(
    value: &str,
    opener: &str,
    not_after: &[char],
    pattern: impl Fn(&str) -> Option<(String, usize)>,
) -> String {
    let chars: Vec<char> = value.chars().collect();
    let opener_chars: Vec<char> = opener.chars().collect();
    let mut result = String::new();
    let mut copied = 0usize;
    let mut index = 0usize;
    while index < chars.len() {
        if chars[index..].starts_with(&opener_chars) {
            let preceded = index > 0 && not_after.contains(&chars[index - 1]);
            if !preceded {
                let rest: String = chars[index..].iter().collect();
                if let Some((replacement, matched)) = pattern(&rest) {
                    result.extend(chars[copied..index].iter());
                    result.push_str(&replacement);
                    copied = index + matched;
                    index = copied;
                    continue;
                }
            }
        }
        index += 1;
    }
    result.extend(chars[copied..].iter());
    result
}

/// The longest backtick run in `code` (`code.match(/`+/g)`
/// at its longest).
fn longest_backtick_run(code: &str) -> usize {
    let mut longest = 0usize;
    let mut current = 0usize;
    for character in code.chars() {
        if character == '`' {
            current += 1;
            longest = longest.max(current);
        } else {
            current = 0;
        }
    }
    longest
}

/// `rewriteEscapedInlineCodeBackticks(line)`.
fn rewrite_escaped_inline_code_backticks(line: &str) -> String {
    replace_not_preceded_by(line, "`", &['\\', '`'], |rest| {
        let (content, matched) = escaped_inline_code_span(rest)?;
        let code = content.replace("\\`", "`");
        if code == content {
            return Some((rest[..matched].to_string(), matched));
        }
        let longest = longest_backtick_run(&code);
        let marker = "`".repeat(longest + 1);
        Some((format!("{marker}{code}{marker}"), matched))
    })
}

/// `<(code|pre|script|style)\b` (case-insensitive): the
/// lowercased tag and the match's start, the first one in the
/// line.
fn raw_code_tag_open(line: &str) -> Option<(String, usize)> {
    let lower = line.to_lowercase();
    let bytes = lower.as_bytes();
    for index in 0..bytes.len() {
        if bytes[index] != b'<' {
            continue;
        }
        for tag in ["code", "pre", "script", "style"] {
            let end = index + 1 + tag.len();
            if end <= bytes.len() && &lower[index + 1..end] == tag {
                let boundary = end == bytes.len()
                    || !(bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_');
                if boundary {
                    return Some((tag.to_string(), index));
                }
            }
        }
    }
    None
}

/// `</tag\s*>` (case-insensitive), anywhere in the text.
fn closing_tag_matches(text: &str, tag: &str) -> bool {
    let lower = text.to_lowercase();
    let needle = format!("</{tag}");
    let mut from = 0usize;
    while let Some(at) = lower[from..].find(&needle) {
        let at = from + at;
        let after = at + needle.len();
        let rest = &lower[after..];
        let blanks = rest
            .chars()
            .take_while(|character| *character == ' ' || *character == '\t')
            .count();
        if rest[blanks..].starts_with('>') {
            return true;
        }
        from = at + 1;
    }
    false
}

/// `splitBlockquote(line)`: the `>` marker prefix and the rest.
fn split_blockquote(line: &str) -> (String, String) {
    let chars: Vec<char> = line.chars().collect();
    let mut cursor = 0usize;
    while cursor < chars.len() {
        let spaces = chars[cursor..]
            .iter()
            .take_while(|character| **character == ' ')
            .take(4)
            .count();
        if spaces > 3 {
            break;
        }
        if chars.get(cursor + spaces) != Some(&'>') {
            break;
        }
        cursor += spaces + 1;
        if matches!(chars.get(cursor), Some(' ') | Some('\t')) {
            cursor += 1;
        }
    }
    if cursor == 0 {
        return (String::new(), line.to_string());
    }
    let prefix: String = chars[..cursor].iter().collect();
    let content: String = chars[cursor..].iter().collect();
    (prefix, content)
}

/// `withoutBlockquotePrefix(line, prefix)`.
fn without_blockquote_prefix(line: &str, prefix: &str) -> String {
    if !prefix.is_empty() && line.starts_with(prefix) {
        line[prefix.len()..].to_string()
    } else {
        line.to_string()
    }
}

/// `^([ ]{0,3})\\\[` on the blockquote's content: the
/// leading spaces and nothing else on the line.
fn bracket_display_start(content: &str) -> Option<String> {
    let spaces = up_to_three_spaces(content)?;
    let rest = content[spaces..].strip_prefix("\\[")?;
    if rest.chars().all(|character| character == ' ' || character == '\t') {
        Some(content[..spaces].to_string())
    } else {
        None
    }
}

/// `^([ ]{0,3})\\\[` and `^([ ]{0,3})\\\][ \t]*$`.
fn bracket_display_one_line(content: &str) -> Option<(String, String)> {
    let spaces = up_to_three_spaces(content)?;
    let rest = content[spaces..].strip_prefix("\\[")?;
    let rest = rest.trim_start_matches([' ', '\t']);
    // `(.+?)[ \t]*\][ \t]*$`: the last `\]` with only blanks
    // after it, and the blanks before it belong to the match.
    let mut found: Option<usize> = None;
    let mut from = 0usize;
    while let Some(at) = rest[from..].find("\\]") {
        let at = from + at;
        let after = &rest[at + 2..];
        if after.chars().all(|character| character == ' ' || character == '\t') {
            found = Some(at);
        }
        from = at + 1;
    }
    let at = found?;
    let math = rest[..at].trim_end_matches([' ', '\t']);
    if math.is_empty() {
        return None;
    }
    Some((content[..spaces].to_string(), math.to_string()))
}

/// `^([ ]{0,3})\[[ \t]*(.+?)[ \t]*\][ \t]*$`.
fn loose_bracket_display_one_line(content: &str) -> Option<(String, String)> {
    let spaces = up_to_three_spaces(content)?;
    let rest = content[spaces..].strip_prefix('[')?;
    let rest = rest.trim_start_matches([' ', '\t']);
    let mut found: Option<usize> = None;
    let mut from = 0usize;
    while let Some(at) = rest[from..].find(']') {
        let at = from + at;
        let after = &rest[at + 1..];
        if after.chars().all(|character| character == ' ' || character == '\t') {
            found = Some(at);
        }
        from = at + 1;
    }
    let at = found?;
    let math = rest[..at].trim_end_matches([' ', '\t']);
    if math.is_empty() {
        return None;
    }
    Some((content[..spaces].to_string(), math.to_string()))
}

/// `^([ \t]{0,3})\$\$(.+)\$\$[ \t]*$`: the indent and the
/// formula between the last `$$` pair.
fn display_math_one_line(line: &str) -> Option<(String, String)> {
    let blanks = up_to_three_blanks(line)?;
    let rest = line[blanks..].strip_prefix("$$")?;
    let mut found: Option<usize> = None;
    let mut from = 0usize;
    while let Some(at) = rest[from..].find("$$") {
        let at = from + at;
        let after = &rest[at + 2..];
        if after.chars().all(|character| character == ' ' || character == '\t') {
            found = Some(at);
        }
        from = at + 1;
    }
    let at = found?;
    let math = &rest[..at];
    if math.is_empty() {
        return None;
    }
    Some((line[..blanks].to_string(), math.to_string()))
}

/// `^([ \t]{0,3})\$\$(.+)$`: the indent and the rest of the
/// opener line, without its line break.
fn display_math_multi_line(line: &str) -> Option<(String, String)> {
    let blanks = up_to_three_blanks(line)?;
    let rest = line[blanks..].strip_prefix("$$")?;
    let first_line = rest.trim_end_matches([' ', '\t', '\r']);
    if first_line.is_empty() {
        return None;
    }
    Some((line[..blanks].to_string(), first_line.to_string()))
}

/// `^([ \t]{0,3})\$\$\s*$`: the indent of a bare opener.
fn display_math_bare_open(line: &str) -> Option<String> {
    let blanks = up_to_three_blanks(line)?;
    let rest = line[blanks..].strip_prefix("$$")?;
    if rest.chars().all(|character| character.is_whitespace()) {
        Some(line[..blanks].to_string())
    } else {
        None
    }
}

/// `isDisplayMathFence(line, indent)`.
fn is_display_math_fence(line: &str, indent: &str) -> bool {
    if indent.is_empty() {
        let Some(spaces) = up_to_three_spaces(line) else {
            return false;
        };
        let Some(rest) = line[spaces..].strip_prefix("$$") else {
            return false;
        };
        return rest.chars().all(|character| character.is_whitespace());
    }
    let Some(rest) = line.strip_prefix(indent) else {
        return false;
    };
    let Some(rest) = rest.strip_prefix("$$") else {
        return false;
    };
    rest.chars().all(|character| character.is_whitespace())
}

/// `getDisplayMathGluedCloseContent(line, indent)`: the formula
/// glued to the closing `$$`, when it is one.
fn get_display_math_glued_close_content(line: &str, indent: &str) -> Option<String> {
    let rest = line.strip_prefix(indent)?;
    let at = rest.rfind("$$")?;
    let after = &rest[at + 2..];
    if !after.chars().all(|character| character.is_whitespace()) {
        return None;
    }
    let content = rest[..at].trim_end_matches([' ', '\t', '\r']);
    if content.is_empty() || content.contains("$$") {
        return None;
    }
    Some(content.to_string())
}

/// `isDisplayMathOpeningLine(line)`:
/// `^ {0,3}\$\$(?:\S|[ \t]+\S)`.
fn is_display_math_opening_line(line: &str) -> bool {
    let Some(spaces) = up_to_three_spaces(line) else {
        return false;
    };
    let Some(rest) = line[spaces..].strip_prefix("$$") else {
        return false;
    };
    let rest = rest.trim_start_matches([' ', '\t']);
    // `[ \t]+\S`: blanks then a non-blank.
    rest.chars().next().map_or(false, |character| !character.is_whitespace())
}

/// `isDisplayMathBlockBoundary(line)`.
fn is_display_math_block_boundary(line: &str) -> bool {
    if code_fence(line).is_some() {
        return true;
    }
    if list_item_boundary_start(line) {
        return true;
    }
    if heading_boundary_start(line) {
        return true;
    }
    if blockquote_boundary_start(line) {
        return true;
    }
    raw_code_tag_open(line).is_some()
}

/// `^[ \t]*(?:[-+*]|\d{1,9}[.)])(?:[ \t]+|$)`.
fn list_item_boundary_start(line: &str) -> bool {
    let chars: Vec<char> = line.chars().collect();
    let mut cursor = 0usize;
    while cursor < chars.len() && (chars[cursor] == ' ' || chars[cursor] == '\t') {
        cursor += 1;
    }
    match chars.get(cursor) {
        Some('-') | Some('*') | Some('+') => cursor += 1,
        Some('0'..='9') => {
            let start = cursor;
            while cursor < chars.len() && chars[cursor].is_ascii_digit() && cursor - start < 9 {
                cursor += 1;
            }
            match chars.get(cursor) {
                Some('.' | ')') => cursor += 1,
                _ => return false,
            }
        }
        _ => return false,
    }
    let blanks = chars[cursor..]
        .iter()
        .take_while(|character| **character == ' ' || **character == '\t')
        .count();
    cursor + blanks == chars.len() || blanks > 0
}

/// `^ {0,3}#{1,6}(?:[ \t]+|$)`.
fn heading_boundary_start(line: &str) -> bool {
    let Some(spaces) = up_to_three_spaces(line) else {
        return false;
    };
    let rest = &line[spaces..];
    let hashes = rest.chars().take_while(|character| *character == '#').count();
    if !(1..=6).contains(&hashes) {
        return false;
    }
    let after = &rest[hashes..];
    let blanks = after
        .chars()
        .take_while(|character| *character == ' ' || *character == '\t')
        .count();
    blanks == after.chars().count() || blanks > 0
}

/// `^ {0,3}>`.
fn blockquote_boundary_start(line: &str) -> bool {
    let Some(spaces) = up_to_three_spaces(line) else {
        return false;
    };
    line[spaces..].starts_with('>')
}

/// `indentDisplayMathContent(line, indent)`.
fn indent_display_math_content(line: &str, indent: &str) -> String {
    if indent.is_empty() || line.is_empty() || line.starts_with('\t') {
        return line.to_string();
    }
    let leading_spaces = line.chars().take_while(|character| *character == ' ').count();
    if leading_spaces >= indent.len() {
        return line.to_string();
    }
    format!("{}{}", &indent[leading_spaces..], line)
}

/// `findBracketDisplayClose(lines, startIndex, blockquotePrefix)`.
fn find_bracket_display_close(
    lines: &[String],
    start_index: usize,
    blockquote_prefix: &str,
) -> Option<usize> {
    for index in start_index..lines.len() {
        let raw = &lines[index];
        if !blockquote_prefix.is_empty() && !raw.starts_with(blockquote_prefix) {
            return None;
        }
        let line = if blockquote_prefix.is_empty() {
            raw.as_str()
        } else {
            &raw[blockquote_prefix.len()..]
        };
        if is_bracket_close_line(line) {
            return Some(index);
        }
        if code_fence(line).is_some()
            || is_bracket_start_line(line)
            || raw_code_tag_open(line).is_some()
        {
            return None;
        }
    }
    None
}

/// `^ {0,3}\\\][ \t]*$`.
fn is_bracket_close_line(line: &str) -> bool {
    let Some(spaces) = up_to_three_spaces(line) else {
        return false;
    };
    let Some(rest) = line[spaces..].strip_prefix("\\]") else {
        return false;
    };
    rest.chars().all(|character| character == ' ' || character == '\t')
}

/// `^ {0,3}\\\[[ \t]*$`.
fn is_bracket_start_line(line: &str) -> bool {
    let Some(spaces) = up_to_three_spaces(line) else {
        return false;
    };
    let Some(rest) = line[spaces..].strip_prefix("\\[") else {
        return false;
    };
    rest.chars().all(|character| character == ' ' || character == '\t')
}

/// `findDisplayMathClose(lines, startIndex, indent, unmatchedUntil)`.
fn find_display_math_close(
    lines: &[String],
    start_index: usize,
    indent: &str,
    unmatched_until: &mut std::collections::HashMap<String, usize>,
) -> Option<DisplayMathClose> {
    if let Some(known) = unmatched_until.get(indent) {
        if start_index < *known {
            return None;
        }
    }
    for index in start_index..lines.len() {
        let line = &lines[index];
        if is_display_math_fence(line, indent) {
            return Some(DisplayMathClose {
                index,
                content: String::new(),
                glued: false,
            });
        }
        if is_display_math_block_boundary(line) || is_display_math_opening_line(line) {
            unmatched_until.insert(indent.to_string(), index);
            return None;
        }
        if let Some(content) = get_display_math_glued_close_content(line, indent) {
            return Some(DisplayMathClose {
                index,
                content,
                glued: true,
            });
        }
    }
    unmatched_until.insert(indent.to_string(), lines.len());
    None
}

/// `isLikelyMathExpression(value)`.
fn is_likely_math_expression(value: &str) -> bool {
    if !has_latex_command(value) {
        return false;
    }
    let lower = value.to_lowercase();
    if has_url_scheme(&lower) || has_drive_letter(&lower) {
        return false;
    }
    !value.starts_with("\\\\")
}

/// `/\\[A-Za-z]+/`.
fn has_latex_command(value: &str) -> bool {
    let bytes = value.as_bytes();
    (0..bytes.len().saturating_sub(1)).any(|index| {
        bytes[index] == b'\\' && (bytes[index + 1] as char).is_ascii_alphabetic()
    })
}

/// `/\b(?:https?|file|mailto):/i`.
fn has_url_scheme(value: &str) -> bool {
    for scheme in ["https", "http", "file", "mailto"] {
        let needle = format!("{scheme}:");
        let mut from = 0usize;
        while let Some(at) = value[from..].find(&needle) {
            let at = from + at;
            let boundary = at == 0
                || !(value.as_bytes()[at - 1].is_ascii_alphanumeric()
                    || value.as_bytes()[at - 1] == b'_');
            if boundary {
                return true;
            }
            from = at + 1;
        }
    }
    false
}

/// `/\b[A-Za-z]:\\/`.
fn has_drive_letter(value: &str) -> bool {
    let bytes = value.as_bytes();
    (0..bytes.len().saturating_sub(2)).any(|index| {
        (bytes[index] as char).is_ascii_alphabetic()
            && bytes[index + 1] == b':'
            && bytes[index + 2] == b'\\'
            && (index == 0
                || !(bytes[index - 1].is_ascii_alphanumeric() || bytes[index - 1] == b'_'))
    })
}

/// `/^\s{0,3}\[[^\]]+\]:/`.
fn is_link_definition(line: &str) -> bool {
    let chars: Vec<char> = line.chars().collect();
    let mut cursor = 0usize;
    while cursor < chars.len() && cursor < 3 && chars[cursor].is_whitespace() {
        cursor += 1;
    }
    if chars.get(cursor) != Some(&'[') {
        return false;
    }
    let mut end = cursor + 1;
    while end < chars.len() && chars[end] != ']' {
        end += 1;
    }
    end > cursor + 1
        && chars.get(end) == Some(&']')
        && chars.get(end + 1) == Some(&':')
}

/// `/]\s*\(/`.
fn has_link_opening(line: &str) -> bool {
    let chars: Vec<char> = line.chars().collect();
    for index in 0..chars.len() {
        if chars[index] != ']' {
            continue;
        }
        let mut cursor = index + 1;
        while cursor < chars.len() && chars[cursor].is_whitespace() {
            cursor += 1;
        }
        if chars.get(cursor) == Some(&'(') {
            return true;
        }
    }
    false
}

/// `/<(?:!--|\/?[A-Za-z][^>]*>)/`.
fn has_tag(line: &str) -> bool {
    let chars: Vec<char> = line.chars().collect();
    for index in 0..chars.len() {
        if chars[index] != '<' {
            continue;
        }
        if chars.get(index + 1) == Some(&'!')
            && chars.get(index + 2) == Some(&'-')
            && chars.get(index + 3) == Some(&'-')
        {
            return true;
        }
        let mut cursor = index + 1;
        if chars.get(cursor) == Some(&'/') {
            cursor += 1;
        }
        if chars.get(cursor).map_or(true, |character| !character.is_ascii_alphabetic()) {
            continue;
        }
        cursor += 1;
        while cursor < chars.len() && chars[cursor] != '>' {
            cursor += 1;
        }
        if chars.get(cursor) == Some(&'>') {
            return true;
        }
    }
    false
}

/// `/\b(?:https?|file|mailto):/i`.
fn has_url_scheme_or_tag(line: &str) -> bool {
    has_url_scheme(&line.to_lowercase())
}

/// `normalizeInlineLatexMath(line)`.
fn normalize_inline_latex_math(line: &str) -> String {
    if is_link_definition(line)
        || has_link_opening(line)
        || has_tag(line)
        || has_url_scheme_or_tag(line)
    {
        return line.to_string();
    }
    if has_drive_letter(line) {
        // A map such as \(F:\Sigma\to S^3\) is not a drive
        // path. Check only outside paired math, retaining the
        // delimiters so C:\(draft\) stays a path.
        let outside_math = replace_not_preceded_by(line, "\\(", &['\\'], |rest| {
            let (_, matched) = inline_latex_math_span(rest)?;
            Some(("\\( \\)".to_string(), matched))
        });
        if has_drive_letter(&outside_math) {
            return line.to_string();
        }
    }
    replace_not_preceded_by(line, "\\(", &['\\'], |rest| {
        let (content, matched) = inline_latex_math_span(rest)?;
        if content.trim().is_empty() {
            Some((rest[..matched].to_string(), matched))
        } else {
            Some((format!("${content}$"), matched))
        }
    })
}

/// `/\\\(([^`\r\n$]*?[^`\r\n$\\])\\\)/y` at the start of
/// `rest`: the math and the whole match length.
fn inline_latex_math_span(rest: &str) -> Option<(String, usize)> {
    let chars: Vec<char> = rest.chars().collect();
    if chars.get(0) != Some(&'\\') || chars.get(1) != Some(&'(') {
        return None;
    }
    let mut cursor = 2usize;
    let mut last_plain: Option<usize> = None;
    while cursor < chars.len() {
        let character = chars[cursor];
        if matches!(character, '`' | '\r' | '\n' | '$') {
            return None;
        }
        if character != '\\' {
            last_plain = Some(cursor);
        }
        cursor += 1;
        // The closing `\)` follows the last plain character.
        if Some(cursor - 1) == last_plain
            && chars.get(cursor) == Some(&'\\')
            && chars.get(cursor + 1) == Some(&')')
        {
            let content: String = chars[2..cursor].iter().collect();
            return Some((content, cursor + 2));
        }
    }
    None
}

/// `normalizeDisplayMath(markdown)`: remark-math needs both `$$`
/// delimiters on lines of their own, so a document's display math
/// is rewritten to that shape — one-line `\[…\]` and `$$…$$`
/// blocks, multi-line openers whose closing `$$` is glued to the
/// last content line, bare openers (nested in a list item, or
/// with a glued close) and the lazy-continuation guard that keeps
/// a nested formula's content lines indented. Code fences, raw
/// `<code>/<pre>/<script>/<style>` blocks, indented code, inline
/// code and inline `\(…\)` math are left alone.
pub fn normalize_display_math(markdown: &str) -> String {
    let line_break = if markdown.contains("\r\n") { "\r\n" } else { "\n" };
    let lines = display_math_lines(markdown);
    let mut normalized: Vec<String> = Vec::new();
    let mut fence: Option<DisplayMathFence> = None;
    let mut inline_code_marker_size = 0usize;
    let mut raw_code_tag: Option<String> = None;
    let mut unmatched_display_math_until: std::collections::HashMap<String, usize> =
        std::collections::HashMap::new();

    let mut index = 0usize;
    while index < lines.len() {
        let mut line = lines[index].clone();

        if let Some(tag) = raw_code_tag.clone() {
            normalized.push(line.clone());
            if closing_tag_matches(&line, &tag) {
                raw_code_tag = None;
            }
            index += 1;
            continue;
        }

        if let Some(open_fence) = fence.clone() {
            if leaves_list_item(&line, open_fence.indent) {
                fence = None;
            }
        }
        let list_item_fence = if fence.is_some() {
            None
        } else {
            list_item_fence(&line)
        };
        let fence_indent = list_item_fence
            .as_ref()
            .map(|(indent, _, _)| *indent)
            .or_else(|| fence.as_ref().map(|open| open.indent))
            .unwrap_or(0);
        // A shorter line than the open fence's
        // indent slices to nothing, as
        // `line.slice(indent)` does.
        let fence_line = if fence_indent <= line.len() {
            &line[fence_indent..]
        } else {
            ""
        };
        let fence_match = code_fence(fence_line);
        if let Some((marker, size, matched)) = fence_match {
            match &fence {
                None => {
                    fence = Some(DisplayMathFence {
                        marker,
                        size,
                        indent: list_item_fence
                            .as_ref()
                            .map(|(indent, _, _)| *indent)
                            .unwrap_or(0),
                    });
                }
                Some(open) => {
                    if marker == open.marker
                        && size >= open.size
                        && fence_line[matched..]
                            .chars()
                            .all(|character| character == ' ' || character == '\t')
                    {
                        fence = None;
                    }
                }
            }
            inline_code_marker_size = 0;
            normalized.push(line.clone());
            index += 1;
            continue;
        }

        if fence.is_some() {
            normalized.push(line.clone());
            index += 1;
            continue;
        }

        // A tag named in inline code is text, not raw HTML: only
        // a tag outside a code span opens a raw block.
        let prose = blank_inline_code_spans(&line);
        if let Some((tag, at)) = raw_code_tag_open(&prose) {
            let remainder = &line[at + 1 + tag.len()..];
            if !closing_tag_matches(remainder, &tag) {
                raw_code_tag = Some(tag);
            }
            inline_code_marker_size = 0;
            normalized.push(line.clone());
            index += 1;
            continue;
        }

        if line.starts_with("    ")
            || line.starts_with('\t')
            || line.trim().is_empty()
        {
            inline_code_marker_size = 0;
            normalized.push(line.clone());
            index += 1;
            continue;
        }

        if inline_code_marker_size == 0 {
            line = rewrite_escaped_inline_code_backticks(&line);
        }
        if inline_code_marker_size != 0 || line.contains('`') {
            inline_code_marker_size =
                update_inline_code_marker(&line, inline_code_marker_size);
            normalized.push(line.clone());
            index += 1;
            continue;
        }

        let bracket_line = split_blockquote(&line);
        if let Some((blanks, math)) = bracket_display_one_line(&bracket_line.1) {
            let math = math.trim();
            if !math.is_empty() {
                for part in ["$$", math, "$$"] {
                    normalized.push(format!("{}{}{}", bracket_line.0, blanks, part));
                }
                index += 1;
                continue;
            }
        }

        if let Some((blanks, math)) = loose_bracket_display_one_line(&bracket_line.1) {
            let math = math.trim();
            if is_likely_math_expression(math) {
                for part in ["$$", math, "$$"] {
                    normalized.push(format!("{}{}{}", bracket_line.0, blanks, part));
                }
                index += 1;
                continue;
            }
        }

        if let Some(prefix) = bracket_display_start(&bracket_line.1) {
            if let Some(closing_index) =
                find_bracket_display_close(&lines, index + 1, &bracket_line.0)
            {
                normalized.push(format!("{}{}$$", bracket_line.0, prefix));
                for math_line in &lines[index + 1..closing_index] {
                    let content =
                        without_blockquote_prefix(math_line, &bracket_line.0);
                    let indented = indent_display_math_content(&content, &prefix);
                    normalized.push(format!("{}{}", bracket_line.0, indented));
                }
                normalized.push(format!("{}{}$$", bracket_line.0, prefix));
                index = closing_index + 1;
                continue;
            }
        }

        if let Some((indent, math)) = display_math_one_line(&line) {
            let math = math.trim();
            if !math.is_empty() {
                for part in ["$$", math, "$$"] {
                    normalized.push(format!("{indent}{part}"));
                }
                index += 1;
                continue;
            }
        }

        if let Some((indent, first_line)) = display_math_multi_line(&line) {
            if !first_line.contains("$$") {
                if let Some(closing) = find_display_math_close(
                    &lines,
                    index + 1,
                    &indent,
                    &mut unmatched_display_math_until,
                ) {
                    normalized.push(format!("{indent}$$"));
                    normalized.push(format!("{indent}{first_line}"));
                    for math_line in &lines[index + 1..closing.index] {
                        normalized.push(indent_display_math_content(math_line, &indent));
                    }
                    if !closing.content.is_empty() {
                        normalized.push(format!("{indent}{}", closing.content));
                    }
                    normalized.push(format!("{indent}$$"));
                    index = closing.index + 1;
                    continue;
                }
            }
        }

        if let Some(indent) = display_math_bare_open(&line) {
            if let Some(closing) = find_display_math_close(
                &lines,
                index + 1,
                &indent,
                &mut unmatched_display_math_until,
            ) {
                if closing.glued || !indent.is_empty() {
                    normalized.push(format!("{indent}$$"));
                    for math_line in &lines[index + 1..closing.index] {
                        normalized.push(indent_display_math_content(math_line, &indent));
                    }
                    if !closing.content.is_empty() {
                        normalized.push(format!("{indent}{}", closing.content));
                    }
                    normalized.push(format!("{indent}$$"));
                    index = closing.index + 1;
                    continue;
                }
            }
        }

        normalized.push(normalize_inline_latex_math(&line));
        index += 1;
    }

    normalized.join(line_break)
}

fn percent_decode_lenient(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            if let Ok(byte) = u8::from_str_radix(&value[index + 1..index + 3], 16) {
                out.push(byte);
                index += 3;
                continue;
            }
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_links_pass_but_dangerous_schemes_do_not() {
        assert_eq!(markdown_app_url_transform("obsidian://open", None).as_deref(), Some("obsidian://open"));
        assert_eq!(markdown_app_url_transform("vscode://file/x", None).as_deref(), Some("vscode://file/x"));
        assert_eq!(markdown_app_url_transform("https://x", None).as_deref(), Some("https://x"));
        assert_eq!(markdown_app_url_transform("javascript:alert(1)", None), None);
        assert_eq!(markdown_app_url_transform("data:text/html,x", None), None);
        assert_eq!(markdown_app_url_transform("/relative", None).as_deref(), Some("/relative"));
        assert_eq!(markdown_app_url_transform("file:///C:/x", Some("src")).as_deref(), Some("file:///C:/x"));
        assert_eq!(markdown_app_url_transform("file:///C:/x", Some("href")), None);
    }

    #[test]
    fn file_and_bare_line_links_pass_the_markdown_filter() {
        assert_eq!(markdown_url_transform("file:///x", None).as_deref(), Some("file:///x"));
        assert_eq!(markdown_url_transform("app.ts:42", None).as_deref(), Some("app.ts:42"));
        assert_eq!(markdown_url_transform("javascript:x", None), None);
        assert!(is_bare_file_line_href("README.md:3:7"));
        assert!(!is_bare_file_line_href("dir/app.ts:42"));
    }

    #[test]
    fn external_hrefs_have_a_scheme_or_are_protocol_relative() {
        assert!(is_external_markdown_href(Some("https://x")));
        assert!(is_external_markdown_href(Some("mailto:a@b")));
        assert!(is_external_markdown_href(Some("//host/x")));
        assert!(!is_external_markdown_href(Some("/local")));
        assert!(!is_external_markdown_href(Some("#frag")));
        assert!(!is_external_markdown_href(None));
    }

    fn click(href: &str) -> MarkdownFragmentClick {
        MarkdownFragmentClick {
            default_prevented: false,
            button: 0,
            meta_key: false,
            ctrl_key: false,
            shift_key: false,
            alt_key: false,
            href: Some(href.into()),
        }
    }

    #[test]
    fn fragment_jumps_require_an_unmodified_primary_click() {
        assert_eq!(markdown_fragment_jump(&click("#fn-1")).as_deref(), Some("fn-1"));
        assert_eq!(markdown_fragment_jump(&click("#a%20b")).as_deref(), Some("a b"));
        assert_eq!(markdown_fragment_jump(&click("#")), None);
        assert_eq!(markdown_fragment_jump(&click("/x")), None);
        assert_eq!(markdown_fragment_jump(&MarkdownFragmentClick { button: 1, ..click("#x") }), None);
        assert_eq!(markdown_fragment_jump(&MarkdownFragmentClick { ctrl_key: true, ..click("#x") }), None);
        assert_eq!(markdown_fragment_jump(&MarkdownFragmentClick { default_prevented: true, ..click("#x") }), None);
    }

    #[test]
    fn math_classes_match_source() {
        assert_eq!(MATH_CLASSES, ["language-math", "math-display", "math-inline"]);
    }
}

#[cfg(test)]
mod markdown_lib_depth_tests {
    use super::*;

    #[test]
    fn a_one_line_display_formula_gets_its_own_lines() {
        assert_eq!(normalize_display_math("$$x = 1$$"), "$$\nx = 1\n$$");
        // The indent travels with the formula.
        assert_eq!(
            normalize_display_math("  $$x$$"),
            "  $$\n  x\n  $$"
        );
        // An empty formula is not math.
        assert_eq!(normalize_display_math("$$  $$"), "$$  $$");
    }

    #[test]
    fn a_detached_column_zero_pair_is_left_alone() {
        // remark-math already parses a properly detached
        // block at column 0.
        assert_eq!(normalize_display_math("$$\nx = 1\n$$"), "$$\nx = 1\n$$");
    }

    #[test]
    fn a_glued_closing_delimiter_moves_to_its_own_line() {
        assert_eq!(
            normalize_display_math("$$\nx = 1$$"),
            "$$\nx = 1\n$$"
        );
    }

    #[test]
    fn a_glued_opening_delimiter_opens_the_block() {
        assert_eq!(
            normalize_display_math("$$x = 1\ny = 2$$"),
            "$$\nx = 1\ny = 2\n$$"
        );
    }

    #[test]
    fn a_bracket_pair_becomes_display_math() {
        assert_eq!(normalize_display_math("\\[x = 1\\]"), "$$\nx = 1\n$$");
        // Inside a blockquote the prefix is kept.
        assert_eq!(
            normalize_display_math("> \\[x\\]"),
            "> $$\n> x\n> $$"
        );
        // A loose bracket only counts as math when it
        // looks like an expression.
        assert_eq!(normalize_display_math("[x]"), "[x]");
        assert_eq!(
            normalize_display_math("[\\frac12]"),
            "$$\n\\frac12\n$$"
        );
    }

    #[test]
    fn a_bracket_pair_spreads_over_lines() {
        assert_eq!(
            normalize_display_math("\\[\nx\n\\]"),
            "$$\nx\n$$"
        );
    }

    #[test]
    fn code_fences_and_indented_code_are_left_alone() {
        let markdown = "```\n$$x$$\n```";
        assert_eq!(normalize_display_math(markdown), markdown);
        let indented = "    $$x$$";
        assert_eq!(normalize_display_math(indented), indented);
        let blank = "$$x$$\n\n$$y$$";
        assert_eq!(
            normalize_display_math(blank),
            "$$\nx\n$$\n\n$$\ny\n$$"
        );
    }

    #[test]
    fn inline_code_hides_a_raw_tag() {
        // A tag named in inline code is text, not raw HTML.
        let markdown = "a `<pre>` b\n$$x$$";
        assert_eq!(
            normalize_display_math(markdown),
            "a `<pre>` b\n$$\nx\n$$"
        );
        // A real raw tag opens a block that stays untouched.
        let raw = "<pre>\n$$x$$\n</pre>";
        assert_eq!(normalize_display_math(raw), raw);
    }

    #[test]
    fn a_nested_formula_stays_indented() {
        // Inside a list item, column-0 content lines are
        // lazy continuations, so they are indented with
        // the opener.
        assert_eq!(
            normalize_display_math("  $$\nx\n  $$"),
            "  $$\n  x\n  $$"
        );
    }

    #[test]
    fn inline_latex_math_is_rewritten() {
        assert_eq!(normalize_display_math("\\(x\\)"), "$x$");
        // Empty math keeps its delimiters.
        assert_eq!(normalize_display_math("\\( \\)"), "\\( \\)");
        // A drive path is not math.
        assert_eq!(normalize_display_math("C:\\(draft\\)"), "C:\\(draft\\)");
        // A link definition, a link and a URL are not math.
        assert_eq!(normalize_display_math("[x]: \\(y\\)"), "[x]: \\(y\\)");
        assert_eq!(normalize_display_math("[x](\\(y\\))"), "[x](\\(y\\))");
        assert_eq!(
            normalize_display_math("see https://x/\\(y\\)"),
            "see https://x/\\(y\\)"
        );
    }

    #[test]
    fn escaped_inline_code_backticks_are_rewritten() {
        // `\`` becomes a longer code span, so a raw tag
        // inside it is not mistaken for HTML.
        assert_eq!(
            normalize_display_math("`\\`x`"),
            "```x``"
        );
    }

    #[test]
    fn the_line_break_is_kept() {
        assert_eq!(
            normalize_display_math("$$x$$\r\n$$y$$"),
            "$$\r\nx\r\n$$\r\n$$\r\ny\r\n$$"
        );
    }

    #[test]
    fn an_open_math_block_ends_at_a_block_boundary() {
        // A later sibling list item cannot close this
        // block, so the opener stays as it was.
        assert_eq!(
            normalize_display_math("$$\nx\n- y\n$$"),
            "$$\nx\n- y\n$$"
        );
    }
}

/// `cjkPunctuationPattern`: the sentence boundaries an autolink literal is
/// split at. Ideographs are deliberately not boundaries.
pub fn is_cjk_punctuation(ch: char) -> bool {
    matches!(ch,
        '\u{3001}' | '\u{3002}' | '\u{3008}'..='\u{3011}' | '\u{3014}'..='\u{301b}'
        | '\u{ff01}' | '\u{ff08}' | '\u{ff09}' | '\u{ff0c}' | '\u{ff1a}' | '\u{ff1b}'
        | '\u{ff1f}' | '\u{2018}' | '\u{2019}' | '\u{201c}' | '\u{201d}'
        | '\u{2013}' | '\u{2014}' | '\u{2026}' | '\u{00b7}' | '\u{ff5e}' | '\u{301c}')
}

/// One autolink literal split at its first CJK punctuation mark: the link
/// keeps the head (url prefix preserved), the tail becomes plain text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AutolinkSplit {
    pub url: String,
    pub head: String,
    pub tail: String,
}

/// `splitAutolinkLiteral`'s decision. `raw_source` is the markdown the
/// node's span slices to: only a literal whose raw source is its text
/// splits, so explicit `[text](url)` links stay untouched.
pub fn split_autolink_literals_at_cjk_punctuation(
    url: &str,
    text: &str,
    raw_source: Option<&str>,
    has_title: bool,
    child_count: usize,
) -> Option<AutolinkSplit> {
    if has_title || child_count != 1 {
        return None;
    }
    if raw_source != Some(text) {
        return None;
    }
    let cut = text.char_indices().find(|(_, ch)| is_cjk_punctuation(*ch)).map(|(at, _)| at)?;
    if cut == 0 || !url.ends_with(text) {
        return None;
    }
    let head = &text[..cut];
    Some(AutolinkSplit {
        url: format!("{}{}", &url[..url.len() - text.len()], head),
        head: head.to_string(),
        tail: text[cut..].to_string(),
    })
}

/// KaTeX's lazy load: once loaded it stays; a failed load may be retried.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KatexLoadState {
    #[default]
    Idle,
    Loading,
    Loaded,
}

impl KatexLoadState {
    /// `loadKatex`: start the load unless one is in flight or done.
    /// Returns whether this call starts it.
    pub fn load_katex(&mut self) -> bool {
        match self {
            Self::Idle => {
                *self = Self::Loading;
                true
            }
            Self::Loading | Self::Loaded => false,
        }
    }

    pub fn load_succeeded(&mut self) {
        *self = Self::Loaded;
    }

    /// A failed chunk load clears the way for a retry.
    pub fn load_failed(&mut self) {
        if *self == Self::Loading {
            *self = Self::Idle;
        }
    }
}

/// What `rehypeMath` does with a tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RehypeMathAction {
    /// KaTeX is loaded: render the formulas.
    Render,
    /// Not loaded and the tree has a formula: show its LaTeX, start the
    /// load, and tell the component to render again when it lands.
    ShowSourceAndLoad,
    /// Not loaded, no formula: nothing.
    Nothing,
}

/// `rehypeMath`'s decision.
pub fn rehype_math(state: KatexLoadState, tree_has_math: bool) -> RehypeMathAction {
    match state {
        KatexLoadState::Loaded => RehypeMathAction::Render,
        _ if tree_has_math => RehypeMathAction::ShowSourceAndLoad,
        _ => RehypeMathAction::Nothing,
    }
}

/// `isMath`: a class list carrying one of the math classes.
pub fn is_math_element(classes: &[&str]) -> bool {
    classes.iter().any(|name| MATH_CLASSES.contains(name))
}

#[cfg(test)]
mod markdown_lib_depth2_tests {
    use super::*;

    #[test]
    fn autolink_splits_at_cjk_punctuation_only_for_literals() {
        let text = "https://a.com，见这里";
        let split = split_autolink_literals_at_cjk_punctuation(text, text, Some(text), false, 1).unwrap();
        assert_eq!(split.url, "https://a.com");
        assert_eq!(split.tail, "，见这里");
        // www. keeps its http:// prefix; ideographs do not split.
        let www = "www.a.com。x";
        assert_eq!(
            split_autolink_literals_at_cjk_punctuation("http://www.a.com。x", www, Some(www), false, 1).unwrap().url,
            "http://www.a.com"
        );
        let wiki = "https://zh.wikipedia.org/wiki/中文条目";
        assert_eq!(split_autolink_literals_at_cjk_punctuation(wiki, wiki, Some(wiki), false, 1), None);
        // Explicit links and titled links are untouched.
        assert_eq!(split_autolink_literals_at_cjk_punctuation(text, text, Some("[x](y)"), false, 1), None);
        assert_eq!(split_autolink_literals_at_cjk_punctuation(text, text, Some(text), true, 1), None);
    }

    #[test]
    fn katex_loads_once_and_retries_after_failure() {
        let mut state = KatexLoadState::default();
        assert_eq!(rehype_math(state, false), RehypeMathAction::Nothing);
        assert_eq!(rehype_math(state, true), RehypeMathAction::ShowSourceAndLoad);
        assert!(state.load_katex());
        assert!(!state.load_katex());
        state.load_failed();
        assert!(state.load_katex());
        state.load_succeeded();
        assert!(!state.load_katex());
        assert_eq!(rehype_math(state, false), RehypeMathAction::Render);
        assert!(is_math_element(&["math-inline"]));
        assert!(!is_math_element(&["language-rust"]));
    }
}
