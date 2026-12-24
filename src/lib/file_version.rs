//! Translated from pi-web lib/file-version.ts.
//!
//! A watched file's version (size and modification time), so a viewer that
//! reconnects its watch does not reload an unchanged image, recording or PDF.

/// How often a file watch sends a `ping` event.
pub const FILE_WATCH_HEARTBEAT_MS: u64 = 30_000;

/// The `{ size, mtime }` meta fields the version is made from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileVersionMeta {
    pub size: Option<u64>,
    pub mtime: Option<String>,
}

/// `fileVersion(meta)`: `"<size>:<mtime>"`, or None when either part is missing.
pub fn file_version(meta: Option<&FileVersionMeta>) -> Option<String> {
    let meta = meta?;
    let size = meta.size?;
    let mtime = meta.mtime.as_ref()?;
    Some(format!("{size}:{mtime}"))
}

/// `fileVersionChanged(shown, next)`: a null on either side counts as a change.
pub fn file_version_changed(shown: Option<&str>, next: Option<&str>) -> bool {
    match (shown, next) {
        (Some(shown), Some(next)) => shown != next,
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meta(size: Option<u64>, mtime: Option<&str>) -> FileVersionMeta {
        FileVersionMeta { size, mtime: mtime.map(str::to_string) }
    }

    #[test]
    fn heartbeat_matches_source() {
        assert_eq!(FILE_WATCH_HEARTBEAT_MS, 30_000);
    }

    #[test]
    fn version_requires_both_parts() {
        assert_eq!(file_version(Some(&meta(Some(5), Some("t")))).as_deref(), Some("5:t"));
        assert_eq!(file_version(Some(&meta(None, Some("t")))), None);
        assert_eq!(file_version(Some(&meta(Some(5), None))), None);
        assert_eq!(file_version(None), None);
    }

    #[test]
    fn change_requires_two_equal_strings() {
        assert!(!file_version_changed(Some("1:a"), Some("1:a")));
        assert!(file_version_changed(Some("1:a"), Some("2:a")));
        assert!(file_version_changed(None, Some("1:a")));
        assert!(file_version_changed(Some("1:a"), None));
        assert!(file_version_changed(None, None));
    }
}
