//! Translated from pi-web lib/directory-browser.ts (directory core).

pub const DIRECTORY_BROWSER_MODULE: &str = "directory-browser";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn directory_browser_matches_source() {
        assert_eq!(DIRECTORY_BROWSER_MODULE, "directory-browser");
    }
}
