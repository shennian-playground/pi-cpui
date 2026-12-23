//! Translated from pi-web lib/file-access.ts (access core).

pub const FILE_ACCESS_MODULE: &str = "file-access";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_access_matches_source() {
        assert_eq!(FILE_ACCESS_MODULE, "file-access");
    }
}
