//! Translated from pi-web lib/session-file-references.ts, function by function.
//!
//! The session-scoped wrapper around the rules in
//! `session-file-references-core.ts`: resolve the session's file, read its
//! entries, ask the rules. Every failure reads `false` — the routes answer "not
//! referenced", never an error, since a session id alone must not authorize a
//! path.

pub use crate::lib::session_file_references_core::is_file_path_referenced_by_entries;

use crate::lib::session_file_references_core::{
    is_bash_output_path_referenced_by_entries, is_valid_session_id, SessionEntryRecord,
};

/// `isFilePathReferencedBySession()`: whether the session's log mentions
/// `file_path` as a whole path.
///
/// The source's `try { … } catch { return false; }` becomes `Option`: a
/// `resolve_session_path` that fails or a `get_session_entries` that throws is
/// `None` here, and reads `false`.
pub fn is_file_path_referenced_by_session(
    file_path: &str,
    session_id: Option<&str>,
    resolve_session_path: impl Fn(&str) -> Option<String>,
    get_session_entries: impl Fn(&str) -> Option<Vec<SessionEntryRecord>>,
) -> bool {
    if !is_valid_session_id(session_id) {
        return false;
    }
    let session_id = session_id.expect("validated above");
    let Some(session_path) = resolve_session_path(session_id) else {
        return false;
    };
    match get_session_entries(&session_path) {
        Some(entries) => is_file_path_referenced_by_entries(file_path, &entries),
        None => false,
    }
}

/// `isBashOutputPathReferencedBySession()`: whether the session spilled a bash
/// command's output to exactly this file.
pub fn is_bash_output_path_referenced_by_session(
    file_path: &str,
    session_id: Option<&str>,
    resolve_session_path: impl Fn(&str) -> Option<String>,
    get_session_entries: impl Fn(&str) -> Option<Vec<SessionEntryRecord>>,
) -> bool {
    if !is_valid_session_id(session_id) {
        return false;
    }
    let session_id = session_id.expect("validated above");
    let Some(session_path) = resolve_session_path(session_id) else {
        return false;
    };
    match get_session_entries(&session_path) {
        Some(entries) => is_bash_output_path_referenced_by_entries(file_path, &entries),
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lib::session_file_references_core::{MessageRecord, SessionEntryRecord};

    const ID: &str = "550e8400-e29b-41d4-a716-446655440000";

    fn entry_with_strings(strings: &[&str]) -> SessionEntryRecord {
        SessionEntryRecord {
            entry_type: "message".into(),
            custom_type: None,
            data: None,
            message: Some(MessageRecord {
                role: Some("user".into()),
                tool_name: None,
                details: None,
                nested_calls: Vec::new(),
                full_output_path: None,
                strings: strings.iter().map(|text| text.to_string()).collect(),
            }),
            strings: Vec::new(),
        }
    }

    fn resolve(_: &str) -> Option<String> {
        Some("/tmp/s.jsonl".into())
    }

    #[test]
    fn an_invalid_session_id_never_resolves_or_reads() {
        let called = std::cell::Cell::new(false);
        assert!(!is_file_path_referenced_by_session(
            "/a/b.rs",
            Some("not-a-session"),
            |_| {
                called.set(true);
                None
            },
            |_| {
                called.set(true);
                None
            }
        ));
        assert!(!called.get());
        assert!(!is_file_path_referenced_by_session("/a/b.rs", None, resolve, |_| None));
    }

    #[test]
    fn an_unresolvable_session_reads_false() {
        assert!(!is_file_path_referenced_by_session(
            "/a/b.rs",
            Some(ID),
            |_| None,
            |_| panic!("no file to read")
        ));
    }

    #[test]
    fn a_reference_in_the_session_reads_true() {
        assert!(is_file_path_referenced_by_session(
            "/a/b.rs",
            Some(ID),
            resolve,
            |path| {
                assert_eq!(path, "/tmp/s.jsonl");
                Some(vec![entry_with_strings(&["please read /a/b.rs"])])
            }
        ));
        assert!(!is_file_path_referenced_by_session(
            "/a/b.rs",
            Some(ID),
            resolve,
            |_| Some(vec![entry_with_strings(&["nothing here"])])
        ));
        // A failing read reads false, as the source's catch does.
        assert!(!is_file_path_referenced_by_session("/a/b.rs", Some(ID), resolve, |_| None));
    }

    #[test]
    fn a_bash_spill_is_matched_through_the_session() {
        let mut entry = entry_with_strings(&["ran it"]);
        entry.message.as_mut().unwrap().role = Some("bashExecution".into());
        entry.message.as_mut().unwrap().full_output_path = Some("/tmp/out.txt".into());
        assert!(is_bash_output_path_referenced_by_session(
            "/tmp/out.txt",
            Some(ID),
            resolve,
            |_| Some(vec![entry.clone()])
        ));
        assert!(!is_bash_output_path_referenced_by_session(
            "/tmp/other.txt",
            Some(ID),
            resolve,
            |_| Some(vec![entry.clone()])
        ));
    }
}
