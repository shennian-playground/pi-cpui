//! Translated from pi-web lib/session-entry-read.ts, function by function.
//!
//! One entry of a session by id, as the deferred thinking and tool-result image
//! routes read it. An open session answers from its wrapper's in-memory
//! `SessionManager`, as the session and context routes read it. An entry the
//! wrapper does not hold (another pi process appended it) falls back to the file.
//! `None` when there is no such session.

/// What an open session's wrapper answers: `getLiveRpcSession()`'s
/// `inner.sessionManager` (`getEntry`) and `sessionFile`.
pub trait LiveSessionEntrySource<T> {
    /// `live.sessionFile`: the file the wrapper writes.
    fn session_file(&self) -> Option<&str>;
    /// `sessionManager.getEntry(entryId)`.
    fn get_entry(&self, entry_id: &str) -> Option<T>;
}

/// `{ entry } | null`: `null` only when the session itself is unknown.
#[derive(Clone, Debug, PartialEq)]
pub enum SessionEntryRead<T> {
    /// No such session: `null` in the source.
    NoSession,
    /// The session exists; its entry may still be absent.
    Session { entry: Option<T> },
}

/// `readSessionEntryById()`.
///
/// `resolve_path` is `resolveSessionPath()` (session-reader.ts) and
/// `read_entry` is `readSessionEntry(filePath, entryId)`; both are async in the
/// source and plain calls here, since the host awaits them before/around this
/// decision.
pub fn read_session_entry_by_id<T>(
    session_id: &str,
    entry_id: &str,
    live: Option<&dyn LiveSessionEntrySource<T>>,
    resolve_path: impl Fn(&str) -> Option<String>,
    read_entry: impl Fn(&str, &str) -> Option<T>,
) -> SessionEntryRead<T> {
    if let Some(source) = live {
        if let Some(entry) = source.get_entry(entry_id) {
            return SessionEntryRead::Session { entry: Some(entry) };
        }
    }
    let file_path = live
        .and_then(|source| source.session_file().map(str::to_string))
        .or_else(|| resolve_path(session_id));
    match file_path {
        None => {
            if live.is_some() {
                SessionEntryRead::Session { entry: None }
            } else {
                SessionEntryRead::NoSession
            }
        }
        Some(path) => SessionEntryRead::Session {
            entry: read_entry(&path, entry_id),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Live {
        file: Option<String>,
        entries: Vec<(String, u32)>,
    }

    impl LiveSessionEntrySource<u32> for Live {
        fn session_file(&self) -> Option<&str> {
            self.file.as_deref()
        }
        fn get_entry(&self, entry_id: &str) -> Option<u32> {
            self.entries
                .iter()
                .find(|(id, _)| id == entry_id)
                .map(|(_, value)| *value)
        }
    }

    fn no_path(_: &str) -> Option<String> {
        None
    }

    fn no_file(_: &str, _: &str) -> Option<u32> {
        None
    }

    #[test]
    fn a_live_entry_answers_from_memory_without_touching_the_file() {
        let live = Live {
            file: Some("/tmp/s.jsonl".into()),
            entries: vec![("e1".into(), 7)],
        };
        let read = read_session_entry_by_id(
            "s",
            "e1",
            Some(&live),
            |_| panic!("no path lookup for a live entry"),
            |_, _| panic!("no file read for a live entry"),
        );
        assert_eq!(read, SessionEntryRead::Session { entry: Some(7) });
    }

    #[test]
    fn an_entry_the_wrapper_lacks_falls_back_to_its_file() {
        let live = Live {
            file: Some("/tmp/s.jsonl".into()),
            entries: vec![],
        };
        let read = read_session_entry_by_id(
            "s",
            "e1",
            Some(&live),
            |_| panic!("the wrapper knows its file"),
            |path, id| {
                assert_eq!(path, "/tmp/s.jsonl");
                assert_eq!(id, "e1");
                Some(9)
            },
        );
        assert_eq!(read, SessionEntryRead::Session { entry: Some(9) });
    }

    #[test]
    fn a_closed_session_resolves_its_path_first() {
        let read = read_session_entry_by_id(
            "s",
            "e1",
            None,
            |id| {
                assert_eq!(id, "s");
                Some("/resolved.jsonl".into())
            },
            |path, _| {
                assert_eq!(path, "/resolved.jsonl");
                Some(3)
            },
        );
        assert_eq!(read, SessionEntryRead::Session { entry: Some(3) });
    }

    #[test]
    fn no_session_is_null_and_a_fileless_wrapper_has_no_entry() {
        assert_eq!(
            read_session_entry_by_id::<u32>("s", "e1", None, no_path, no_file),
            SessionEntryRead::NoSession
        );
        let live = Live {
            file: None,
            entries: vec![],
        };
        assert_eq!(
            read_session_entry_by_id("s", "e1", Some(&live), no_path, no_file),
            SessionEntryRead::Session { entry: None }
        );
    }
}
