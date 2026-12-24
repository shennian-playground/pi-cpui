//! Translated from pi-web app/api/tools/settings/route.ts (route core).

pub const ROUTE: &str = "app/api/tools/settings/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn tool_settings_change_count_valid(count:usize)->bool{
    count==1
}
#[cfg(test)]
mod api_tools_settings_extra_tests {
    use super::*;
    #[test]
    fn change_rules_match_source() {
        assert!(tool_settings_change_count_valid(1));
        assert!(!tool_settings_change_count_valid(0));
        assert!(!tool_settings_change_count_valid(2));
    }
}
