//! Translated from pi-web components/SessionReferenceBlock.tsx (block core).
//!
//! One quoted session inside a sent message (the `#` reference the server
//! expanded, lib/session-reference.ts): a single line by default — title,
//! message count, a link to that session — expanding to the text the model
//! actually read. Quoting a long conversation must not push the rest of the
//! transcript off the screen, so it starts collapsed (#1716). The tooltip names
//! the project and when the session last changed, and the line says how many
//! messages the quote left out, so an incomplete quote never reads as the whole
//! conversation.

/// The component's name.
pub const SESSION_REFERENCE_BLOCK_COMPONENT: &str = "SessionReferenceBlock";

/// The i18n keys the block renders.
pub const SESSION_REFERENCE_KEY_SESSION: &str = "chat.referencedSession";
pub const SESSION_REFERENCE_KEY_MESSAGES: &str = "chat.referencedMessages";
pub const SESSION_REFERENCE_KEY_OMITTED: &str = "chat.referencedOmitted";

/// The id prefix length used when the quote has no title.
pub const SESSION_REFERENCE_ID_PREFIX: usize = 8;

/// The tooltip separator.
pub const SESSION_REFERENCE_TOOLTIP_SEPARATOR: &str = " · ";

/// The title's link style.
pub const SESSION_REFERENCE_LINK_COLOR: &str = "var(--accent)";
pub const SESSION_REFERENCE_LINK_DECORATION: &str = "none";

/// The body's style: `whiteSpace: "pre-wrap"`.
pub const SESSION_REFERENCE_BODY_WHITE_SPACE: &str = "pre-wrap";

/// The title line: `reference.title.trim() || reference.id.slice(0, 8)`.
pub fn session_reference_title(title: &str, id: &str) -> String {
    let trimmed = title.trim();
    if !trimmed.is_empty() {
        return trimmed.to_string();
    }
    id.chars().take(SESSION_REFERENCE_ID_PREFIX).collect()
}

/// `reference.messages === null ? "" : t("chat.referencedMessages", { count })`
/// — None is the JS `null`, meaning the quote does not say how many messages it
/// has.
pub fn session_reference_count_label(messages: Option<i64>) -> Option<(&'static str, i64)> {
    messages.map(|count| (SESSION_REFERENCE_KEY_MESSAGES, count))
}

/// `reference.cwd ? reference.cwd.split(/[\\/]/).pop() ?? "" : ""` — the
/// folder's own name, whichever separator the path uses.
pub fn session_reference_project(cwd: Option<&str>) -> String {
    match cwd {
        Some(cwd) if !cwd.is_empty() => cwd
            .split(['\\', '/'])
            .next_back()
            .unwrap_or("")
            .to_string(),
        _ => String::new(),
    }
}

/// `[project, updated].filter(Boolean).join(" · ") || reference.path ||
/// reference.id`.
pub fn session_reference_tooltip(
    project: &str,
    updated: &str,
    path: Option<&str>,
    id: &str,
) -> String {
    let joined = [project, updated]
        .iter()
        .filter(|value| !value.is_empty())
        .copied()
        .collect::<Vec<&str>>()
        .join(SESSION_REFERENCE_TOOLTIP_SEPARATOR);
    if !joined.is_empty() {
        return joined;
    }
    match path {
        Some(path) if !path.is_empty() => path.to_string(),
        _ => id.to_string(),
    }
}

/// `reference.omitted > 0` — the line says how many messages the quote left out.
pub fn session_reference_shows_omitted(omitted: i64) -> bool {
    omitted > 0
}

/// A plain click opens the session here, as its sidebar row does; Ctrl/Cmd-click,
/// middle-click and the rest stay the browser's (`isPlainActivation`,
/// lib/session-links.ts).
pub fn session_reference_opens_here(plain_activation: bool) -> bool {
    plain_activation
}

// TODO(untranslated): the JSX tree, `useI18n`, `formatShortRelativeTime`
// (lib/i18n/format.ts), `sessionDeepLink`/`isPlainActivation`
// (lib/session-links.ts) and `ExpandableBlock` — React rendering is not
// translated here.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_reference_block_matches_source() {
        assert_eq!(SESSION_REFERENCE_BLOCK_COMPONENT, "SessionReferenceBlock");
    }
    #[test]
    fn titles() {
        assert_eq!(session_reference_title("  A chat  ", "0123456789"), "A chat");
        assert_eq!(session_reference_title("   ", "0123456789"), "01234567");
        assert_eq!(session_reference_title("", "abc"), "abc");
    }
    #[test]
    fn counts() {
        assert_eq!(session_reference_count_label(None), None);
        assert_eq!(
            session_reference_count_label(Some(3)),
            Some(("chat.referencedMessages", 3))
        );
        assert_eq!(session_reference_count_label(Some(0)), Some(("chat.referencedMessages", 0)));
        assert!(session_reference_shows_omitted(1));
        assert!(!session_reference_shows_omitted(0));
    }
    #[test]
    fn project_names() {
        assert_eq!(session_reference_project(Some("/home/u/project")), "project");
        assert_eq!(session_reference_project(Some("C:\\work\\repo")), "repo");
        assert_eq!(session_reference_project(Some("")), "");
        assert_eq!(session_reference_project(None), "");
    }
    #[test]
    fn tooltips() {
        assert_eq!(
            session_reference_tooltip("project", "2m", Some("/p/f"), "id"),
            "project · 2m"
        );
        assert_eq!(session_reference_tooltip("project", "", Some("/p/f"), "id"), "project");
        assert_eq!(session_reference_tooltip("", "", Some("/p/f"), "id"), "/p/f");
        assert_eq!(session_reference_tooltip("", "", None, "id"), "id");
        assert!(session_reference_opens_here(true));
        assert!(!session_reference_opens_here(false));
        assert_eq!(SESSION_REFERENCE_BODY_WHITE_SPACE, "pre-wrap");
        assert_eq!(SESSION_REFERENCE_LINK_COLOR, "var(--accent)");
        assert_eq!(SESSION_REFERENCE_KEY_SESSION, "chat.referencedSession");
        assert_eq!(SESSION_REFERENCE_KEY_OMITTED, "chat.referencedOmitted");
    }
}
