//! Translated from pi-web `lib/mcp-json-error.ts`: what `JSON.parse` said about an `mcp.json`,
//! without the source text it quotes.
//!
//! Settings › MCP shows a file's parse error, the writer refuses with it, and the MCP host logs
//! what the SDK's `loadMcpConfig()` reports. The host cannot import `mcp-config-read`, whose
//! module chain leads back to it, so the rule lives here, with no imports.
//!
//! V8's message for an unexpected token quotes the source around it instead of giving a
//! position: the whole text when it is shorter than 21 characters, else up to 10 characters on
//! either side, with `...` where it was cut.

pub const MODULE: &str = "lib/mcp-json-error.ts";

pub const TOKEN_CONTEXT: usize = 10;

/// `errorMessage(error)`: an `Error`'s message, else the value as a string.
pub fn error_message(error: &str) -> &str {
    error
}

/// Where V8's quoted context puts the unexpected token in `text`, or `None` when it cannot be
/// told. `quoted` is the snippet the message quotes: `..."` + source + `"...` when both ends
/// were cut.
pub fn unexpected_token_position(text: &str, token: char, quoted: &str) -> Option<usize> {
    let cut_before = quoted.starts_with("...\"");
    let cut_after = quoted.ends_with("\"...");
    let inner_start = if cut_before { 3 } else { 0 };
    let inner_end = if cut_after {
        quoted.len().saturating_sub(3)
    } else {
        quoted.len()
    };
    if inner_start > inner_end {
        return None;
    }
    let inner = &quoted[inner_start..inner_end];
    let inner_chars: Vec<char> = inner.chars().collect();
    if inner_chars.len() < 2 || inner_chars[0] != '"' || inner_chars[inner_chars.len() - 1] != '"' {
        return None;
    }
    // The whole text: V8 says nothing about where in it.
    if !cut_before && !cut_after {
        return None;
    }
    let context: String = inner_chars[1..inner_chars.len() - 1].iter().collect();
    let position = if !cut_before {
        if !text.starts_with(&context) {
            return None;
        }
        context.chars().count().checked_sub(TOKEN_CONTEXT)?
    } else if !cut_after {
        if !text.ends_with(&context) {
            return None;
        }
        text.chars().count() - context.chars().count() + TOKEN_CONTEXT
    } else {
        let text_chars: Vec<char> = text.chars().collect();
        let context_chars: Vec<char> = context.chars().collect();
        let mut position = find_chars(&text_chars, &context_chars, 0);
        while let Some(found) = position {
            if text_chars.get(found + TOKEN_CONTEXT).copied() == Some(token) {
                break;
            }
            position = find_chars(&text_chars, &context_chars, found + 1);
        }
        position? + TOKEN_CONTEXT
    };
    if text.chars().nth(position) == Some(token) {
        Some(position)
    } else {
        None
    }
}

fn find_chars(haystack: &[char], needle: &[char], from: usize) -> Option<usize> {
    if needle.is_empty() || needle.len() > haystack.len() || from > haystack.len() - needle.len() {
        return None;
    }
    (from..=haystack.len() - needle.len())
        .find(|start| haystack[*start..*start + needle.len()] == *needle)
}

/// `at position 62 (line 5 column 7)`, as V8 words the messages that give one.
pub fn describe_position(text: &str, position: usize) -> String {
    let before: String = text.chars().take(position).collect();
    let line = before.matches('\n').count() + 1;
    let column = match before.rfind('\n') {
        Some(index) => position - before[..index].chars().count() - 1,
        None => position,
    };
    format!("at position {position} (line {line} column {column})")
}

/// The parser's message without the source text it quotes. For an unexpected token V8 quotes up
/// to twenty characters around it, and that text is often a literal secret — a single-quoted
/// value is the usual mistake. The message keeps the token only when it is punctuation, never a
/// letter or a digit of a value, and gives the position the quote stood for. Messages that
/// already give a position quote nothing and are kept.
pub fn json_error_message(error: &str, text: &str) -> String {
    let message = error_message(error);
    if !message.contains('"') {
        return message.to_string();
    }
    let Some((token, quoted)) = unexpected_token(message) else {
        return "Not valid JSON".to_string();
    };
    let shown = if token.is_alphanumeric() {
        String::new()
    } else if is_punctuation_or_symbol(token) {
        format!(" '{token}'")
    } else {
        format!(" U+{:04X}", token as u32)
    };
    let position = unexpected_token_position(text, token, quoted);
    let where_ = match position {
        Some(position) => format!(" {}", describe_position(text, position)),
        None => String::new(),
    };
    format!("Unexpected token{shown} in JSON{where_}")
}

/// `^Unexpected token '([\s\S])', ([\s\S]*) is not valid JSON$`: the token, and the snippet after
/// it.
fn unexpected_token(message: &str) -> Option<(char, &str)> {
    const PREFIX: &str = "Unexpected token '";
    const MIDDLE: &str = "', ";
    const SUFFIX: &str = " is not valid JSON";
    let rest = message.strip_prefix(PREFIX)?;
    let token = rest.chars().next()?;
    let rest = &rest[token.len_utf8()..];
    let rest = rest.strip_prefix(MIDDLE)?;
    let quoted = rest.strip_suffix(SUFFIX)?;
    Some((token, quoted))
}

fn is_punctuation_or_symbol(token: char) -> bool {
    !token.is_alphanumeric() && !token.is_whitespace() && !token.is_control()
}

