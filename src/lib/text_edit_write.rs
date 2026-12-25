//! Translated from pi-web lib/text-edit-write.ts, function by function:
//! `SHA256_HEX` (`/^[0-9a-f]{64}$/`), `MAX_BASE_FILE_BYTES = 2 *
//! MAX_TEXT_EDIT_REQUEST_BYTES` (the largest file a `base` can describe: one
//! this save wrote, its body's text with every LF turned into CRLF; the editor
//! itself reads at most 256 KiB), `TextEditConflictError` (409, "The file
//! changed on disk"), `editableEntry(target, allowedRoots)` — the managed entry
//! from `resolveManagedEntry`; a non-file throws `FileManageError(400, "Not a
//! file")`; `{ path, size }`; `resolveEditableFile(target, allowedRoots)` —
//! that entry's path; `readSameEditableFile(target, allowedRoots, filePath)` —
//! re-authorize, require `entry.path === filePath` and `entry.size <=
//! MAX_BASE_FILE_BYTES` (else the conflict error), then read the bytes; and
//! `writeEditedTextFile(target, text, base, allowedRoots)` — `text` not a
//! string → `TextEditError(400, "text must be a string")`; `base` not a
//! 64-lowercase-hex string → `TextEditError(400, "base must be a SHA-256
//! hash")`; resolve the file, then inside `withFileMutationQueue(filePath)`:
//! read the same editable file, `sha256Hex(current) !== base` → conflict;
//! `bytes = encodeEditedText(text, current)`; `replaceFileContentsSync` with a
//! re-check just before the rename that reads and compares the hash again
//! (another process only) throwing the conflict error; answer `{ sha256:
//! sha256Hex(bytes) }`.
//!
//! TODO(untranslated): `withFileMutationQueue` (pi SDK), `fs.readFileSync`,
//! `replaceFileContentsSync` and the rename — the filesystem and the SDK; the
//! guards, the two error messages, the hash checks in order and the sizes are
//! here.
//! Integration: `resolveManagedEntry`/`FileManageError` (lib/file-manage.ts),
//! `replaceFileContentsSync` (lib/file-upload.ts), `encodeEditedText` /
//! `TextEditError` / `MAX_TEXT_EDIT_REQUEST_BYTES` / `sha256Hex` (lib/text-edit.ts).

pub const MODULE: &str = "lib/text-edit-write.ts";

/// `MAX_TEXT_EDIT_REQUEST_BYTES` (lib/text-edit.ts): the editor's read limit,
/// 256 KiB.
pub const MAX_TEXT_EDIT_REQUEST_BYTES: usize = 256 * 1024;
/// The largest file a `base` can describe: `2 * MAX_TEXT_EDIT_REQUEST_BYTES`.
pub const MAX_BASE_FILE_BYTES: usize = 2 * MAX_TEXT_EDIT_REQUEST_BYTES;
/// The conflict error's status and message.
pub const CONFLICT_STATUS: u16 = 409;
pub const CONFLICT_MESSAGE: &str = "The file changed on disk";
/// The validation errors' status and messages.
pub const BAD_REQUEST_STATUS: u16 = 400;
pub const TEXT_NOT_STRING_MESSAGE: &str = "text must be a string";
pub const BAD_BASE_MESSAGE: &str = "base must be a SHA-256 hash";
pub const NOT_A_FILE_MESSAGE: &str = "Not a file";

/// A `TextEditError`-shaped failure: status and message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextEditError {
    pub status: u16,
    pub message: String,
}

impl TextEditError {
    pub fn conflict() -> Self {
        TextEditError {
            status: CONFLICT_STATUS,
            message: CONFLICT_MESSAGE.to_string(),
        }
    }

    pub fn bad_request(message: &str) -> Self {
        TextEditError {
            status: BAD_REQUEST_STATUS,
            message: message.to_string(),
        }
    }
}

/// `SHA256_HEX.test(value)`: exactly 64 lowercase hex digits.
pub fn is_sha256_hex(value: &str) -> bool {
    value.len() == 64
        && value
            .chars()
            .all(|ch| ch.is_ascii_digit() || ('a'..='f').contains(&ch))
}

/// A managed entry, as `resolveManagedEntry` returns the parts used here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManagedEntry {
    pub path: String,
    pub size: u64,
    pub is_file: bool,
}

