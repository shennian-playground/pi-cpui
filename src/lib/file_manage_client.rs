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

pub fn file_entry_drag_mime()->&'static str{
    "application/x-pi-web-file"
}
#[cfg(test)]
mod file_manage_client_extra_tests {
    use super::*;
    #[test]
    fn mime_rules_match_source() {
        assert_eq!(file_entry_drag_mime(),"application/x-pi-web-file");
    }
}
