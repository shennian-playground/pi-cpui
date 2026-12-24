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

pub fn is_web_card_tool_name(value:&str)->bool{
    !value.is_empty() && value.chars().count()<=128 && value.chars().all(|ch|ch.is_ascii_alphanumeric() || matches!(ch,'_'|'.'|':'|'-'))
}
pub fn is_web_card_entry(value:&str)->bool{
    !value.is_empty() && value.chars().count()<=1024 && !value.contains('\0')
}
pub fn web_card_placement(value:Option<&str>)->Option<&str>{
    match value {
        None=>Some("float"),
        Some("float")=>Some("float"),
        Some("panel")=>Some("panel"),
        _=>None,
    }
}
#[cfg(test)]
mod web_plugins_extra_tests {
    use super::*;
    #[test]
    fn web_plugin_rules_match_source() {
        assert!(is_web_card_tool_name("mcp__server.tool-1"));
        assert!(!is_web_card_tool_name("bad/name"));
        assert!(is_web_card_entry("card.tsx"));
        assert_eq!(web_card_placement(None),Some("float"));
        assert_eq!(web_card_placement(Some("side")),None);
    }
}
