//! Translated from pi-web lib/regular-file.ts, function by function:
//! `OPEN_FLAGS` (`O_RDONLY | (O_NONBLOCK || 0)` — "Windows defines no
//! O_NONBLOCK; it has no FIFOs either"), `PROJECT_SETTINGS_MAX_BYTES = 1024 *
//! 1024` (the largest trusted project `.pi/settings.json` a read path such as
//! `GET /api/mcp` parses), `isMissing` (`ENOENT` or `ENOTDIR`), and
//! `readRegularFileText(path, maxBytes)` — the path is opened once and
//! checked through what was opened (`fstatSync`): a missing file (those two
//! codes) is `undefined`, any other open error propagates; a non-regular file
//! throws `${path} is not a regular file` (so a FIFO, which `readFileSync`
//! would wait on, or `/dev/zero` is never read); without `maxBytes` the file is
//! read as UTF-8; with it, `stats.size > maxBytes` throws `${path} is larger
//! than ${maxBytes} bytes` and the read stops at `maxBytes + 1` bytes ("a file
//! still growing past it is refused rather than cut short"), each chunk at
//! most 64 KiB, `read === 0` ending it, more than `maxBytes` read throwing the
//! same message; the descriptor is always closed.
//!
//! TODO(untranslated): `openSync`/`fstatSync`/`readSync`/`readFileSync`/
//! `closeSync` and the OS file modes — the filesystem; the open-once rule, the
//! missing-file codes, the limit arithmetic and both messages are below.

pub const MODULE: &str = "lib/regular-file.ts";

/// The largest trusted `.pi/settings.json` a read path parses.
pub const PROJECT_SETTINGS_MAX_BYTES: usize = 1024 * 1024;
/// The chunk size the bounded read uses: `64 * 1024`.
pub const READ_CHUNK_BYTES: usize = 64 * 1024;
/// The two error codes that mean "nothing there".
pub const MISSING_CODES: [&str; 2] = ["ENOENT", "ENOTDIR"];
/// The two error messages, with the values filled in by the caller.
pub const NOT_REGULAR_FILE_SUFFIX: &str = " is not a regular file";
pub const LARGER_THAN_PREFIX: &str = " is larger than ";
pub const LARGER_THAN_SUFFIX: &str = " bytes";

/// `isMissing(error)`: `ENOENT` or `ENOTDIR`.
pub fn is_missing(code: Option<&str>) -> bool {
    code.map(|code| MISSING_CODES.contains(&code)).unwrap_or(false)
}

/// What the bounded read does with the file's size before reading: the
/// `stats.size > maxBytes` guard.
pub fn exceeds_limit(size: u64, max_bytes: Option<u64>) -> bool {
    match max_bytes {
        Some(max) => size > max,
        None => false,
    }
}

/// The read loop's limit: `maxBytes + 1` — one byte past, so a file still
/// growing past the limit is refused rather than cut short.
pub fn read_limit(max_bytes: u64) -> u64 {
    max_bytes.saturating_add(1)
}

/// The next chunk's size: `Math.min(limit - length, 64 * 1024)`.
pub fn next_chunk_size(limit: u64, already_read: u64) -> usize {
    let remaining = limit.saturating_sub(already_read);
    remaining.min(READ_CHUNK_BYTES as u64) as usize
}

/// The post-read guard: `length > maxBytes` throws.
pub fn read_exceeds_limit(read_length: u64, max_bytes: u64) -> bool {
    read_length > max_bytes
}

/// The error message for a file over the limit: `${path} is larger than
/// ${maxBytes} bytes`.
pub fn larger_than_message(path: &str, max_bytes: u64) -> String {
    format!("{path}{LARGER_THAN_PREFIX}{max_bytes}{LARGER_THAN_SUFFIX}")
}

/// The error message for a non-regular file: `${path} is not a regular file`.
pub fn not_regular_file_message(path: &str) -> String {
    format!("{path}{NOT_REGULAR_FILE_SUFFIX}")
}

/// The outcome of `readRegularFileText`'s decisions, given the OS answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegularFileOutcome {
    /// The path was missing (ENOENT/ENOTDIR): `undefined`.
    Missing,
    /// The read succeeded.
    Text(String),
    /// A refusal: not a regular file, over the limit, or another open error.
    Error(String),
}

