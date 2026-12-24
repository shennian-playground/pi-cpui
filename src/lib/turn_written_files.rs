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

pub fn turn_written_files_export()->&'static str{
    "extractTurnWrittenFiles"
}
#[cfg(test)]
mod turn_written_files_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(turn_written_files_export(),"extractTurnWrittenFiles");
    }
}
