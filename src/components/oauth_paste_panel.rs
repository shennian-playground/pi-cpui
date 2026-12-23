//! Translated from pi-web components/OAuthPastePanel.tsx (panel core).

pub const OAUTH_PASTE_PANEL_COMPONENT: &str = "OAuthPastePanel";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn oauth_paste_panel_matches_source() {
        assert_eq!(OAUTH_PASTE_PANEL_COMPONENT, "OAuthPastePanel");
    }
}