/// `editableEntry(target, allowedRoots)`: the entry when it is a regular file,
/// else `FileManageError(400, "Not a file")`.
pub fn editable_entry(
    mut resolve: impl FnMut() -> Result<ManagedEntry, TextEditError>,
) -> Result<ManagedEntry, TextEditError> {
    let entry = resolve()?;
    if !entry.is_file {
        return Err(TextEditError::bad_request(NOT_A_FILE_MESSAGE));
    }
    Ok(entry)
}

/// `resolveEditableFile(target, allowedRoots)`: the path of the managed
/// regular file a save may replace.
pub fn resolve_editable_file(
    resolve: impl FnMut() -> Result<ManagedEntry, TextEditError>,
) -> Result<String, TextEditError> {
    editable_entry(resolve).map(|entry| entry.path)
}

/// `readSameEditableFile`: the entry must still be the same file and no larger
/// than any `base` can describe; the bytes come from `read`.
pub fn check_same_editable_file(
    entry: &ManagedEntry,
    file_path: &str,
    read: impl FnOnce(&str) -> Vec<u8>,
) -> Result<Vec<u8>, TextEditError> {
    if !entry.is_file {
        return Err(TextEditError::bad_request(NOT_A_FILE_MESSAGE));
    }
    if entry.path != file_path || entry.size > MAX_BASE_FILE_BYTES as u64 {
        return Err(TextEditError::conflict());
    }
    Ok(read(file_path))
}

