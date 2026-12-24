//! Translated from pi-web app/api/sessions/[id]/route.ts.
//!
//! GET returns a session's tree, one context page, stats, and its catalogue
//! row; PATCH renames it; DELETE removes it and the subagent sessions below it.
//! The session manager reads, the caches, the RPC wrapper, and the tree/context
//! builders are integration work; the query rules, name/first-message
//! projections, snapshot source, and decision order are translated below.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/sessions/[id]/route.ts";

/// The refusals.
pub const SESSION_ID_NOT_FOUND: &str = "Session not found";
pub const SESSION_ID_NOT_FOUND_STATUS: u16 = 404;
pub const SESSION_ID_NAME_REQUIRED: &str = "name is required";
pub const SESSION_ID_NAME_REQUIRED_STATUS: u16 = 400;
pub const SESSION_ID_ERROR_STATUS: u16 = 500;
pub const SESSION_ID_NO_MESSAGES: &str = "(no messages)";

/// The query keys and answer keys.
pub const SESSION_ID_TREE_KEY: &str = "tree";
pub const SESSION_ID_TREE_SUMMARY: &str = "summary";
pub const SESSION_ID_TREE_FORMAT_KEY: &str = "treeFormat";
pub const SESSION_ID_FORCE_KEY: &str = "force";
pub const SESSION_ID_DEFER_THINKING_KEY: &str = "deferThinking";
pub const SESSION_ID_DEFER_MEDIA_KEY: &str = "deferMedia";
pub const SESSION_ID_DEFER_UPLOADS_KEY: &str = "deferUploads";
pub const SESSION_ID_TAIL_KEY: &str = "tail";
pub const SESSION_ID_SNAPSHOT_REVISION_KEY: &str = "snapshotRevision";
pub const SESSION_ID_WRAPPER_REBUILT_KEY: &str = "wrapperRebuilt";

/// The default and cap for `tail`.
pub const SESSION_ID_DEFAULT_TAIL: f64 = 50.0;
pub const SESSION_ID_MAX_TAIL: f64 = 1000.0;

/// `force = searchParams.get("force") === "1"`.
pub fn session_force(param: Option<&str>) -> bool {
    param == Some("1")
}

/// `summaryTree = searchParams.get("tree") === "summary"`.
pub fn session_summary_tree(param: Option<&str>) -> bool {
    param == Some(SESSION_ID_TREE_SUMMARY)
}

/// `Number(rawTail)`; only a finite positive number counts, capped at 1000,
/// otherwise 50.
pub fn session_tail_limit(raw_tail: Option<f64>) -> usize {
    match raw_tail {
        Some(value) if value.is_finite() && value > 0.0 => value.min(SESSION_ID_MAX_TAIL) as usize,
        _ => SESSION_ID_DEFAULT_TAIL as usize,
    }
}

/// The same clamp from a query string, using JavaScript's `Number`.
pub fn session_tail_param(param: Option<&str>) -> usize {
    session_tail_limit(param.and_then(js_number))
}

fn js_number(value: &str) -> Option<f64> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Some(0.0);
    }
    if let Some(hex) = trimmed
        .strip_prefix("0x")
        .or_else(|| trimmed.strip_prefix("0X"))
    {
        return i64::from_str_radix(hex, 16).ok().map(|value| value as f64);
    }
    trimmed.parse::<f64>().ok()
}

/// `searchParams.has(name)`.
pub fn session_param_present(param: Option<&str>) -> bool {
    param.is_some()
}

/// `deferUploads === "1"`.
pub fn session_defer_uploads(param: Option<&str>) -> bool {
    param == Some("1")
}

/// The GET request's flags.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionReadQuery {
    pub force: bool,
    pub summary_tree: bool,
    pub defer_thinking: bool,
    pub defer_tool_result_images: bool,
    pub defer_uploads: bool,
    pub tail: usize,
}

pub fn session_read_query(
    force: Option<&str>,
    tree: Option<&str>,
    defer_thinking: Option<&str>,
    defer_media: Option<&str>,
    defer_uploads: Option<&str>,
    tail: Option<&str>,
) -> SessionReadQuery {
    SessionReadQuery {
        force: session_force(force),
        summary_tree: session_summary_tree(tree),
        defer_thinking: session_param_present(defer_thinking),
        defer_tool_result_images: session_param_present(defer_media),
        defer_uploads: session_defer_uploads(defer_uploads),
        tail: session_tail_param(tail),
    }
}

