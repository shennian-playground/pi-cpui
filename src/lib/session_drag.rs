//! Translated from pi-web lib/session-drag.ts, function by function.
//!
//! Dragging a session row into the composer (#1716): the row writes the session
//! as JSON under its own type, so a drop tells a quoted session apart from a file,
//! and one dragged from another app (a link, a text selection) is never mistaken
//! for one of ours.

use crate::lib::session_reference_target::SessionReferenceTarget;
use crate::lib::session_revision::json_escape;

/// `SESSION_DRAG_MIME`.
pub const SESSION_DRAG_MIME: &str = "application/x-pi-web-session";

/// `sessionDragData()`: the drag payload for a row — what the chip needs, nothing
/// that could go stale. `JSON.stringify({ id, title, cwd: cwd ?? "", modified:
/// modified ?? "" })`, keys in that order.
pub fn session_drag_data(target: &SessionReferenceTarget) -> String {
    format!(
        "{{\"id\":\"{}\",\"title\":\"{}\",\"cwd\":\"{}\",\"modified\":\"{}\"}}",
        json_escape(&target.id),
        json_escape(&target.title),
        json_escape(target.cwd.as_deref().unwrap_or("")),
        json_escape(target.modified.as_deref().unwrap_or(""))
    )
}

/// The `JSON.parse()`d payload: `isRecord(parsed)` plus the four fields, each
/// `Some` only when the value was a string (`typeof value === "string"`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SessionDragPayload {
    /// `isRecord(parsed)`: a plain object, not `null` and not an array.
    pub is_record: bool,
    pub id: Option<String>,
    pub title: Option<String>,
    pub cwd: Option<String>,
    pub modified: Option<String>,
}

impl SessionDragPayload {
    /// A payload that parsed into a plain object with the given string fields.
    pub fn record(
        id: Option<&str>,
        title: Option<&str>,
        cwd: Option<&str>,
        modified: Option<&str>,
    ) -> Self {
        Self {
            is_record: true,
            id: id.map(str::to_string),
            title: title.map(str::to_string),
            cwd: cwd.map(str::to_string),
            modified: modified.map(str::to_string),
        }
    }
}

