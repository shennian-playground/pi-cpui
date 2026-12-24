//! Translated from pi-web lib/skill-frontmatter.ts.
//!
//! Toggle the `disable-model-invocation` frontmatter key with a surgical line
//! edit that preserves the original YAML formatting of every other field.
//!
//! The key is detected by presence rather than truthiness: an explicit
//! `disable-model-invocation: false` must be updated in place. Prepending a
//! second key (as a truthiness check would) creates a duplicate YAML key that
//! makes the whole file unparseable, and the skill loader then drops the skill.
//!
//! The source asks the Pi SDK's `parseFrontmatter()` whether the key is there
//! and js-yaml's `parseEvents()` for the root node's indent; the Rust caller
//! passes `has_key`, and the indent is read off the first key line.

pub const KEY: &str = "disable-model-invocation";

/// `findFrontmatterBlock()`: the block's body runs `opening_end..closing_start`,
/// and `newline` is the line break the opening fence used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrontmatterBlock {
    pub opening_end: usize,
    pub closing_start: usize,
    pub newline: String,
}

fn unsupported() -> String {
    format!("Cannot edit {KEY}: unsupported frontmatter formatting")
}

/// The line break at `position`, longest first, as `(\r\n|\n|\r)`.
fn newline_at(text: &str, position: usize) -> Option<(&'static str, usize)> {
    let rest = text.get(position..)?;
    if rest.starts_with("\r\n") {
        Some(("\r\n", 2))
    } else if rest.starts_with('\n') {
        Some(("\n", 1))
    } else if rest.starts_with('\r') {
        Some(("\r", 1))
    } else {
        None
    }
}

/// The index of the line break that ends the line starting at `start`, or the
/// text's length for the last line.
fn line_end_at(text: &str, start: usize) -> usize {
    text[start..]
        .find(['\r', '\n'])
        .map(|offset| start + offset)
        .unwrap_or(text.len())
}

/// `startsWithFrontmatterFence()`.
pub fn starts_with_frontmatter_fence(content: &str) -> bool {
    content
        .strip_prefix('\u{feff}')
        .unwrap_or(content)
        .starts_with("---")
}

/// `findFrontmatterBlock()`: the first `---` line, and the first line after it
/// that starts with `---` (the Pi SDK closes frontmatter there).
pub fn find_frontmatter_block(content: &str) -> Option<FrontmatterBlock> {
    let (offset, body) = match content.strip_prefix('\u{feff}') {
        Some(rest) => (content.len() - rest.len(), rest),
        None => (0, content),
    };
    let after_dashes = body.strip_prefix("---")?;
    let spaces = after_dashes.len() - after_dashes.trim_start_matches([' ', '\t']).len();
    let (newline, newline_len) = newline_at(after_dashes, spaces)?;
    let opening_end = offset + 3 + spaces + newline_len;

    let rest = &content[opening_end..];
    let mut search = 0usize;
    while let Some(found) = rest[search..].find("---") {
        let at = search + found;
        // The fence must start its line: at the block's start or after a line break.
        let starts_line = at == 0 || rest[..at].ends_with(['\r', '\n']);
        if !starts_line {
            search = at + 1;
            continue;
        }
        return Some(FrontmatterBlock {
            opening_end,
            // `closing.index` is where the line break before the fence starts.
            closing_start: opening_end + at,
            newline: newline.to_string(),
        });
    }
    None
}

/// A line that names a key: something before a `:`.
fn is_key_line(line: &str) -> bool {
    match line.find(':') {
        Some(index) if index > 0 => {
            let key = &line[..index];
            if key.trim_end_matches([' ', '\t']).is_empty() {
                return false;
            }
            // YAML only separates a mapping key from its value when the colon
            // is followed by whitespace or the end of the line; `name:x` and
            // `http://x` are scalars, not mappings.
            let after = &line[index + 1..];
            after.is_empty() || after.starts_with([' ', '\t'])
        }
        _ => false,
    }
}

