//! Translated from pi-web lib/html-preview-sandbox.ts.

/// The iframe's sandbox attribute and the preview route's CSP sandbox. Never
/// `allow-same-origin`: the page must not run in Pi Web's origin.
pub const HTML_PREVIEW_SANDBOX: &str =
    "allow-scripts allow-forms allow-modals allow-popups allow-popups-to-escape-sandbox allow-downloads";

/// Where the preview route serves a token's folder: `<prefix><token>/<path>`.
pub const HTML_PREVIEW_PATH_PREFIX: &str = "/api/html-preview/";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sandbox_grants_the_documented_permissions() {
        let tokens: Vec<&str> = HTML_PREVIEW_SANDBOX.split(' ').collect();
        assert_eq!(tokens, vec![
            "allow-scripts",
            "allow-forms",
            "allow-modals",
            "allow-popups",
            "allow-popups-to-escape-sandbox",
            "allow-downloads",
        ]);
        assert!(!tokens.contains(&"allow-same-origin"));
        assert!(!tokens.contains(&"allow-top-navigation"));
    }

    #[test]
    fn prefix_matches_source() {
        assert_eq!(HTML_PREVIEW_PATH_PREFIX, "/api/html-preview/");
    }
}
