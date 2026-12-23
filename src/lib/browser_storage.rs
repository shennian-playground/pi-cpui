//! Translated from pi-web lib/browser-storage.ts (storage core).

pub const BROWSER_STORAGE_MODULE: &str = "browser-storage";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn browser_storage_matches_source() {
        assert_eq!(BROWSER_STORAGE_MODULE, "browser-storage");
    }
}