/// `readSessionDrag()`: the dragged session, or `None` when this drag is not one
/// of ours.
// TODO(untranslated): readSessionDrag — `dataTransfer.types.includes(...)`,
// `dataTransfer.getData()` and `JSON.parse()`/`isRecord()` are DOM and JSON
// plumbing. The host passes whether the MIME type is present and the decoded
// payload; the decision below is the source's.
pub fn read_session_drag(
    mime_present: bool,
    payload: SessionDragPayload,
) -> Option<SessionReferenceTarget> {
    if !mime_present {
        return None;
    }
    if !payload.is_record {
        return None;
    }
    let id = payload.id.filter(|id| !id.is_empty())?;
    Some(SessionReferenceTarget {
        id,
        title: payload.title.unwrap_or_default(),
        cwd: payload.cwd.filter(|cwd| !cwd.is_empty()),
        modified: payload.modified.filter(|modified| !modified.is_empty()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drag_target() -> SessionReferenceTarget {
        SessionReferenceTarget {
            id: "550e8400-e29b-41d4-a716-446655440000".into(),
            title: "Fix \"the\" bug".into(),
            cwd: Some("/home/me".into()),
            modified: Some("2026-01-02T03:04:05.000Z".into()),
        }
    }

    #[test]
    fn the_payload_is_the_four_fields_and_nothing_else() {
        assert_eq!(
            session_drag_data(&drag_target()),
            "{\"id\":\"550e8400-e29b-41d4-a716-446655440000\",\"title\":\"Fix \\\"the\\\" bug\",\"cwd\":\"/home/me\",\"modified\":\"2026-01-02T03:04:05.000Z\"}"
        );
        let bare = SessionReferenceTarget {
            id: "a".into(),
            title: "t".into(),
            cwd: None,
            modified: None,
        };
        assert_eq!(
            session_drag_data(&bare),
            "{\"id\":\"a\",\"title\":\"t\",\"cwd\":\"\",\"modified\":\"\"}"
        );
    }

    #[test]
    fn a_drag_of_our_type_reads_back() {
        let read = read_session_drag(
            true,
            SessionDragPayload::record(
                Some("a"),
                Some("Title"),
                Some("/home/me"),
                Some("2026-01-02T03:04:05.000Z"),
            ),
        )
        .unwrap();
        assert_eq!(read.id, "a");
        assert_eq!(read.title, "Title");
        assert_eq!(read.cwd.as_deref(), Some("/home/me"));
        assert_eq!(read.modified.as_deref(), Some("2026-01-02T03:04:05.000Z"));
    }

    #[test]
    fn another_apps_drag_is_not_ours() {
        assert_eq!(
            read_session_drag(true, SessionDragPayload::record(Some("a"), None, None, None)),
            Some(SessionReferenceTarget {
                id: "a".into(),
                title: String::new(),
                cwd: None,
                modified: None,
            })
        );
        assert_eq!(
            read_session_drag(false, SessionDragPayload::record(Some("a"), None, None, None)),
            None
        );
    }

    #[test]
    fn a_record_without_a_usable_id_is_rejected() {
        assert_eq!(read_session_drag(true, SessionDragPayload::default()), None);
        assert_eq!(
            read_session_drag(true, SessionDragPayload::record(Some(""), None, None, None)),
            None
        );
        assert_eq!(
            read_session_drag(true, SessionDragPayload::record(None, Some("t"), None, None)),
            None
        );
        // Non-string fields read as absent, not as errors.
        let read = read_session_drag(true, SessionDragPayload::record(Some("a"), None, Some(""), Some(""))).unwrap();
        assert_eq!(read.title, "");
        assert_eq!(read.cwd, None);
        assert_eq!(read.modified, None);
    }
}

#[cfg(test)]
mod session_drag_depth_tests {
    use super::*;

    #[test]
    fn the_mime_type_comes_from_the_source_constant() {
        assert_eq!(SESSION_DRAG_MIME, "application/x-pi-web-session");
    }

    #[test]
    fn a_non_record_payload_reads_as_not_ours() {
        // `JSON.parse("null")`, `"[]"` and `"3"` fail `isRecord()`.
        for payload in [
            SessionDragPayload {
                is_record: false,
                id: Some("a".into()),
                ..Default::default()
            },
            SessionDragPayload {
                is_record: false,
                ..Default::default()
            },
        ] {
            assert_eq!(read_session_drag(true, payload), None);
        }
    }

    #[test]
    fn only_an_empty_id_is_rejected_and_whitespace_is_a_value() {
        let read = read_session_drag(
            true,
            SessionDragPayload::record(Some("  "), Some(""), Some(" "), Some("  ")),
        )
        .unwrap();
        assert_eq!(read.id, "  ");
        assert_eq!(read.title, "");
        assert_eq!(read.cwd.as_deref(), Some(" "));
        assert_eq!(read.modified.as_deref(), Some("  "));
    }

    #[test]
    fn the_payload_round_trips_through_the_source_fields() {
        let original = SessionReferenceTarget {
            id: "id-1".into(),
            title: "Line\nbreak\tand \\ slash".into(),
            cwd: None,
            modified: None,
        };
        let json = session_drag_data(&original);
        assert!(json.starts_with("{\"id\":\"id-1\",\"title\":\"Line\\nbreak\\tand \\\\ slash\""));
        // The host parses that JSON back into these four fields.
        let restored = read_session_drag(
            true,
            SessionDragPayload::record(
                Some("id-1"),
                Some("Line\nbreak\tand \\ slash"),
                Some(""),
                Some(""),
            ),
        )
        .unwrap();
        assert_eq!(restored.id, original.id);
        assert_eq!(restored.title, original.title);
        assert_eq!(restored.cwd, None);
        assert_eq!(restored.modified, None);
    }
}