/// `rootIndent(head)`: the root mapping's indentation.
///
/// TODO(untranslated): lib/skill-frontmatter.ts rootIndent 用 js-yaml 的
/// parseEvents 取根节点事件的起止与样式（空标量返回空缩进、流式或标量根节点报
/// unsupported）；Rust 侧按首个非空非注释行近似，流式根节点与标量根节点同样报错。
pub fn root_indent(head: &str) -> Result<String, String> {
    let mut first: Option<&str> = None;
    let mut start = 0usize;
    loop {
        let end = line_end_at(head, start);
        let line = &head[start..end];
        if !line.trim_matches([' ', '\t']).is_empty() && !line.trim_start().starts_with('#') {
            first = Some(line);
            break;
        }
        match newline_at(head, end) {
            Some((_, length)) => start = end + length,
            None => break,
        }
    }
    let Some(line) = first else { return Ok(String::new()) };
    let indent: String = line.chars().take_while(|c| *c == ' ' || *c == '\t').collect();
    let rest = &line[indent.len()..];
    if rest.starts_with('{') || rest.starts_with('[') || !is_key_line(rest) {
        return Err(unsupported());
    }
    Ok(indent)
}

/// The region the source's key-line regex matches: `(^|NEWLINE)` before the key
/// line, the key line with its continuations, and its own line break.
#[derive(Debug, Clone, PartialEq, Eq)]
struct KeyRegion {
    /// The preceding line break, or the start of the head.
    start: usize,
    /// The bytes of that line break (`0` or `1`/`2`).
    prefix_len: usize,
    /// The end of the last matched line's text, before its line break.
    content_end: usize,
    /// Past the key line's own line break, which removing the key consumes.
    line_end: usize,
    /// `${indent}${KEY_LINE}`: the key line's text up to and including the `:`.
    key_text: String,
}

/// The `KEY_LINE` part of the source: `(KEY|"KEY"|'KEY')[ \t]*:` after `indent`.
fn match_key_line(line: &str, indent: &str) -> Option<String> {
    let rest = line.strip_prefix(indent)?;
    let quoted = format!("\"{KEY}\"");
    let single = format!("'{KEY}'");
    let (spelling, tail) = if let Some(tail) = rest.strip_prefix(&quoted) {
        (quoted, tail)
    } else if let Some(tail) = rest.strip_prefix(&single) {
        (single, tail)
    } else if let Some(tail) = rest.strip_prefix(KEY) {
        (KEY.to_string(), tail)
    } else {
        return None;
    };
    let spaces = tail.len() - tail.trim_start_matches([' ', '\t']).len();
    if !tail[spaces..].starts_with(':') {
        return None;
    }
    Some(format!("{indent}{spelling}{}:", &tail[..spaces]))
}

/// A continuation line: indented deeper than the key.
fn is_deeper(line: &str, indent: &str) -> bool {
    line.strip_prefix(indent)
        .is_some_and(|rest| rest.starts_with([' ', '\t']))
}

/// `continuation(indent)`: blank lines, then a line indented deeper than the key.
fn key_region(head: &str, indent: &str) -> Option<KeyRegion> {
    let mut start = 0usize;
    loop {
        let end = line_end_at(head, start);
        let line = &head[start..end];
        if let Some(key_text) = match_key_line(line, indent) {
            let prefix_len = if start == 0 {
                0
            } else if head[..start].ends_with("\r\n") {
                2
            } else {
                1
            };
            let region_start = start - prefix_len;
            let mut content_end = end;
            loop {
                let Some((_, newline_len)) = newline_at(head, content_end) else { break };
                let next_start = content_end + newline_len;
                let next_end = line_end_at(head, next_start);
                let text = &head[next_start..next_end];
                if text.trim_matches([' ', '\t']).is_empty() {
                    // Blank lines between, then a deeper one.
                    let mut probe = next_end;
                    let mut deeper: Option<usize> = None;
                    while let Some((_, probe_len)) = newline_at(head, probe) {
                        let probe_start = probe + probe_len;
                        let probe_end = line_end_at(head, probe_start);
                        let probe_text = &head[probe_start..probe_end];
                        if probe_text.trim_matches([' ', '\t']).is_empty() {
                            probe = probe_end;
                            continue;
                        }
                        if is_deeper(probe_text, indent) {
                            deeper = Some(probe_end);
                        }
                        break;
                    }
                    match deeper {
                        Some(deeper_end) => {
                            content_end = deeper_end;
                            continue;
                        }
                        None => break,
                    }
                } else if is_deeper(text, indent) {
                    content_end = next_end;
                    continue;
                } else {
                    break;
                }
            }
            let line_end = match newline_at(head, content_end) {
                Some((_, length)) => content_end + length,
                None => content_end,
            };
            return Some(KeyRegion {
                start: region_start,
                prefix_len,
                content_end,
                line_end,
                key_text,
            });
        }
        match newline_at(head, end) {
            Some((_, length)) => start = end + length,
            None => return None,
        }
    }
}

