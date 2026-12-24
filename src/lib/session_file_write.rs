//! Translated from pi-web lib/session-file-write.ts, function by function.
//!
//! Write the file of a session pi has not written yet: pi writes it only once the
//! session holds a user or assistant message, and since pi 1.8 creates its folder
//! only then too (`SessionManager` no longer does when it is created or opened).
//! The file must not exist. `false`, writing nothing, when the session has no
//! header.

use std::io::Write;
use std::path::Path;

/// The file's text: every record's JSON, one per line, and a final newline.
pub fn session_file_content(header_json: &str, entries_json: &[String]) -> String {
    let mut lines: Vec<&str> = Vec::with_capacity(entries_json.len() + 1);
    lines.push(header_json);
    lines.extend(entries_json.iter().map(String::as_str));
    format!("{}\n", lines.join("\n"))
}

/// `writeUnflushedSession()`: `manager.getHeader()` is `header`, the entries are
/// `manager.getEntries()` already serialized.
///
/// Returns `Ok(false)` when the session has no header (nothing written). The
/// write is `flag: "wx"` — [`std::fs::OpenOptions::create_new`] — so an existing
/// file is an `AlreadyExists` error rather than an overwrite.
pub fn write_unflushed_session(
    header: Option<&str>,
    entries_json: &[String],
    session_file: &Path,
) -> std::io::Result<bool> {
    let Some(header) = header else {
        return Ok(false);
    };
    let content = session_file_content(header, entries_json);
    if let Some(parent) = session_file.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(session_file)?;
    file.write_all(content.as_bytes())?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn temp_path(name: &str) -> PathBuf {
        std::env::temp_dir()
            .join(format!("pi-cpui-session-write-{}-{}", std::process::id(), name))
            .join("nested")
            .join("session.jsonl")
    }

    #[test]
    fn the_file_is_the_header_then_every_entry_one_per_line() {
        assert_eq!(
            session_file_content("{\"type\":\"session\"}", &["{\"id\":1}".to_string(), "{\"id\":2}".to_string()]),
            "{\"type\":\"session\"}\n{\"id\":1}\n{\"id\":2}\n"
        );
        assert_eq!(session_file_content("{}", &[]), "{}\n");
    }

    #[test]
    fn no_header_writes_nothing() {
        let path = temp_path("no-header");
        assert_eq!(write_unflushed_session(None, &[], &path).unwrap(), false);
        assert!(!path.exists());
    }

    #[test]
    fn the_folder_is_created_and_the_file_written_once() {
        let path = temp_path("write");
        let _ = std::fs::remove_dir_all(path.parent().unwrap().parent().unwrap());
        assert_eq!(
            write_unflushed_session(Some("{}"), &["{\"id\":1}".to_string()], &path).unwrap(),
            true
        );
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "{}\n{\"id\":1}\n");
        // flag "wx": a second write fails instead of overwriting.
        let error = write_unflushed_session(Some("{}"), &[], &path).unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::AlreadyExists);
        let _ = std::fs::remove_dir_all(path.parent().unwrap().parent().unwrap());
    }
}