/// How V8 ends a parse error that quotes the source (`... is not valid JSON`).
pub fn quotes_source(message: &str) -> bool {
    message.ends_with("is not valid JSON")
}

/// One of `loadMcpConfig().errors`, safe to log. The SDK words a file it cannot parse as
/// `${path}: ${error.message}`, and V8's message for an unexpected token quotes up to twenty
/// characters around it, often part of a literal secret; such a message is reworded, keeping the
/// path. Everything else is kept as it is: the validator's messages name servers and fields,
/// never values, and a read error names the path and errno. `paths` are the files the SDK read,
/// which prefix its messages.
pub fn scrub_mcp_load_error(message: &str, paths: &[String]) -> String {
    let prefix = paths
        .iter()
        .map(|path| format!("{path}: "))
        .find(|candidate| message.starts_with(candidate.as_str()))
        .unwrap_or_default();
    let rest = &message[prefix.len()..];
    if quotes_source(rest) {
        format!("{prefix}{}", json_error_message(rest, ""))
    } else {
        message.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_message_without_quotes_is_kept() {
        assert_eq!(
            json_error_message("Unexpected end of JSON input", "{\"a\":"),
            "Unexpected end of JSON input"
        );
        assert_eq!(
            json_error_message(
                "Expected ',' or '}' after property value in JSON at position 3 (line 1 column 4)",
                "{}"
            ),
            "Expected ',' or '}' after property value in JSON at position 3 (line 1 column 4)"
        );
    }

    #[test]
    fn a_quoted_token_keeps_only_its_position() {
        let text = "{\n  \"mcpServers\": {\n    \"docs\": {\n      \"env\": {\n        \"TOKEN\": 'ghp_abcde'\n      }\n    }\n  }\n}";
        let token_position = text.find('\'').unwrap();
        assert_eq!(token_position, 66);
        let slice: String = text.chars().skip(token_position - 10).take(20).collect();
        let message = format!("Unexpected token ''', ...\"{slice}\"... is not valid JSON");
        let output = json_error_message(&message, text);
        assert_eq!(
            output,
            "Unexpected token ''' in JSON at position 66 (line 5 column 17)"
        );
        assert!(!output.contains("ghp_abcde"), "the secret is not quoted");
    }

    #[test]
    fn a_value_character_is_not_shown() {
        let output = json_error_message(
            "Unexpected token 'a', ...\"x\": 'abc'... is not valid JSON",
            "",
        );
        assert!(output.starts_with("Unexpected token in JSON"), "{output}");
        let output = json_error_message(
            "Unexpected token '\u{1}', ...\"x\": 'y'... is not valid JSON",
            "",
        );
        assert_eq!(output, "Unexpected token U+0001 in JSON");
    }

    #[test]
    fn a_message_that_quotes_no_context_has_no_position() {
        assert_eq!(
            json_error_message("Unexpected token ''', \"abc\" is not valid JSON", "abc"),
            "Unexpected token ''' in JSON"
        );
        assert_eq!(
            json_error_message("Something '\"x\"' else", "abc"),
            "Not valid JSON"
        );
    }

    #[test]
    fn the_context_of_a_cut_quote_is_found_in_the_text() {
        // Cut after only: the context starts the text, ten characters before the token.
        let text = "a0123456789";
        assert_eq!(
            json_error_message(
                "Unexpected token 'a', \"a012345678\"... is not valid JSON",
                text
            ),
            "Unexpected token in JSON at position 0 (line 1 column 0)",
            "a letter is never shown"
        );
        // Both cuts: the context is somewhere inside.
        let text = "prefix 0123456789a suffix";
        assert_eq!(
            json_error_message(
                "Unexpected token 'a', ...\"0123456789\"... is not valid JSON",
                text
            ),
            "Unexpected token in JSON at position 17 (line 1 column 17)"
        );
        // A context that does not end at the token tells nothing.
        assert_eq!(
            json_error_message(
                "Unexpected token 'a', ...\"0123456789\"... is not valid JSON",
                "prefix 0123456789x"
            ),
            "Unexpected token in JSON"
        );
    }

    #[test]
    fn a_position_counts_lines_from_one() {
        assert_eq!(
            describe_position("{}", 0),
            "at position 0 (line 1 column 0)"
        );
        assert_eq!(
            describe_position("{\n}", 2),
            "at position 2 (line 2 column 0)"
        );
        assert_eq!(
            describe_position("{\n  }", 4),
            "at position 4 (line 2 column 2)"
        );
    }

    #[test]
    fn a_load_error_keeps_its_path_and_loses_the_quoted_text() {
        let paths = [
            "/agent/mcp.json".to_string(),
            "/repo/.pi/mcp.json".to_string(),
        ];
        let message =
            "/agent/mcp.json: Unexpected token ''', ...\"TOKEN\": 'ghp'... is not valid JSON";
        let scrubbed = scrub_mcp_load_error(message, &paths);
        assert!(scrubbed.starts_with("/agent/mcp.json: Unexpected token ''' in JSON"));
        assert!(!scrubbed.contains("ghp"));

        let validator = "/agent/mcp.json: server \"docs\": command or url is required";
        assert_eq!(scrub_mcp_load_error(validator, &paths), validator);
        let unreadable = "/repo/.pi/mcp.json: EACCES: permission denied";
        assert_eq!(scrub_mcp_load_error(unreadable, &paths), unreadable);
        assert_eq!(
            scrub_mcp_load_error("is not valid JSON", &paths),
            "is not valid JSON",
            "a message that quotes nothing is kept as it is"
        );
    }
}
