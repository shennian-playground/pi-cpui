//! Translated from pi-web lib/file-upload-client.ts (client core).

pub const MAX_UPLOAD_TOTAL_BYTES: usize = 100 * 1024 * 1024;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_upload_client_matches_source() {
        assert_eq!(MAX_UPLOAD_TOTAL_BYTES, 104_857_600);
    }
}
