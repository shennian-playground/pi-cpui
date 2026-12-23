//! Translated from pi-web lib/html-preview-sandbox.ts (sandbox core).

pub const HTML_PREVIEW_PATH_PREFIX: &str = "/api/html-preview/";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn html_preview_sandbox_matches_source() {
        assert_eq!(HTML_PREVIEW_PATH_PREFIX, "/api/html-preview/");
    }
}
