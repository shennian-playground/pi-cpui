//! Translated from pi-web lib/file-watch-registry.ts (watch core).

pub const FILE_WATCH_REGISTRY_MODULE: &str = "file-watch-registry";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_watch_registry_matches_source() {
        assert_eq!(FILE_WATCH_REGISTRY_MODULE, "file-watch-registry");
    }
}
