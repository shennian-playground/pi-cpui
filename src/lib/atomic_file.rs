//! Translated from pi-web lib/atomic-file.ts.
//!
//! Replace a file atomically: bytes land in a sibling temp file that is then
//! renamed onto the destination, so a process killed mid-write leaves the old
//! file whole. The caller must create the parent directory first.

use std::io::Write;
use std::path::{Path, PathBuf};

/// Mode for files that may hold credentials.
pub const PRIVATE_FILE_MODE: u32 = 0o600;
/// Pi's default mode for a new session file, applied through the umask.
pub const SESSION_FILE_DEFAULT_MODE: u32 = 0o644;

/// `.${basename}-${uuid}.tmp` from the source.
pub fn atomic_temp_file_name(base_name: &str, uuid: &str) -> String {
    format!(".{base_name}-{uuid}.tmp")
}

/// Sibling temp path next to `path`.
pub fn atomic_temp_path(path: &Path, uuid: &str) -> PathBuf {
    let base = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    path.parent()
        .unwrap_or_else(|| Path::new("."))
        .join(atomic_temp_file_name(&base, uuid))
}

/// A UUID-like unique token. The source uses `crypto.randomUUID()`; the exact
/// value is irrelevant (only uniqueness within the directory matters), so this
/// combines pid, time and a process-local counter.
fn unique_token() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let counter = COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    format!("{:x}-{:x}-{:x}", std::process::id(), nanos, counter)
}

/// `writeFileAtomicSync(path, contents, mode, exactMode)`.
///
/// The temp file is created with `create_new` (JS flag `wx`) and written at
/// 0600 when an exact mode is requested, then chmod'ed after the bytes land so
/// secret text is never readable by others meanwhile.
pub fn write_file_atomic_sync(
    path: &Path,
    contents: &str,
    mode: u32,
    exact_mode: bool,
) -> std::io::Result<()> {
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};

    let temp_path = atomic_temp_path(path, &unique_token());
    let result = (|| -> std::io::Result<()> {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(if exact_mode { PRIVATE_FILE_MODE } else { mode })
            .open(&temp_path)?;
        file.write_all(contents.as_bytes())?;
        // `flush: true` keeps the bytes durable before the rename.
        file.sync_all()?;
        drop(file);
        if exact_mode {
            std::fs::set_permissions(&temp_path, std::fs::Permissions::from_mode(mode))?;
        }
        std::fs::rename(&temp_path, path)
    })();

    // `finally { unlink(tempPath) }`: a missing temp file is fine; any other
    // unlink error is only rethrown when the operation itself succeeded.
    let operation_failed = result.is_err();
    match std::fs::remove_file(&temp_path) {
        Ok(()) => {}
        Err(error) => {
            if error.kind() != std::io::ErrorKind::NotFound && !operation_failed {
                return Err(error);
            }
        }
    }
    result
}

/// `writePrivateFileAtomicSync`: replace a file atomically without exposing
/// credentials through default process permissions.
pub fn write_private_file_atomic_sync(path: &Path, contents: &str) -> std::io::Result<()> {
    write_file_atomic_sync(path, contents, PRIVATE_FILE_MODE, false)
}

/// `writeSessionFileAtomicSync`: replace an existing session file keeping the
/// mode pi gave it; a new file gets 0644 through the umask. A symlinked
/// session file keeps its link: the bytes replace the file it points at.
pub fn write_session_file_atomic_sync(path: &Path, contents: &str) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    let target = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    match std::fs::metadata(&target) {
        Ok(metadata) => {
            let existing_mode = metadata.permissions().mode() & 0o777;
            write_file_atomic_sync(&target, contents, existing_mode, true)
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            write_file_atomic_sync(&target, contents, SESSION_FILE_DEFAULT_MODE, false)
        }
        Err(error) => Err(error),
    }
}

/// `writeFileExactModeAtomicSync`: replace a file atomically and give it
/// exactly `mode`, whatever the umask.
pub fn write_file_exact_mode_atomic_sync(
    path: &Path,
    contents: &str,
    mode: u32,
) -> std::io::Result<()> {
    write_file_atomic_sync(path, contents, mode, true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "pi-cpui-atomic-{tag}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn temp_name_matches_source_format() {
        assert_eq!(atomic_temp_file_name("session.json", "abc"), ".session.json-abc.tmp");
    }

    #[test]
    fn temp_path_is_a_sibling() {
        let path = Path::new("/data/sessions/s1.json");
        assert_eq!(
            atomic_temp_path(path, "u"),
            PathBuf::from("/data/sessions/.s1.json-u.tmp")
        );
    }

    #[test]
    fn private_write_replaces_existing_contents_and_keeps_0600() {
        let dir = temp_dir("private");
        let path = dir.join("secret.txt");
        write_private_file_atomic_sync(&path, "old").unwrap();
        write_private_file_atomic_sync(&path, "hello").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "hello");
        assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn exact_mode_overrides_umask() {
        let dir = temp_dir("exact");
        let path = dir.join("run.sh");
        write_file_exact_mode_atomic_sync(&path, "#!/bin/sh\n", 0o755).unwrap();
        assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o755);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn session_write_keeps_existing_mode() {
        let dir = temp_dir("session");
        let path = dir.join("session.jsonl");
        std::fs::write(&path, "old").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o640)).unwrap();
        write_session_file_atomic_sync(&path, "new").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "new");
        assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o640);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn session_write_creates_new_file_with_default_mode() {
        let dir = temp_dir("session-new");
        let path = dir.join("session.jsonl");
        write_session_file_atomic_sync(&path, "fresh").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "fresh");
        // 0644 through the umask: at most those bits, never the private 0600-only mode.
        let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode & !0o644, 0, "mode {mode:o}");
        assert_eq!(mode & 0o600, 0o600, "mode {mode:o}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn write_requires_parent_directory() {
        let dir = temp_dir("missing-parent");
        let path = dir.join("absent").join("file.txt");
        assert!(write_private_file_atomic_sync(&path, "x").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