/// `setDisableModelInvocation(content, disable)`.
///
/// `has_key` is the source's `Object.prototype.hasOwnProperty.call(frontmatter, KEY)`.
pub fn set_disable_model_invocation(
    content: &str,
    disable: bool,
    has_key: bool,
) -> Result<String, String> {
    if !disable && !has_key {
        return Ok(content.to_string());
    }
    let block = find_frontmatter_block(content);

    if disable {
        if has_key {
            let Some(block) = &block else { return Err(unsupported()) };
            let head = &content[block.opening_end..block.closing_start];
            let indent = root_indent(head)?;
            let Some(region) = key_region(head, &indent) else { return Err(unsupported()) };
            let prefix = &head[region.start..region.start + region.prefix_len];
            return Ok(format!(
                "{}{}{}{} true{}",
                &content[..block.opening_end],
                &head[..region.start],
                prefix,
                region.key_text,
                &head[region.content_end..]
            ) + &content[block.closing_start..]);
        }
        let Some(block) = &block else {
            if starts_with_frontmatter_fence(content) {
                return Err(unsupported());
            }
            // No frontmatter block at all — create one.
            let (bom, body) = match content.strip_prefix('\u{feff}') {
                Some(rest) => ("\u{feff}", rest),
                None => ("", content),
            };
            return Ok(format!("{bom}---\n{KEY}: true\n---\n{body}"));
        };
        let head = &content[block.opening_end..block.closing_start];
        let indent = root_indent(head)?;
        return Ok(format!(
            "{}{indent}{KEY}: true{}{}",
            &content[..block.opening_end],
            block.newline,
            &content[block.opening_end..]
        ));
    }

    let Some(block) = &block else { return Err(unsupported()) };
    let head = &content[block.opening_end..block.closing_start];
    let indent = root_indent(head)?;
    let Some(region) = key_region(head, &indent) else { return Err(unsupported()) };
    // Keep the preceding newline, when present, and consume the key line's own
    // newline so the surrounding frontmatter retains exactly one line break.
    Ok(format!(
        "{}{}{}{}",
        &content[..block.opening_end],
        &head[..region.start],
        &head[region.start..region.start + region.prefix_len],
        &head[region.line_end..]
    ) + &content[block.closing_start..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_a_block_when_there_is_none() {
        assert_eq!(
            set_disable_model_invocation("hello", true, false).unwrap(),
            "---\ndisable-model-invocation: true\n---\nhello"
        );
        // A byte-order mark stays in front.
        assert_eq!(
            set_disable_model_invocation("\u{feff}hello", true, false).unwrap(),
            "\u{feff}---\ndisable-model-invocation: true\n---\nhello"
        );
    }

    #[test]
    fn enabling_a_missing_key_is_a_no_op() {
        assert_eq!(set_disable_model_invocation("hello", false, false).unwrap(), "hello");
    }

    #[test]
    fn inserts_at_the_top_of_an_existing_block() {
        assert_eq!(
            set_disable_model_invocation("---\nname: x\n---\nbody", true, false).unwrap(),
            "---\ndisable-model-invocation: true\nname: x\n---\nbody"
        );
        // The opening fence's own line break is reused (CRLF here).
        assert_eq!(
            set_disable_model_invocation("---\r\nname: x\r\n---\r\nbody", true, false).unwrap(),
            "---\r\ndisable-model-invocation: true\r\nname: x\r\n---\r\nbody"
        );
    }

    #[test]
    fn updates_the_key_in_place() {
        let updated = set_disable_model_invocation(
            "---\nname: x\ndisable-model-invocation: false\n---\nbody",
            true,
            true,
        )
        .unwrap();
        assert_eq!(updated, "---\nname: x\ndisable-model-invocation: true\n---\nbody");
        // A quoted key keeps its spelling.
        assert_eq!(
            set_disable_model_invocation("---\n'disable-model-invocation': false\n---\n", true, true)
                .unwrap(),
            "---\n'disable-model-invocation': true\n---\n"
        );
        // A multi-line value's continuation lines go with the key.
        assert_eq!(
            set_disable_model_invocation(
                "---\ndisable-model-invocation:\n  - a\n  - b\nname: x\n---\nbody",
                true,
                true
            )
            .unwrap(),
            "---\ndisable-model-invocation: true\nname: x\n---\nbody"
        );
    }

    #[test]
    fn removes_the_key_and_its_line() {
        let removed = set_disable_model_invocation(
            "---\nname: x\ndisable-model-invocation: true\n---\nbody",
            false,
            true,
        )
        .unwrap();
        assert_eq!(removed, "---\nname: x\n---\nbody");
        // The key on the first body line keeps the fence's line break only.
        let removed =
            set_disable_model_invocation("---\ndisable-model-invocation: true\nname: x\n---\n", false, true)
                .unwrap();
        assert_eq!(removed, "---\nname: x\n---\n");
    }

    #[test]
    fn unsupported_formatting_is_reported() {
        assert!(set_disable_model_invocation("---\nname: x\n---\n", false, true).is_err());
        assert!(set_disable_model_invocation("---\n---\n", false, true).is_err());
        // A scalar root cannot take a key.
        assert!(set_disable_model_invocation("---\nhello\n---\n", true, false).is_err());
        // A fence with no closing line has no block.
        assert!(set_disable_model_invocation("---", true, false).is_err());
    }

    #[test]
    fn block_bounds_match_the_fence_lines() {
        let block = find_frontmatter_block("---\nname: x\n---\nbody").unwrap();
        assert_eq!(block.opening_end, 4);
        assert_eq!(block.closing_start, 12);
        assert_eq!(block.newline, "\n");
        assert_eq!(find_frontmatter_block("---\nname: x\n"), None);
        assert!(starts_with_frontmatter_fence("\u{feff}---\n"));
        assert!(!starts_with_frontmatter_fence("body\n---\n"));
    }
}

#[cfg(test)]
mod skill_frontmatter_depth_tests {
    use super::*;

    #[test]
    fn root_indent_accepts_spaces_before_colon_and_rejects_scalars() {
        assert_eq!(root_indent("name : x\n").unwrap(), "");
        assert_eq!(root_indent("  name: x\n").unwrap(), "  ");
        // Comments and blank lines before the first key are skipped.
        assert_eq!(root_indent("\n# comment\n\t# c2\nkey: v").unwrap(), "\t");
        // A colon without following whitespace is a scalar root.
        assert!(root_indent("http://example.com\n").is_err());
        assert!(root_indent("name:x\n").is_err());
        // Flow mappings and scalars are unsupported.
        assert!(root_indent("{a: 1}\n").is_err());
        assert!(root_indent("[a, b]\n").is_err());
        assert!(root_indent("hello\n").is_err());
        // Empty/comment-only frontmatter is the empty mapping indent.
        assert_eq!(root_indent("\n# only comment\n").unwrap(), "");
    }

    #[test]
    fn quoted_keys_and_inline_comments_are_replaced_with_true() {
        assert_eq!(
            set_disable_model_invocation(
                "---\n\"disable-model-invocation\"  : false # comment\n---\n",
                true,
                true
            )
            .unwrap(),
            "---\n\"disable-model-invocation\"  : true\n---\n"
        );
        assert_eq!(
            set_disable_model_invocation(
                "---\nname : x\n---\n",
                true,
                false
            )
            .unwrap(),
            "---\ndisable-model-invocation: true\nname : x\n---\n"
        );
    }

    #[test]
    fn crlf_frontmatter_and_blank_line_continuations_are_handled() {
        let removed = set_disable_model_invocation(
            "---\r\nname: x\r\ndisable-model-invocation: true\r\nother: y\r\n---\r\nbody",
            false,
            true,
        )
        .unwrap();
        assert_eq!(
            removed,
            "---\r\nname: x\r\nother: y\r\n---\r\nbody"
        );
        // Continuation with a blank line between is part of the key's region.
        let updated = set_disable_model_invocation(
            "---\nname: x\ndisable-model-invocation:\n\n  - a\nnext: y\n---\n",
            true,
            true,
        )
        .unwrap();
        assert_eq!(
            updated,
            "---\nname: x\ndisable-model-invocation: true\nnext: y\n---\n"
        );
    }

    #[test]
    fn a_body_line_mentioning_the_key_is_never_edited() {
        let content = "---\nname: x\n---\ndisable-model-invocation: true\n";
        assert_eq!(
            set_disable_model_invocation(content, true, false).unwrap(),
            "---\ndisable-model-invocation: true\nname: x\n---\ndisable-model-invocation: true\n"
        );
    }

    #[test]
    fn find_block_requires_opening_fence_newline() {
        assert!(find_frontmatter_block("---").is_none());
        assert!(find_frontmatter_block("----\nname: x\n---").is_none());
        let block = find_frontmatter_block("\u{feff}---\r\nname: x\r\n---\r\nbody").unwrap();
        assert_eq!(block.newline, "\r\n");
        assert_eq!(block.opening_end, 8);
    }
}
