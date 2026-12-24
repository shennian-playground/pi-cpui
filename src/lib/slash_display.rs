//! Translated from pi-web lib/slash-display.ts, function by function: the
//! display-only restoration for the exact envelope emitted by pi's
//! `_expandSkillCommand` (the expanded text remains the stored session input).
//! The source's regex is
//! `/^<skill name="([^"\n]+)" location="([^"\n]+)">\nReferences are relative to [^\n]+\.\n\n([\s\S]*)\n<\/skill>(?:\n\n([\s\S]+))?$/`
//! — the opening envelope, the matching base-directory reference line, a
//! greedy body capture (so the final closing tag wins when a skill body
//! contains an example `</skill>`), the closing tag, and an optional
//! two-newline arguments suffix (at least one character).
//! `skillExpansionToCommand(text)` — no match → null; else args present →
//! `/skill:<name> <args>`, else `/skill:<name>`.
//! `parseSkillExpansion(text)` — `SkillExpansion` with `name`, `content` =
//! `text.slice(text.indexOf("\n") + 1, text.length - tail)` where `tail` is
//! `"\n</skill>".length` (10) without args or `"\n</skill>\n\n".length +
//! args.length` (12 + args length) with them, and `args` (empty when none);
//! no match → null.

pub const MODULE: &str = "lib/slash-display.ts";

/// The envelope's opening prefix: `<skill name="`.
pub const SKILL_TAG_PREFIX: &str = "<skill name=\"";
/// The attribute between name and location: `" location="`.
pub const LOCATION_ATTRIBUTE: &str = "\" location=\"";
/// The end of the opening tag plus the reference line's start:
/// `">\nReferences are relative to `.
pub const ENVELOPE_BODY_PREFIX: &str = "\">\nReferences are relative to ";
/// The closing tag.
pub const SKILL_CLOSE_TAG: &str = "\n</skill>";
/// The two newlines separating the closing tag from the arguments.
pub const ARGS_SEPARATOR: &str = "\n\n";

/// The lengths the content slice uses: the closing tag, and the closing tag
/// plus the two-newline separator.
pub const CLOSE_TAG_LEN: usize = 9;
pub const CLOSE_TAG_AND_SEPARATOR_LEN: usize = 11;

/// A complete SDK skill expansion read apart: the skill's name, the text
/// inside the envelope (the reference line and the skill body) and the
/// arguments after it (empty when none).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillExpansion {
    pub name: String,
    pub content: String,
    pub args: String,
}

/// The regex's capture groups: `(name, location, body, args)`.
#[derive(Debug, Clone, PartialEq, Eq)]
struct EnvelopeMatch {
    name: String,
    location: String,
    body: String,
    args: Option<String>,
}

/// A name or location attribute: `[^"\n]+`.
fn valid_attribute(value: &str) -> Option<(String, &str)> {
    let end = value.find(['"', '\n'])?;
    if value.as_bytes()[end] != b'"' || end == 0 {
        return None;
    }
    Some((value[..end].to_string(), &value[end..]))
}

fn match_envelope(text: &str) -> Option<EnvelopeMatch> {
    let rest = text.strip_prefix(SKILL_TAG_PREFIX)?;
    let (name, rest) = valid_attribute(rest)?;
    let rest = rest.strip_prefix(LOCATION_ATTRIBUTE)?;
    let (location, rest) = valid_attribute(rest)?;
    let rest = rest.strip_prefix(ENVELOPE_BODY_PREFIX)?;
    // The reference line: `[^\n]+\.\n\n`. `[^\n]+` is greedy, so the dot it
    // must end on is the last one before the blank line.
    let line_end = rest.find('\n')?;
    let reference_line = &rest[..line_end];
    // The line must end with `.` and be followed by `\n\n`.
    let after_line = &rest[line_end..];
    if !reference_line.ends_with('.') || !after_line.starts_with("\n\n") {
        return None;
    }
    let body_and_close = &after_line[2..];
    // The body capture is greedy and the anchor is the end of the text: try
    // the last closing tag first, then earlier ones.
    let mut search_end = body_and_close.len();
    loop {
        let close_index = body_and_close[..search_end].rfind(SKILL_CLOSE_TAG)?;
        let body = &body_and_close[..close_index];
        let tail = &body_and_close[close_index + SKILL_CLOSE_TAG.len()..];
        let args = if tail.is_empty() {
            Some(None)
        } else if let Some(rest) = tail.strip_prefix(ARGS_SEPARATOR) {
            if rest.is_empty() {
                // `[\s\S]+` needs at least one character.
                None
            } else {
                Some(Some(rest.to_string()))
            }
        } else {
            None
        };
        if let Some(args) = args {
            return Some(EnvelopeMatch {
                name,
                location,
                body: body.to_string(),
                args,
            });
        }
        if close_index == 0 {
            return None;
        }
        search_end = close_index;
    }
}

