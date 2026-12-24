//! Translated from pi-web app/api/plugins/check/route.ts (route core).

pub const ROUTE: &str = "app/api/plugins/check/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn plugin_scope(scope:Option<&str>)->Option<&'static str>{
    match scope {
        Some("global")=>Some("global"),
        Some("project")=>Some("project"),
        _=>None,
    }
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum PluginCheckDecision { All, Single, PairingError, NotFound }
pub fn plugin_check_decision(has_source:bool,scope:Option<&str>,updates_len:usize)->PluginCheckDecision{
    let scope=plugin_scope(scope);
    if (has_source && scope.is_none()) || (!has_source && scope.is_some()) {
        return PluginCheckDecision::PairingError;
    }
    if has_source && scope.is_some() {
        if updates_len==0 { return PluginCheckDecision::NotFound; }
        return PluginCheckDecision::Single;
    }
    PluginCheckDecision::All
}
#[cfg(test)]
mod api_plugins_check_extra_tests {
    use super::*;
    #[test]
    fn pairing_rules_match_source() {
        assert_eq!(plugin_check_decision(true,None,1),PluginCheckDecision::PairingError);
        assert_eq!(plugin_check_decision(false,Some("global"),1),PluginCheckDecision::PairingError);
        assert_eq!(plugin_check_decision(true,Some("project"),0),PluginCheckDecision::NotFound);
        assert_eq!(plugin_check_decision(false,None,0),PluginCheckDecision::All);
    }
}
