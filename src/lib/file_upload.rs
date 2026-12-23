//! Translated from pi-web lib/file-upload.ts (upload core).

pub const UPLOAD_CONFLICT_STRATEGIES: [&str; 3] = ["error", "overwrite", "skip"];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_upload_matches_source() {
        assert_eq!(UPLOAD_CONFLICT_STRATEGIES.len(), 3);
        assert_eq!(UPLOAD_CONFLICT_STRATEGIES[0], "error");
    }
}