/// `summaryTree ? toSummaryTree(...) : projectTreeForResponse(...)`, plus the
/// answer's optional `treeFormat: "summary"`.
pub fn session_tree_format(summary_tree: bool) -> Option<&'static str> {
    if summary_tree {
        Some("summary")
    } else {
        None
    }
}

/// The snapshot revision's `sourceId`: the runtime wrapper or the disk, and
/// whether notices changed the messages.
pub fn session_snapshot_source(live_runtime: bool, runtime_id: &str, notices: bool) -> String {
    let base = if live_runtime {
        format!("runtime:{runtime_id}")
    } else {
        "disk".to_string()
    };
    if notices {
        format!("{base}+notices")
    } else {
        base
    }
}

/// The latest entry's id as the revision reads it: only a string counts.
pub fn session_latest_entry_id(latest: Option<&str>) -> Option<String> {
    latest.map(|value| value.to_string())
}

/// The first user message's text: a string content, else the first `text`
/// block, else empty; the catalogue row shows `(no messages)` when the whole
/// search finds nothing.
pub fn first_message_text(content_is_string: bool, content: Option<&str>, text_blocks: &[String]) -> String {
    if content_is_string {
        return content.unwrap_or("").to_string();
    }
    text_blocks.first().cloned().unwrap_or_default()
}

/// The `firstMessage` fallback: `text || "(no messages)"`.
pub fn first_message_or_placeholder(text: &str) -> String {
    if text.is_empty() {
        SESSION_ID_NO_MESSAGES.to_string()
    } else {
        text.to_string()
    }
}

/// `modified = header?.timestamp ?? new Date().toISOString()`, then a
/// successful `statSync(filePath).mtime.toISOString()` wins.
pub fn session_modified(header_timestamp: Option<&str>, now: &str, stat_mtime: Option<&str>) -> String {
    stat_mtime
        .map(|value| value.to_string())
        .unwrap_or_else(|| {
            header_timestamp
                .map(|value| value.to_string())
                .unwrap_or_else(|| now.to_string())
        })
}

/// `transient: !filePath || !existsSync(filePath)`.
pub fn session_transient(file_path: Option<&str>, exists: bool) -> bool {
    file_path.is_none() || !exists
}

/// The relation the catalogue row carries, after subagent and side metadata
/// have been ruled out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionInfoRelation {
    None,
    Side {
        parent_session_id: String,
    },
    Fork {
        origin_session_id: Option<String>,
    },
}

pub fn session_info_relation(
    subagent: bool,
    side_parent: Option<&str>,
    header_parent_session: bool,
    resolved_parent_id: Option<&str>,
) -> SessionInfoRelation {
    if subagent {
        return SessionInfoRelation::None;
    }
    if let Some(parent) = side_parent {
        return SessionInfoRelation::Side {
            parent_session_id: parent.to_string(),
        };
    }
    if header_parent_session {
        return SessionInfoRelation::Fork {
            origin_session_id: resolved_parent_id.map(|value| value.to_string()),
        };
    }
    SessionInfoRelation::None
}

/// `PATCH` body: a string name, or the 400. An empty string is valid and
/// trims to empty.
pub fn session_rename_name(name: Option<&str>) -> Result<String, (u16, &'static str)> {
    match name {
        Some(name) => Ok(name.trim().to_string()),
        None => Err((SESSION_ID_NAME_REQUIRED_STATUS, SESSION_ID_NAME_REQUIRED)),
    }
}

/// `renameRpcSession`'s answer: false means the session was not found.
pub fn session_patch_decision(renamed: bool) -> Result<(), (u16, &'static str)> {
    if renamed {
        Ok(())
    } else {
        Err((SESSION_ID_NOT_FOUND_STATUS, SESSION_ID_NOT_FOUND))
    }
}

/// `deleteSessions([id])`: any missing id is the 404.
pub fn session_delete_decision(missing: &[String]) -> Result<(), (u16, &'static str)> {
    if missing.is_empty() {
        Ok(())
    } else {
        Err((SESSION_ID_NOT_FOUND_STATUS, SESSION_ID_NOT_FOUND))
    }
}

