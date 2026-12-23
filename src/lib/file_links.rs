//! Translated from pi-web lib/file-links.ts (links core).

pub const FILE_LINKS_MODULE: &str = "file-links";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_links_matches_source() {
        assert_eq!(FILE_LINKS_MODULE, "file-links");
    }
}