/// The whole decision, with the OS parts as callbacks: `open` returns `Err`
/// with an errno code, `is_regular` and `size` come from the fstat, `read`
/// yields the bytes (bounded by `max_bytes` when given).
pub fn read_regular_file_decision(
    path: &str,
    max_bytes: Option<u64>,
    open: impl Fn(&str) -> Result<(), Option<String>>,
    is_regular: impl Fn() -> bool,
    size: impl Fn() -> u64,
    read: impl Fn(u64) -> String,
) -> RegularFileOutcome {
    if let Err(code) = open(path) {
        return match code.as_deref() {
            Some(code) if is_missing(Some(code)) => RegularFileOutcome::Missing,
            other => RegularFileOutcome::Error(format!(
                "{path}: {}",
                other.unwrap_or_else(|| "open failed".to_string())
            )),
        };
    }
    if !is_regular() {
        return RegularFileOutcome::Error(not_regular_file_message(path));
    }
    match max_bytes {
        None => RegularFileOutcome::Text(read(u64::MAX)),
        Some(max) => {
            if exceeds_limit(size(), Some(max)) {
                return RegularFileOutcome::Error(larger_than_message(path, max));
            }
            let limit = read_limit(max);
            let text = read(limit);
            if read_exceeds_limit(text.len() as u64, max) {
                return RegularFileOutcome::Error(larger_than_message(path, max));
            }
            RegularFileOutcome::Text(text)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_constants_match_source() {
        assert_eq!(PROJECT_SETTINGS_MAX_BYTES, 1024 * 1024);
        assert_eq!(READ_CHUNK_BYTES, 65536);
        assert_eq!(MISSING_CODES, ["ENOENT", "ENOTDIR"]);
        assert_eq!(NOT_REGULAR_FILE_SUFFIX, " is not a regular file");
        assert_eq!(LARGER_THAN_PREFIX, " is larger than ");
        assert_eq!(LARGER_THAN_SUFFIX, " bytes");
    }

    #[test]
    fn the_missing_codes_match_source() {
        assert!(is_missing(Some("ENOENT")));
        assert!(is_missing(Some("ENOTDIR")));
        assert!(!is_missing(Some("EACCES")));
        assert!(!is_missing(None));
    }

    #[test]
    fn the_limit_arithmetic_matches_source() {
        assert!(!exceeds_limit(10, None));
        assert!(!exceeds_limit(1024, Some(1024)));
        assert!(exceeds_limit(1025, Some(1024)));
        // The limit is one byte past, so a file growing past it is caught.
        assert_eq!(read_limit(1024), 1025);
        // Chunks are at most 64 KiB and never past the limit.
        assert_eq!(next_chunk_size(1025, 0), 1025);
        assert_eq!(next_chunk_size(200_000, 0), READ_CHUNK_BYTES);
        assert_eq!(next_chunk_size(200_000, 150_000), 50_000);
        assert_eq!(next_chunk_size(100, 100), 0);
        // A read longer than the bound is refused.
        assert!(!read_exceeds_limit(1024, 1024));
        assert!(read_exceeds_limit(1025, 1024));
        assert_eq!(
            larger_than_message("/p", 1024),
            "/p is larger than 1024 bytes"
        );
        assert_eq!(not_regular_file_message("/p"), "/p is not a regular file");
    }

    #[test]
    fn a_missing_path_is_undefined() {
        let outcome = read_regular_file_decision(
            "/p",
            None,
            |_| Err(Some("ENOENT".into())),
            || true,
            || 0,
            |_| String::new(),
        );
        assert_eq!(outcome, RegularFileOutcome::Missing);
        let outcome = read_regular_file_decision(
            "/p",
            None,
            |_| Err(Some("ENOTDIR".into())),
            || true,
            || 0,
            |_| String::new(),
        );
        assert_eq!(outcome, RegularFileOutcome::Missing);
        // Another open error propagates.
        let outcome = read_regular_file_decision(
            "/p",
            None,
            |_| Err(Some("EACCES".into())),
            || true,
            || 0,
            |_| String::new(),
        );
        assert!(matches!(outcome, RegularFileOutcome::Error(_)));
    }

    #[test]
    fn a_fifo_or_device_is_refused_before_reading() {
        let outcome = read_regular_file_decision(
            "/dev/zero",
            None,
            |_| Ok(()),
            || false,
            || 0,
            |_| "should not read".to_string(),
        );
        assert_eq!(
            outcome,
            RegularFileOutcome::Error("/dev/zero is not a regular file".to_string())
        );
    }

    #[test]
    fn the_size_guard_and_the_read_guard_both_refuse() {
        // Too large by its stat.
        let outcome = read_regular_file_decision(
            "/p",
            Some(10),
            |_| Ok(()),
            || true,
            || 11,
            |_| "x".repeat(5),
        );
        assert_eq!(
            outcome,
            RegularFileOutcome::Error("/p is larger than 10 bytes".to_string())
        );
        // Small by its stat, but the file grew past the limit while reading.
        let outcome = read_regular_file_decision(
            "/p",
            Some(10),
            |_| Ok(()),
            || true,
            || 5,
            |limit| "x".repeat(limit.min(11) as usize),
        );
        assert_eq!(
            outcome,
            RegularFileOutcome::Error("/p is larger than 10 bytes".to_string())
        );
        // Within the limit: the text.
        let outcome = read_regular_file_decision(
            "/p",
            Some(10),
            |_| Ok(()),
            || true,
            || 5,
            |_| "hello".to_string(),
        );
        assert_eq!(outcome, RegularFileOutcome::Text("hello".to_string()));
        // No bound at all: read to the end.
        let outcome = read_regular_file_decision(
            "/p",
            None,
            |_| Ok(()),
            || true,
            || 999,
            |limit| format!("len={}", limit == u64::MAX),
        );
        assert_eq!(outcome, RegularFileOutcome::Text("len=true".to_string()));
    }
}