/// The outcome of `writeEditedTextFile`'s checks, with the encode/replace/
/// hash steps as callbacks: `resolve` is `resolveManagedEntry`, `read` reads
/// a file's bytes, `sha256` is `sha256Hex`, `encode` is `encodeEditedText`,
/// and `replace` is `replaceFileContentsSync` (its re-check callback throws
/// the conflict error).
pub fn write_edited_text_file(
    target: &str,
    text: Option<&str>,
    base: Option<&str>,
    mut resolve: impl FnMut(&str) -> Result<ManagedEntry, TextEditError>,
    read: impl Fn(&str) -> Vec<u8>,
    sha256: impl Fn(&[u8]) -> String,
    encode: impl Fn(&str, &[u8]) -> Vec<u8>,
    replace: impl Fn(&str, &[u8]) -> Result<(), TextEditError>,
) -> Result<String, TextEditError> {
    let text = match text {
        Some(text) => text,
        None => return Err(TextEditError::bad_request(TEXT_NOT_STRING_MESSAGE)),
    };
    let base = match base {
        Some(base) if is_sha256_hex(base) => base,
        _ => return Err(TextEditError::bad_request(BAD_BASE_MESSAGE)),
    };
    let file_path = resolve_editable_file(|| resolve(target))?;
    // Inside `withFileMutationQueue(filePath)`:
    // From here to the rename nothing is awaited: the staging folder, the
    // staging file and the rename all go where this authorization looked.
    let entry = resolve(target)?;
    if !entry.is_file {
        return Err(TextEditError::bad_request(NOT_A_FILE_MESSAGE));
    }
    let current = check_same_editable_file(&entry, &file_path, &read)?;
    if sha256(&current) != base {
        return Err(TextEditError::conflict());
    }
    let bytes = encode(text, &current);
    // Only another process can have changed anything since; the check before
    // the rename reads and compares the hash again.
    let mut recheck = || -> Result<(), TextEditError> {
        let entry = resolve(target)?;
        if !entry.is_file {
            return Err(TextEditError::bad_request(NOT_A_FILE_MESSAGE));
        }
        let again = check_same_editable_file(&entry, &file_path, &read)?;
        if sha256(&again) != base {
            return Err(TextEditError::conflict());
        }
        Ok(())
    };
    recheck()?;
    replace(&file_path, &bytes)?;
    Ok(sha256(&bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_constants_match_source() {
        assert_eq!(MAX_TEXT_EDIT_REQUEST_BYTES, 256 * 1024);
        assert_eq!(MAX_BASE_FILE_BYTES, 512 * 1024);
        assert_eq!(CONFLICT_STATUS, 409);
        assert_eq!(CONFLICT_MESSAGE, "The file changed on disk");
        assert_eq!(BAD_REQUEST_STATUS, 400);
        assert_eq!(TEXT_NOT_STRING_MESSAGE, "text must be a string");
        assert_eq!(BAD_BASE_MESSAGE, "base must be a SHA-256 hash");
        assert_eq!(NOT_A_FILE_MESSAGE, "Not a file");
    }

    #[test]
    fn the_sha256_shape_matches_source() {
        assert!(is_sha256_hex(&"a".repeat(64)));
        assert!(is_sha256_hex(&"0123456789abcdef".repeat(4)));
        // Uppercase, short or long does not count.
        assert!(!is_sha256_hex(&"A".repeat(64)));
        assert!(!is_sha256_hex(&"a".repeat(63)));
        assert!(!is_sha256_hex(&"a".repeat(65)));
        assert!(!is_sha256_hex(""));
    }

    fn entry(path: &str, size: u64, is_file: bool) -> ManagedEntry {
        ManagedEntry {
            path: path.to_string(),
            size,
            is_file,
        }
    }

    fn hash(data: &[u8]) -> String {
        // A deterministic stand-in for sha256Hex in the tests: 64 hex digits.
        let mut out = String::new();
        let mut state: u64 = 1469598103934665603;
        for byte in data {
            state = (state ^ *byte as u64).wrapping_mul(1099511628211);
            out.push_str(&format!("{state:016x}"));
            if out.len() >= 64 {
                break;
            }
        }
        while out.len() < 64 {
            out.push('0');
        }
        out.truncate(64);
        out
    }

    #[test]
    fn a_non_file_is_refused() {
        let result = resolve_editable_file(|| Ok(entry("/repo", 0, false)));
        assert_eq!(result, Err(TextEditError::bad_request("Not a file")));
        // A missing entry keeps its own error.
        let result = resolve_editable_file(|| {
            Err(TextEditError {
                status: 404,
                message: "Not found".into(),
            })
        });
        assert_eq!(result.unwrap_err().status, 404);
    }

    #[test]
    fn the_argument_checks_come_first() {
        let no_resolve = |_: &str| panic!("resolve must not run for bad arguments");
        let result = write_edited_text_file(
            "/repo/a.txt",
            None,
            Some(&"a".repeat(64)),
            no_resolve,
            |_| vec![],
            hash,
            |_, _| vec![],
            |_, _| Ok(()),
        );
        assert_eq!(
            result,
            Err(TextEditError::bad_request("text must be a string"))
        );
        let result = write_edited_text_file(
            "/repo/a.txt",
            Some("hi"),
            Some("not-a-hash"),
            no_resolve,
            |_| vec![],
            hash,
            |_, _| vec![],
            |_, _| Ok(()),
        );
        assert_eq!(
            result,
            Err(TextEditError::bad_request("base must be a SHA-256 hash"))
        );
    }

    #[test]
    fn the_base_must_match_the_current_bytes() {
        let old = b"old text".to_vec();
        let base = hash(&old);
        // The file changed (its hash differs from base): conflict.
        let result = write_edited_text_file(
            "/repo/a.txt",
            Some("new"),
            Some(&base),
            |path| Ok(entry(path, 8, true)),
            |_| b"changed!".to_vec(),
            hash,
            |text, _| text.as_bytes().to_vec(),
            |_, _| Ok(()),
        );
        assert_eq!(result, Err(TextEditError::conflict()));
    }

    #[test]
    fn a_file_too_large_for_any_base_is_a_conflict_without_reading() {
        let base = "a".repeat(64);
        let result = write_edited_text_file(
            "/repo/a.txt",
            Some("new"),
            Some(&base),
            |path| Ok(entry(path, (MAX_BASE_FILE_BYTES + 1) as u64, true)),
            |_| panic!("a file larger than any base can describe is not read"),
            hash,
            |_, _| vec![],
            |_, _| Ok(()),
        );
        assert_eq!(result, Err(TextEditError::conflict()));
    }

    #[test]
    fn a_successful_save_answers_the_new_hash() {
        let old = b"old".to_vec();
        let base = hash(&old);
        let result = write_edited_text_file(
            "/repo/a.txt",
            Some("new"),
            Some(&base),
            |path| Ok(entry(path, 3, true)),
            |_| old.clone(),
            hash,
            |text, _| text.as_bytes().to_vec(),
            |path, bytes| {
                assert_eq!(path, "/repo/a.txt");
                assert_eq!(bytes, b"new");
                Ok(())
            },
        );
        assert_eq!(result, Ok(hash(b"new")));
    }

    #[test]
    fn a_path_change_between_authorizations_is_a_conflict() {
        let old = b"old".to_vec();
        let base = hash(&old);
        let mut calls = 0;
        let result = write_edited_text_file(
            "/repo/a.txt",
            Some("new"),
            Some(&base),
            |_| {
                calls += 1;
                if calls == 1 {
                    Ok(entry("/repo/a.txt", 3, true))
                } else {
                    // A link swapped a folder on the path in the meantime.
                    Ok(entry("/elsewhere/a.txt", 3, true))
                }
            },
            |_| old.clone(),
            hash,
            |_, _| vec![],
            |_, _| Ok(()),
        );
        assert_eq!(result, Err(TextEditError::conflict()));
    }
}

#[cfg(test)]
mod text_edit_write_depth_tests {
    use super::*;
    use std::cell::Cell;

    fn entry(path: &str, size: u64, is_file: bool) -> ManagedEntry {
        ManagedEntry { path: path.to_string(), size, is_file }
    }

    fn hash(data: &[u8]) -> String {
        // Deterministic 64-hex digest stand-in.
        let seed = data.iter().fold(0u64, |acc, b| acc.wrapping_mul(131).wrapping_add(*b as u64));
        format!("{seed:064x}")
    }

    #[test]
    fn a_change_between_the_initial_check_and_rename_is_a_conflict() {
        let old = b"old".to_vec();
        let base = hash(&old);
        let reads = Cell::new(0);
        let result = write_edited_text_file(
            "/repo/a.txt",
            Some("new"),
            Some(&base),
            |path| Ok(entry(path, 3, true)),
            |_| {
                reads.set(reads.get() + 1);
                if reads.get() == 1 {
                    old.clone()
                } else {
                    b"changed".to_vec()
                }
            },
            hash,
            |text, _| text.as_bytes().to_vec(),
            |_, _| panic!("replace must not run after the pre-rename conflict"),
        );
        assert_eq!(result, Err(TextEditError::conflict()));
    }

    #[test]
    fn base_file_size_boundary_is_inclusive_and_checked_before_read() {
        let mut reads = 0;
        let ok = check_same_editable_file(
            &entry("/a", MAX_BASE_FILE_BYTES as u64, true),
            "/a",
            |_| {
                reads += 1;
                b"x".to_vec()
            },
        );
        assert_eq!(ok.unwrap(), b"x");
        assert_eq!(reads, 1);
        let too_big = check_same_editable_file(
            &entry("/a", MAX_BASE_FILE_BYTES as u64 + 1, true),
            "/a",
            |_| panic!("too large is not read"),
        );
        assert_eq!(too_big, Err(TextEditError::conflict()));
        let moved = check_same_editable_file(
            &entry("/b", 1, true),
            "/a",
            |_| panic!("different path is not read"),
        );
        assert_eq!(moved, Err(TextEditError::conflict()));
    }

    #[test]
    fn a_second_authorization_not_a_file_is_a_bad_request() {
        let old = b"old".to_vec();
        let base = hash(&old);
        let mut calls = 0;
        let result = write_edited_text_file(
            "/repo/a.txt",
            Some("new"),
            Some(&base),
            |path| {
                calls += 1;
                if calls == 1 {
                    Ok(entry(path, 3, true))
                } else {
                    Ok(entry(path, 0, false))
                }
            },
            |_| panic!("no read after non-file authorization"),
            hash,
            |text, _| text.as_bytes().to_vec(),
            |_, _| Ok(()),
        );
        assert_eq!(result, Err(TextEditError::bad_request(NOT_A_FILE_MESSAGE)));
    }

    #[test]
    fn encoder_receives_the_current_bytes_and_replacement_gets_encoded_bytes() {
        let old = b"old".to_vec();
        let base = hash(&old);
        let result = write_edited_text_file(
            "/repo/a.txt",
            Some("new"),
            Some(&base),
            |path| Ok(entry(path, 3, true)),
            |_| old.clone(),
            hash,
            |text, current| {
                assert_eq!(text, "new");
                assert_eq!(current, b"old");
                b"encoded!".to_vec()
            },
            |path, bytes| {
                assert_eq!(path, "/repo/a.txt");
                assert_eq!(bytes, b"encoded!");
                Ok(())
            },
        );
        assert_eq!(result, Ok(hash(b"encoded!")));
    }

    #[test]
    fn replace_error_propagates() {
        let old = b"old".to_vec();
        let base = hash(&old);
        let result = write_edited_text_file(
            "/repo/a.txt",
            Some("new"),
            Some(&base),
            |path| Ok(entry(path, 3, true)),
            |_| old.clone(),
            hash,
            |text, _| text.as_bytes().to_vec(),
            |_, _| Err(TextEditError::bad_request("rename failed")),
        );
        assert_eq!(result, Err(TextEditError::bad_request("rename failed")));
    }
}
