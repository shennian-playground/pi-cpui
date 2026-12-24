//! Translated from pi-web app/api/web-plugins/route.ts (route core).

pub const ROUTE: &str = "app/api/web-plugins/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum WebPluginsDecision { RequestModule, CardList, ToolModule, NoCardForRequest, NoCardForTool }
pub fn web_plugins_decision(request_present:bool,request_card_found:bool,tool_present:bool,tool_card_found:bool)->WebPluginsDecision{
    if request_present {
        return if request_card_found {WebPluginsDecision::RequestModule} else {WebPluginsDecision::NoCardForRequest};
    }
    if !tool_present { return WebPluginsDecision::CardList; }
    if tool_card_found {WebPluginsDecision::ToolModule} else {WebPluginsDecision::NoCardForTool}
}
#[cfg(test)]
mod api_web_plugins_extra_tests {
    use super::*;
    #[test]
    fn decision_order_matches_source() {
        assert_eq!(web_plugins_decision(true,false,false,false),WebPluginsDecision::NoCardForRequest);
        assert_eq!(web_plugins_decision(false,false,false,false),WebPluginsDecision::CardList);
        assert_eq!(web_plugins_decision(false,false,true,false),WebPluginsDecision::NoCardForTool);
        assert_eq!(web_plugins_decision(false,false,true,true),WebPluginsDecision::ToolModule);
    }
}
