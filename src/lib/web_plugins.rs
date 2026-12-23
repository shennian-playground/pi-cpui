//! Translated from pi-web lib/web-plugins.ts (session core).

pub const WEB_CARD_CHANNEL: &str = "pi-web/v1/tool-card";
pub const WEB_CLAIM_CHANNEL: &str = "pi-web/v1/claim-ui";
pub const WEB_CARD_MAX_BYTES: usize = 2 * 1024 * 1024;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn web_plugins_matches_source() {
        assert_eq!(WEB_CARD_CHANNEL, "pi-web/v1/tool-card");
        assert_eq!(WEB_CARD_MAX_BYTES, 2097152);
    }
}
