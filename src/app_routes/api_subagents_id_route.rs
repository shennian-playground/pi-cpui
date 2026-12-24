//! Translated from pi-web app/api/subagents/[id]/route.ts (route core).

pub const ROUTE: &str = "app/api/subagents/[id]/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const SUBAGENT_DYNAMIC: &str = "force-dynamic";

/// The refusals.
pub const SUBAGENT_NOT_FOUND: &str = "Subagent not found";
pub const SUBAGENT_NOT_FOUND_STATUS: u16 = 404;
pub const SUBAGENT_MESSAGE_REQUIRED: &str = "message required";
pub const SUBAGENT_BAD_ACTION: &str = "action must be steer or abort";
pub const SUBAGENT_BAD_REQUEST: u16 = 400;
pub const SUBAGENT_ERROR_STATUS: u16 = 500;

/// The answer keys.
pub const SUBAGENT_RUN_KEY: &str = "run";
pub const SUBAGENT_OK_KEY: &str = "ok";

/// The GET decision: a missing run is the 404, otherwise the run is answered.
pub fn subagent_get_decision(found: bool) -> Result<(), (u16, &'static str)> {
    if found {
        Ok(())
    } else {
        Err((SUBAGENT_NOT_FOUND_STATUS, SUBAGENT_NOT_FOUND))
    }
}

/// The POST answer: `{ ok: true, run }`.
pub fn subagent_post_body(run: &str) -> Vec<(String, String)> {
    vec![
        (SUBAGENT_OK_KEY.to_string(), "true".to_string()),
        (SUBAGENT_RUN_KEY.to_string(), run.to_string()),
    ]
}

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
        assert_eq!(subagent_get_decision(true), Ok(()));
        assert_eq!(subagent_get_decision(false), Err((404, "Subagent not found")));
        assert_eq!(subagent_post_body("{}"), vec![("ok".to_string(), "true".to_string()), ("run".to_string(), "{}".to_string())]);
        assert_eq!(SUBAGENT_MESSAGE_REQUIRED, "message required");
        assert_eq!(SUBAGENT_BAD_ACTION, "action must be steer or abort");
        assert_eq!(SUBAGENT_DYNAMIC, "force-dynamic");
    }
}
