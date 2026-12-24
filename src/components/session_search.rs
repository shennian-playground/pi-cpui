//! Translated from pi-web components/SessionSearch.tsx (search core).
//!
//! The sidebar's session search: a debounced query, a status line, and one row
//! per hit.

/// The component's name.
pub const SESSION_SEARCH_COMPONENT: &str = "SessionSearch";

/// The debounce before the request.
pub const SESSION_SEARCH_DEBOUNCE_MS: u64 = 300;

/// The endpoint the search asks.
pub const SESSION_SEARCH_ENDPOINT: &str = "/api/sessions/search";

/// The i18n keys the search renders.
pub const SESSION_SEARCH_KEY_FAILED: &str = "sidebar.sessionSearchFailed";
pub const SESSION_SEARCH_KEY_SEARCHING: &str = "sidebar.sessionSearching";
pub const SESSION_SEARCH_KEY_EMPTY: &str = "sidebar.sessionSearchEmpty";
pub const SESSION_SEARCH_KEY_COUNT: &str = "sidebar.sessionSearchCount";
pub const SESSION_SEARCH_KEY_PARTIAL: &str = "sidebar.sessionSearchPartial";
pub const SESSION_SEARCH_KEY_ARCHIVED: &str = "sidebar.archived";
pub const SESSION_SEARCH_KEY_SIDE_CHAT_OF: &str = "sidebar.sideChatOf";
pub const SESSION_SEARCH_KEY_SIDE_CHAT: &str = "agentSwitcher.sideChat";

/// `!open || !search` — the panel shows its children instead of results.
pub fn session_search_shows_results(open: bool, query: &str) -> bool {
    open && !query.trim().is_empty()
}

/// `fetch(`/api/sessions/search?${new URLSearchParams({ q: search })}`)`.
pub fn session_search_url(search: &str) -> String {
    format!("{}?q={}", SESSION_SEARCH_ENDPOINT, encode_form_component(search))
}

/// `URLSearchParams`' form encoding: a space becomes `+`.
fn encode_form_component(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        match byte {
            b' ' => encoded.push('+'),
            b'*' | b'-' | b'.' | b'_' => encoded.push(byte as char),
            b if b.is_ascii_alphanumeric() => encoded.push(b as char),
            b => encoded.push_str(&format!("%{b:02X}")),
        }
    }
    encoded
}

/// The status line's key, in source order: a failure, then no answer yet, then
/// an empty result, then the count.
pub fn session_search_status_key(
    failed: bool,
    has_response: bool,
    result_count: usize,
) -> &'static str {
    if failed {
        return SESSION_SEARCH_KEY_FAILED;
    }
    if !has_response {
        return SESSION_SEARCH_KEY_SEARCHING;
    }
    if result_count == 0 {
        SESSION_SEARCH_KEY_EMPTY
    } else {
        SESSION_SEARCH_KEY_COUNT
    }
}

/// `aria-busy={!response && !failed}`.
pub fn session_search_busy(has_response: bool, failed: bool) -> bool {
    !has_response && !failed
}

/// `response?.truncated` — the "partial results" line.
pub fn session_search_partial(truncated: bool) -> bool {
    truncated
}

/// The row's title: a side chat's own title when the hit is one (`sideChatHit`
/// says its label), else `session.name || session.firstMessage`.
pub fn session_search_title(
    side_hit_label: Option<&str>,
    name: &str,
    first_message: &str,
) -> String {
    match side_hit_label {
        Some(label) => label.to_string(),
        None if !name.is_empty() => name.to_string(),
        None => first_message.to_string(),
    }
}

/// A hit picks the side chat's tab only when the side chat is not already the
/// session on screen: a side chat is never picked as the main chat (ADR 0007),
/// and a tab of the session on screen would only be closed again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionSearchPick {
    SideChat,
    Session,
}

pub fn session_search_pick(is_side: bool, is_selected: bool) -> SessionSearchPick {
    if is_side && !is_selected {
        SessionSearchPick::SideChat
    } else {
        SessionSearchPick::Session
    }
}

/// `aria-current={session.id === selectedSessionId ? "true" : undefined}`.
pub fn session_search_current(is_selected: bool) -> Option<&'static str> {
    if is_selected {
        Some("true")
    } else {
        None
    }
}

/// The row's classes: the shared row, plus `bg-bg-selected` when it is the
/// session on screen.
pub fn session_search_row_class(is_selected: bool) -> String {
    let base = "block w-full cursor-pointer border-b border-border px-3 py-2 text-start hover:bg-bg-hover focus-visible:outline-2 focus-visible:outline-accent";
    if is_selected {
        format!("{} bg-bg-selected", base)
    } else {
        base.to_string()
    }
}

