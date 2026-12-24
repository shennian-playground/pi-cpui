//! Translated from pi-web lib/session-fork-name.ts, function by function.
//!
//! The name the sidebar's Fork gives its copy: the title the sidebar shows for the
//! source plus a short random suffix ("PR#1030 状态栏命令按钮 · 3f9a"), so the copy
//! and its source can be told apart in the tree. Client-safe: the copy's row and
//! the Fork's toast split the suffix off, so their one-line ellipsis cuts the title
//! before it and never the suffix.

use crate::lib::slash_display::skill_expansion_to_command;

/// Code points of the source's title kept: a name, not a whole first message.
pub const FORK_NAME_BASE_MAX: usize = 40;

/// The separator a Fork's suffix starts with.
pub const FORK_SUFFIX_SEPARATOR: &str = " · ";

/// A Fork's suffix at the end of a name: the separator and 4 lowercase hex digits.
/// `Some(index)` is the byte index of the separator (`FORK_SUFFIX_RE.exec(name)`
/// without its `$`-anchored match object).
pub fn fork_suffix_start(name: &str) -> Option<usize> {
    let suffix_len = FORK_SUFFIX_SEPARATOR.len() + 4;
    if name.len() < suffix_len {
        return None;
    }
    let start = name.len() - suffix_len;
    if !name.is_char_boundary(start) || !name[start..].starts_with(FORK_SUFFIX_SEPARATOR) {
        return None;
    }
    let digits = &name[start + FORK_SUFFIX_SEPARATOR.len()..];
    if digits
        .bytes()
        .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        && digits.len() == 4
    {
        Some(start)
    } else {
        None
    }
}

/// `sessionDisplayTitle()`: a session's title — its stored name, else its first
/// user message with an SDK skill expansion shown as the `/skill:name` command,
/// else its id.
pub fn session_display_title(id: &str, name: Option<&str>, first_message: &str) -> String {
    if let Some(name) = name {
        if !name.is_empty() {
            return name.to_string();
        }
    }
    let title = match skill_expansion_to_command(first_message) {
        Some(command) => command,
        None => first_message.to_string(),
    };
    if !title.is_empty() {
        return title;
    }
    id.chars().take(12).collect()
}

/// `shortenToCodePoints()`: `text` cut to at most `max` code points, the last an
/// ellipsis; a surrogate pair is never split (`Array.from` counts code points).
pub fn shorten_to_code_points(text: &str, max: usize) -> String {
    let points: Vec<char> = text.chars().collect();
    if points.len() <= max {
        return text.to_string();
    }
    let kept: String = points
        .iter()
        .take(max.saturating_sub(1))
        .collect::<String>();
    format!("{}…", kept.trim_end())
}

/// `forkSessionName()`: the copy's name — `source_title` on one line, cut to
/// `FORK_NAME_BASE_MAX` code points, then " · " and `suffix`. An earlier Fork's
/// suffix is dropped first, so forks of forks do not stack them; only when the
/// source is itself a fork (`source_is_fork`, a header `parentSession`), so a
/// session its user named "Weekly sync · 2024" keeps its whole name.
pub fn fork_session_name(source_title: &str, suffix: &str, source_is_fork: bool) -> String {
    let mut base = collapse_whitespace(source_title).trim().to_string();
    if source_is_fork {
        if let Some(start) = fork_suffix_start(&base) {
            base = base[..start].trim_end().to_string();
        }
    }
    let base = shorten_to_code_points(&base, FORK_NAME_BASE_MAX);
    if base.is_empty() {
        suffix.to_string()
    } else {
        format!("{}{}{}", base, FORK_SUFFIX_SEPARATOR, suffix)
    }
}

/// `title.replace(/\s+/g, " ")`.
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

/// `splitForkSuffix()`: a name split before its Fork suffix — `base`, which a
/// one-line view may cut, and `suffix` (" · 3f9a", separator included), which it
/// keeps in view. `None` when the name does not end in one or is nothing but one.
pub fn split_fork_suffix(name: &str) -> Option<(String, String)> {
    let start = fork_suffix_start(name)?;
    if start == 0 {
        return None;
    }
    Some((name[..start].to_string(), name[start..].to_string()))
}