// TODO(untranslated): getLiveRpcSession/evictIfDiskAhead/renameRpcSession/
// subagentDisplayStatus (lib/rpc-manager.ts), existsSync/statSync,
// attachSessionProjectInfo/openSessionManager/resolveSessionIdByPath/
// invalidateSessionListCache/invalidateSessionManagerCache/buildSessionContext
// (lib/session-reader.ts), isBlankUserMessage, projectTreeForResponse/
// toSummaryTree, readEntryLabels, computeSessionTotalActiveMs,
// computeSessionStats, startServerPerf, computeSessionRevision,
// readSubagentRun/readSubagentSessionResources, readSideRelation/sideOwnEntries,
// readSessionToolSelection, deleteSessions, readSessionTranscriptNotices/
// attachTranscriptNotices, URL parsing, and NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn route_matches_source() {
        assert!(ROUTE.starts_with("app/"));
    }

    #[test]
    fn query_rules_match_source() {
        assert!(session_force(Some("1")));
        assert!(!session_force(Some("true")));
        assert!(session_summary_tree(Some("summary")));
        assert!(!session_summary_tree(Some("full")));
        assert_eq!(session_tail_limit(None), 50);
        assert_eq!(session_tail_limit(Some(0.0)), 50);
        assert_eq!(session_tail_limit(Some(2000.0)), 1000);
        assert_eq!(session_tail_limit(Some(25.0)), 25);
        assert_eq!(session_tail_param(Some("")), 50);
        assert_eq!(session_tail_param(Some("2.5")), 2);
        assert!(session_param_present(Some("")));
        assert!(!session_param_present(None));
        assert!(session_defer_uploads(Some("1")));
        assert!(!session_defer_uploads(Some("true")));
        let query = session_read_query(
            Some("1"),
            Some("summary"),
            Some(""),
            None,
            Some("1"),
            Some("10"),
        );
        assert!(query.force);
        assert!(query.summary_tree);
        assert!(query.defer_thinking);
        assert!(!query.defer_tool_result_images);
        assert!(query.defer_uploads);
        assert_eq!(query.tail, 10);
        assert_eq!(session_tree_format(true), Some("summary"));
        assert_eq!(session_tree_format(false), None);
    }

    #[test]
    fn snapshot_and_message_rules_match_source() {
        assert_eq!(session_snapshot_source(true, "abc", false), "runtime:abc");
        assert_eq!(session_snapshot_source(false, "abc", false), "disk");
        assert_eq!(
            session_snapshot_source(false, "abc", true),
            "disk+notices"
        );
        assert_eq!(session_latest_entry_id(Some("e")), Some("e".into()));
        assert_eq!(session_latest_entry_id(None), None);
        assert_eq!(first_message_text(true, Some("hello"), &[]), "hello");
        assert_eq!(
            first_message_text(false, None, &["first".into(), "second".into()]),
            "first"
        );
        assert_eq!(first_message_text(false, None, &[]), "");
        assert_eq!(first_message_or_placeholder(""), "(no messages)");
        assert_eq!(first_message_or_placeholder("x"), "x");
        assert_eq!(
            session_modified(Some("header"), "now", Some("stat")),
            "stat"
        );
        assert_eq!(session_modified(Some("header"), "now", None), "header");
        assert_eq!(session_modified(None, "now", None), "now");
        assert!(session_transient(None, true));
        assert!(session_transient(Some(""), false));
        assert!(!session_transient(Some(""), true));
    }

    #[test]
    fn relations_and_mutations_match_source() {
        assert_eq!(
            session_info_relation(false, None, false, None),
            SessionInfoRelation::None
        );
        assert_eq!(
            session_info_relation(true, Some("p"), true, Some("q")),
            SessionInfoRelation::None
        );
        assert_eq!(
            session_info_relation(false, Some("p"), false, None),
            SessionInfoRelation::Side {
                parent_session_id: "p".into()
            }
        );
        assert_eq!(
            session_info_relation(false, None, true, Some("q")),
            SessionInfoRelation::Fork {
                origin_session_id: Some("q".into())
            }
        );
        assert_eq!(
            session_info_relation(false, None, true, None),
            SessionInfoRelation::Fork {
                origin_session_id: None
            }
        );
        assert_eq!(session_rename_name(Some("  x  ")), Ok("x".into()));
        assert_eq!(
            session_rename_name(None),
            Err((400, "name is required"))
        );
        assert_eq!(session_patch_decision(true), Ok(()));
        assert_eq!(
            session_patch_decision(false),
            Err((404, "Session not found"))
        );
        assert_eq!(session_delete_decision(&[]), Ok(()));
        assert_eq!(
            session_delete_decision(&["x".into()]),
            Err((404, "Session not found"))
        );
        assert_eq!(SESSION_ID_ERROR_STATUS, 500);
    }
}
