//! Translated from pi-web lib/session-reference-target.ts, function by
//! function.
//!
//! A `#` session reference as the composer holds it. The compact
//! `[title](#session:<uuid>)` token is written into the message only when it is
//! sent, so the textarea keeps the user's own words and the reference shows as a
//! removable chip beside the attachments (#1716). The server turns each token
//! into a `<session-reference>` block at send time (lib/session-reference.ts).

/// `interface SessionReferenceTarget`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SessionReferenceTarget {
    pub id: String,
    /// The session's title when it was picked: the token's link text.
    pub title: String,
    /// Its project folder, for the chip's tooltip.
    pub cwd: Option<String>,
    /// Its last update, ISO, for the chip's tooltip.
    pub modified: Option<String>,
}

/// One message quotes at most this many sessions.
pub const MAX_SESSION_REFERENCES: usize = 8;

/// `referenceTitle()`: the title on one line, or the id's start when the session
/// has none. An unnamed session's title is its first message, which may span
/// lines; the token's link text cannot (`SESSION_REFERENCE_TOKEN_RE`), so a line
/// break there would leave the token unexpanded.
pub fn reference_title(target: &SessionReferenceTarget) -> String {
    let collapsed = collapse_whitespace(&target.title);
    let trimmed = collapsed.trim();
    if trimmed.is_empty() {
        target.id.chars().take(8).collect()
    } else {
        trimmed.to_string()
    }
}

/// `title.replace(/\s+/g, " ")`: every run of whitespace becomes one space.
fn collapse_whitespace(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut in_run = false;
    for ch in value.chars() {
        if ch.is_whitespace() {
            if !in_run {
                out.push(' ');
                in_run = true;
            }
        } else {
            out.push(ch);
            in_run = false;
        }
    }
    out
}

/// `sessionReferenceToken()`: brackets and backticks in the title become spaces —
/// a `]` in the link text would end the token early, and an odd backtick opens an
/// inline code span that would keep the token after it unexpanded.
pub fn session_reference_token(target: &SessionReferenceTarget) -> String {
    let title: String = reference_title(target)
        .chars()
        .map(|ch| {
            if matches!(ch, '[' | ']' | '`') {
                ' '
            } else {
                ch
            }
        })
        .collect();
    format!("[{}](#session:{})", title, target.id)
}

/// `sessionReferenceTokens()`: every reference's token, one per line; empty when
/// there are none.
pub fn session_reference_tokens(targets: &[SessionReferenceTarget]) -> String {
    targets
        .iter()
        .map(session_reference_token)
        .collect::<Vec<String>>()
        .join("\n")
}

/// `withSessionReferences()`: the message as sent — the user's text, then the
/// tokens the server expands. A bare slash command (`/skill:docx`) takes them
/// after a space: pi reads a skill's or an extension command's name up to the
/// first space (`_expandSkillCommand()`), so after a blank line the name would run
/// into the quoted block and the command would go out unexpanded.
pub fn with_session_references(text: &str, targets: &[SessionReferenceTarget]) -> String {
    let tokens = session_reference_tokens(targets);
    if tokens.is_empty() {
        return text.to_string();
    }
    let body = text.trim_end();
    if body.is_empty() {
        return tokens;
    }
    // `/^\/\S+$/`: a bare command, no whitespace anywhere after the slash.
    let bare_command = body.starts_with('/')
        && body.len() > 1
        && !body.chars().any(char::is_whitespace);
    if bare_command {
        format!("{} {}", body, tokens)
    } else {
        format!("{}\n\n{}", body, tokens)
    }
}

/// `canAddSessionReference()`: whether `id` may join the list — the same session
/// twice would quote it twice.
pub fn can_add_session_reference(targets: &[SessionReferenceTarget], id: &str) -> bool {
    targets.len() < MAX_SESSION_REFERENCES && !targets.iter().any(|target| target.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(id: &str, title: &str) -> SessionReferenceTarget {
        SessionReferenceTarget {
            id: id.to_string(),
            title: title.to_string(),
            cwd: None,
            modified: None,
        }
    }

    #[test]
    fn the_title_is_one_line_or_the_ids_start() {
        assert_eq!(reference_title(&target("abc", "Fix  the\nbug")), "Fix the bug");
        assert_eq!(reference_title(&target("abcdefghij", "   ")), "abcdefgh");
        assert_eq!(reference_title(&target("abc", "  padded  ")), "padded");
        assert_eq!(reference_title(&target("short", "")), "short");
    }

    #[test]
    fn brackets_and_backticks_in_the_title_become_spaces() {
        assert_eq!(
            session_reference_token(&target("550e8400-e29b-41d4-a716-446655440000", "a [b] `c`")),
            "[a  b   c ](#session:550e8400-e29b-41d4-a716-446655440000)"
        );
        assert_eq!(session_reference_token(&target("id", "Plain")), "[Plain](#session:id)");
    }

    #[test]
    fn tokens_are_one_per_line_and_empty_for_none() {
        let targets = vec![target("a", "One"), target("b", "Two")];
        assert_eq!(session_reference_tokens(&targets), "[One](#session:a)\n[Two](#session:b)");
        assert_eq!(session_reference_tokens(&[]), "");
    }

    #[test]
    fn the_message_gets_its_tokens_after_the_text() {
        let targets = vec![target("a", "One")];
        assert_eq!(with_session_references("hello", &targets), "hello\n\n[One](#session:a)");
        assert_eq!(with_session_references("  ", &targets), "[One](#session:a)");
        assert_eq!(with_session_references("hello  ", &targets), "hello\n\n[One](#session:a)");
        // A bare slash command takes them after one space.
        assert_eq!(with_session_references("/skill:docx", &targets), "/skill:docx [One](#session:a)");
        assert_eq!(with_session_references("/a b", &targets), "/a b\n\n[One](#session:a)");
        assert_eq!(with_session_references("hello", &[]), "hello");
    }

    #[test]
    fn a_reference_joins_once_and_at_most_eight() {
        let mut targets = Vec::new();
        assert!(can_add_session_reference(&targets, "a"));
        targets.push(target("a", "A"));
        assert!(!can_add_session_reference(&targets, "a"));
        for index in 0..MAX_SESSION_REFERENCES - 1 {
            targets.push(target(&format!("s{}", index), "x"));
        }
        assert_eq!(targets.len(), MAX_SESSION_REFERENCES);
        assert!(!can_add_session_reference(&targets, "new"));
        assert_eq!(MAX_SESSION_REFERENCES, 8);
    }
}
