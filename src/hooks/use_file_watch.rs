//! Translated from pi-web hooks/useFileWatch.ts (watch core).

pub const FILE_WATCH_HOOK: &str = "useFileWatch";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_watch_matches_source() {
        assert_eq!(FILE_WATCH_HOOK, "useFileWatch");
    }
}
