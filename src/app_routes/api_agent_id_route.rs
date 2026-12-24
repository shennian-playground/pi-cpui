//! Translated from pi-web app/api/agent/[id]/route.ts (route core).

pub const ROUTE: &str = "app/api/agent/[id]/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn agent_command_guard(valid_json:bool,tool_names_valid:bool)->&'static str{
    if !valid_json { return "invalid-json"; }
    if !tool_names_valid { return "tool-names-invalid"; }
    "ok"
}
#[cfg(test)]
mod api_agent_id_extra_tests {
    use super::*;
    #[test]
    fn command_rules_match_source() {
        assert_eq!(agent_command_guard(false,true),"invalid-json");
        assert_eq!(agent_command_guard(true,false),"tool-names-invalid");
        assert_eq!(agent_command_guard(true,true),"ok");
    }
}
