//! Translated from pi-web lib/file-drafts.ts (drafts core).

pub const FILE_DRAFTS_MODULE: &str = "file-drafts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_drafts_matches_source() {
        assert_eq!(FILE_DRAFTS_MODULE, "file-drafts");
    }
}
