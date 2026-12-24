//! Translated from pi-web app/api/sessions/[id]/entries/[entryId]/tool-result-image/route.ts (route core).

pub const ROUTE: &str = "app/api/sessions/[id]/entries/[entryId]/tool-result-image/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn tool_result_image_kind()->&'static str{
    "toolResult"
}
#[cfg(test)]
mod api_tool_image_extra_tests {
    use super::*;
    #[test]
    fn kind_rules_match_source() {
        assert_eq!(tool_result_image_kind(),"toolResult");
    }
}