/// `splitBeforeForkSuffix()`: a message naming a fork (the Fork's toast) split
/// before the name's suffix — `head`, which a one-line view may cut, and `tail`,
/// the suffix and what follows it in the message (a closing quote), which it keeps
/// in view. `None` when `name` has no suffix or `message` does not contain it.
pub fn split_before_fork_suffix(message: &str, name: &str) -> Option<(String, String)> {
    let (_, suffix) = split_fork_suffix(name)?;
    let at = message.rfind(&suffix)?;
    if at == 0 {
        return None;
    }
    Some((message[..at].to_string(), message[at..].to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fork_name_is_the_title_plus_a_suffix() {
        assert_eq!(fork_session_name("Weekly sync", "3f9a", false), "Weekly sync · 3f9a");
        // Whitespace collapses to one line.
        assert_eq!(fork_session_name("Weekly\n sync", "3f9a", false), "Weekly sync · 3f9a");
        assert_eq!(fork_session_name("  ", "3f9a", false), "3f9a");
    }

    #[test]
    fn a_forks_own_suffix_is_dropped_only_when_the_source_is_a_fork() {
        assert_eq!(
            fork_session_name("Weekly sync · 3f9a", "ab12", true),
            "Weekly sync · ab12"
        );
        // A session its user named like a fork keeps its whole name.
        assert_eq!(
            fork_session_name("Weekly sync · 3f9a", "ab12", false),
            "Weekly sync · 3f9a · ab12"
        );
        // Only a real suffix (` · ` + 4 lowercase hex) is dropped.
        assert_eq!(
            fork_session_name("Weekly sync · 3F9A", "ab12", true),
            "Weekly sync · 3F9A · ab12"
        );
    }

    #[test]
    fn the_base_is_cut_to_forty_code_points() {
        let long = "x".repeat(50);
        let name = fork_session_name(&long, "3f9a", false);
        assert_eq!(name.chars().count(), FORK_NAME_BASE_MAX + FORK_SUFFIX_SEPARATOR.chars().count() + 4);
        assert!(name.starts_with(&"x".repeat(39)));
        assert!(name.contains("… · 3f9a"));
        // A surrogate pair is never split.
        let emoji = "😀".repeat(45);
        let name = fork_session_name(&emoji, "3f9a", false);
        assert!(name.starts_with(&"😀".repeat(39)));
        assert_eq!(shorten_to_code_points("abc", 5), "abc");
        assert_eq!(shorten_to_code_points("abcdef", 3), "ab…");
    }

    #[test]
    fn a_display_title_prefers_name_then_first_message_then_id() {
        assert_eq!(
            session_display_title("550e8400-e29b-41d4-a716-446655440000", Some("Named"), "hello"),
            "Named"
        );
        assert_eq!(
            session_display_title("550e8400-e29b-41d4-a716-446655440000", None, "hello"),
            "hello"
        );
        assert_eq!(
            session_display_title("550e8400-e29b-41d4-a716-446655440000", Some(""), ""),
            "550e8400-e29"
        );
        let expansion = "<skill name=\"docx\" location=\"/skills/docx\">\nReferences are relative to /skills/docx.\n\nbody\n</skill>\n\nmake a doc";
        assert_eq!(
            session_display_title("id", None, expansion),
            "/skill:docx make a doc"
        );
    }

    #[test]
    fn the_suffix_is_split_off_for_a_one_line_view() {
        assert_eq!(
            split_fork_suffix("Weekly sync · 3f9a"),
            Some(("Weekly sync".to_string(), " · 3f9a".to_string()))
        );
        assert_eq!(split_fork_suffix("Weekly sync"), None);
        assert_eq!(split_fork_suffix(" · 3f9a"), None);
        assert_eq!(split_fork_suffix("Weekly sync · 3F9A"), None);
        assert_eq!(
            split_before_fork_suffix("Forked \"Weekly sync · 3f9a\".", "Weekly sync · 3f9a"),
            Some(("Forked \"Weekly sync".to_string(), " · 3f9a\".".to_string()))
        );
        assert_eq!(split_before_fork_suffix("nothing here", "Weekly sync · 3f9a"), None);
        assert_eq!(split_before_fork_suffix("Weekly sync · 3f9a", "no suffix"), None);
    }
}