/// `skillExpansionToCommand(text)`: the compact `/skill:<name> [args]` form,
/// or null when the text is not a complete expansion.
pub fn skill_expansion_to_command(text: &str) -> Option<String> {
    let matched = match_envelope(text)?;
    Some(match matched.args {
        Some(args) => format!("/skill:{} {args}", matched.name),
        None => format!("/skill:{}", matched.name),
    })
}

/// `parseSkillExpansion(text)`: the expansion read apart, or null.
pub fn parse_skill_expansion(text: &str) -> Option<SkillExpansion> {
    let matched = match_envelope(text)?;
    let _ = &matched.location;
    let (tail, args) = match &matched.args {
        Some(args) => (CLOSE_TAG_AND_SEPARATOR_LEN + args.len(), args.clone()),
        None => (CLOSE_TAG_LEN, String::new()),
    };
    let newline_index = text.find('\n')?;
    let start = newline_index + 1;
    let end = text.len().checked_sub(tail)?;
    let content = if start <= end {
        text[start..end].to_string()
    } else {
        String::new()
    };
    Some(SkillExpansion {
        name: matched.name,
        content,
        args,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expansion(name: &str, body: &str, args: Option<&str>) -> String {
        let mut text = format!(
            "<skill name=\"{name}\" location=\"/skills/{name}/SKILL.md\">\nReferences are relative to /skills/{name}.\n\n{body}\n</skill>"
        );
        if let Some(args) = args {
            text.push_str("\n\n");
            text.push_str(args);
        }
        text
    }

    #[test]
    fn the_lengths_match_source() {
        assert_eq!("\n</skill>".len(), CLOSE_TAG_LEN);
        assert_eq!("\n</skill>\n\n".len(), CLOSE_TAG_AND_SEPARATOR_LEN);
        assert_eq!(CLOSE_TAG_LEN, 9);
        assert_eq!(CLOSE_TAG_AND_SEPARATOR_LEN, 11);
    }

    #[test]
    fn a_complete_expansion_restores_its_command() {
        let text = expansion("deploy", "Step one.\nStep two.", None);
        assert_eq!(
            skill_expansion_to_command(&text).as_deref(),
            Some("/skill:deploy")
        );
        let text = expansion("deploy", "Step one.", Some("--prod now"));
        assert_eq!(
            skill_expansion_to_command(&text).as_deref(),
            Some("/skill:deploy --prod now")
        );
    }

    #[test]
    fn ordinary_text_with_a_skill_looking_tag_is_not_collapsed() {
        // No opening envelope at all.
        assert_eq!(skill_expansion_to_command("plain text"), None);
        // A missing reference line.
        let text = "<skill name=\"a\" location=\"/l\">\nHello\n</skill>";
        assert_eq!(skill_expansion_to_command(text), None);
        // No closing tag.
        let text = "<skill name=\"a\" location=\"/l\">\nReferences are relative to /l.\n\nbody";
        assert_eq!(skill_expansion_to_command(text), None);
        // A name with a newline breaks the envelope.
        let text = "<skill name=\"a\nb\" location=\"/l\">\nReferences are relative to /l.\n\nbody\n</skill>";
        assert_eq!(skill_expansion_to_command(text), None);
    }

    #[test]
    fn the_greedy_body_lets_the_final_closing_tag_win() {
        let text = expansion("demo", "example:\n</skill>\nmore body", Some("arg"));
        let parsed = parse_skill_expansion(&text).unwrap();
        assert_eq!(parsed.name, "demo");
        // The body keeps the inner example closing tag.
        assert!(parsed.content.contains("</skill>"));
        assert_eq!(parsed.args, "arg");
        assert_eq!(
            skill_expansion_to_command(&text).as_deref(),
            Some("/skill:demo arg")
        );
    }

    #[test]
    fn the_parsed_content_is_the_reference_line_and_body() {
        let text = expansion("deploy", "Step one.\nStep two.", None);
        let parsed = parse_skill_expansion(&text).unwrap();
        assert_eq!(parsed.name, "deploy");
        // The content begins at the line after the opening tag: the reference
        // line, the blank line and the body.
        assert_eq!(
            parsed.content,
            "References are relative to /skills/deploy.\n\nStep one.\nStep two."
        );
        assert_eq!(parsed.args, "");

        // With args: the content stops before the separator, the args after it.
        let text = expansion("deploy", "Step one.", Some("one two"));
        let parsed = parse_skill_expansion(&text).unwrap();
        assert_eq!(
            parsed.content,
            "References are relative to /skills/deploy.\n\nStep one."
        );
        assert_eq!(parsed.args, "one two");
    }

    #[test]
    fn a_trailing_separator_without_args_does_not_match() {
        // `(?:\n\n([\s\S]+))?` needs at least one character after the blank
        // line, so this text does not match at all.
        let text = format!("{}\n\n", expansion("deploy", "body", None));
        assert_eq!(skill_expansion_to_command(&text), None);
        assert_eq!(parse_skill_expansion(&text), None);
    }
}