/// `session.cwd !== (session.projectRoot ?? session.cwd)` — the row appends the
/// cwd when it differs from the project root.
pub fn session_search_shows_cwd(cwd: &str, project_root: Option<&str>) -> bool {
    cwd != project_root.unwrap_or(cwd)
}

/// `projectNames && Object.hasOwn(projectNames, key) ? projectNames[key] :
/// projectNameOf(root)` — the sidebar's display name, else the folder's own.
pub fn session_search_project_label(
    stored: Option<&str>,
    root_name: &str,
) -> String {
    match stored {
        Some(name) => name.to_string(),
        None => root_name.to_string(),
    }
}

/// `archivedSessionIds?.has(session.id)` — the tag, not a hidden row.
pub fn session_search_archived(archived: bool) -> bool {
    archived
}

/// The side chat's sub-line: `sideHit.parentTitle ? t("sidebar.sideChatOf", {
/// name }) : t("agentSwitcher.sideChat")`.
pub fn session_search_side_line(parent_title: Option<&str>) -> (&'static str, Option<String>) {
    match parent_title {
        Some(title) if !title.is_empty() => (SESSION_SEARCH_KEY_SIDE_CHAT_OF, Some(title.to_string())),
        _ => (SESSION_SEARCH_KEY_SIDE_CHAT, None),
    }
}

/// The result list's classes.
pub const SESSION_SEARCH_LIST_CLASS: &str = "min-h-20 flex-1 overflow-y-auto";
pub const SESSION_SEARCH_STATUS_CLASS: &str = "px-3 py-2 text-xs text-text-muted";

// TODO(untranslated): the JSX tree, `useEffect`/`AbortController`,
// `formatRelativeTime` (lib/i18n/format.ts), `projectNameOf`
// (lib/session-tree.ts), `sideChatHit` (lib/session-search-hit.ts) and
// `workspaceKeyOf` (lib/workspace-memory.ts) — React rendering and those
// lookups are not translated here.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_search_matches_source() {
        assert_eq!(SESSION_SEARCH_COMPONENT, "SessionSearch");
        assert_eq!(SESSION_SEARCH_DEBOUNCE_MS, 300);
    }
    #[test]
    fn results_or_children() {
        assert!(session_search_shows_results(true, "q"));
        assert!(session_search_shows_results(true, "  q  "));
        assert!(!session_search_shows_results(true, "   "));
        assert!(!session_search_shows_results(false, "q"));
    }
    #[test]
    fn url_encoding() {
        assert_eq!(session_search_url("a b"), "/api/sessions/search?q=a+b");
        assert_eq!(session_search_url("a/b&c"), "/api/sessions/search?q=a%2Fb%26c");
        assert_eq!(session_search_url("x*"), "/api/sessions/search?q=x*");
    }
    #[test]
    fn status_line() {
        assert_eq!(session_search_status_key(true, false, 0), "sidebar.sessionSearchFailed");
        assert_eq!(session_search_status_key(false, false, 0), "sidebar.sessionSearching");
        assert_eq!(session_search_status_key(false, true, 0), "sidebar.sessionSearchEmpty");
        assert_eq!(session_search_status_key(false, true, 2), "sidebar.sessionSearchCount");
        assert!(session_search_busy(false, false));
        assert!(!session_search_busy(true, false));
        assert!(!session_search_busy(false, true));
        assert!(session_search_partial(true));
    }
    #[test]
    fn rows() {
        assert_eq!(session_search_title(Some("side"), "name", "first"), "side");
        assert_eq!(session_search_title(None, "name", "first"), "name");
        assert_eq!(session_search_title(None, "", "first"), "first");
        assert_eq!(session_search_pick(true, false), SessionSearchPick::SideChat);
        assert_eq!(session_search_pick(true, true), SessionSearchPick::Session);
        assert_eq!(session_search_pick(false, false), SessionSearchPick::Session);
        assert_eq!(session_search_current(true), Some("true"));
        assert_eq!(session_search_current(false), None);
        assert!(session_search_row_class(true).ends_with(" bg-bg-selected"));
        assert!(!session_search_row_class(false).contains("bg-bg-selected"));
        assert!(session_search_shows_cwd("/p/sub", Some("/p")));
        assert!(!session_search_shows_cwd("/p", Some("/p")));
        assert!(!session_search_shows_cwd("/p", None));
        assert_eq!(session_search_project_label(Some("Mine"), "p"), "Mine");
        assert_eq!(session_search_project_label(None, "p"), "p");
        assert!(session_search_archived(true));
        assert_eq!(session_search_side_line(Some("Parent")).0, "sidebar.sideChatOf");
        assert_eq!(session_search_side_line(None).0, "agentSwitcher.sideChat");
        assert_eq!(session_search_side_line(Some("")).0, "agentSwitcher.sideChat");
        assert_eq!(SESSION_SEARCH_LIST_CLASS, "min-h-20 flex-1 overflow-y-auto");
    }
}
