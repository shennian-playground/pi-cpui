//! Translated from pi-web lib/file-version.ts (version core).

pub const FILE_WATCH_HEARTBEAT_MS: u64 = 30_000;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_version_matches_source() {
        assert_eq!(FILE_WATCH_HEARTBEAT_MS, 30_000);
    }
}
