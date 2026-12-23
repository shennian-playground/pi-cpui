//! Translated from pi-web lib/file-manage-client.ts (client core).

pub const FILE_ENTRY_DRAG_MIME: &str = "application/x-pi-web-file";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_manage_client_matches_source() {
        assert_eq!(FILE_ENTRY_DRAG_MIME, "application/x-pi-web-file");
    }
}
