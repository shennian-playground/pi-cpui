//! Translated from pi-web lib/open-in-file-manager.ts (file core).

pub const OPEN_IN_FILE_MANAGER_MODULE: &str = "open-in-file-manager";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn open_in_file_manager_matches_source() {
        assert_eq!(OPEN_IN_FILE_MANAGER_MODULE, "open-in-file-manager");
    }
}
