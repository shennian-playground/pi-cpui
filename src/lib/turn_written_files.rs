//! Translated from pi-web lib/turn-written-files.ts (session core).

pub const TURN_WRITTEN_FILES_MODULE: &str = "turn-written-files";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn turn_written_files_matches_source() {
        assert_eq!(TURN_WRITTEN_FILES_MODULE, "turn-written-files");
    }
}
