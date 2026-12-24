//! Translated from pi-web app/api/subagents/[id]/route.ts (route core).

pub const ROUTE: &str = "app/api/subagents/[id]/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum SubagentActionDecision { Steer, Abort, MessageRequired, BadAction }
pub fn subagent_action_decision(action:Option<&str>,message:Option<&str>)->SubagentActionDecision{
    match action {
        Some("steer")=>{
            if message.map(|value|value.trim().is_empty()).unwrap_or(true) {
                SubagentActionDecision::MessageRequired
            } else { SubagentActionDecision::Steer }
        }
        Some("abort")=>SubagentActionDecision::Abort,
        _=>SubagentActionDecision::BadAction,
    }
}
#[cfg(test)]
mod api_subagents_id_extra_tests {
    use super::*;
    #[test]
    fn action_rules_match_source() {
        assert_eq!(subagent_action_decision(Some("steer"),Some("  ")),SubagentActionDecision::MessageRequired);
        assert_eq!(subagent_action_decision(Some("steer"),Some("go")),SubagentActionDecision::Steer);
        assert_eq!(subagent_action_decision(Some("abort"),None),SubagentActionDecision::Abort);
        assert_eq!(subagent_action_decision(Some("x"),None),SubagentActionDecision::BadAction);
    }
}
