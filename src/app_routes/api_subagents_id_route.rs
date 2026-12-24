//! Translated from pi-web app/api/subagents/[id]/route.ts (route core).
//!
//! GET one subagent run.
//! POST `{ action: "steer" | "abort", message? }` steers or aborts it, and
//! answers `{ ok: true, run }`.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/subagents/[id]/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const SUBAGENT_ID_DYNAMIC: &str = "force-dynamic";

/// The error bodies, in source order.
pub const SUBAGENT_NOT_FOUND: &str = "Subagent not found";
pub const SUBAGENT_MESSAGE_REQUIRED: &str = "message required";
pub const SUBAGENT_ACTION_INVALID: &str = "action must be steer or abort";

/// The actions.
pub const SUBAGENT_ACTIONS: [&str; 2] = ["steer", "abort"];

/// The answer keys.
pub const SUBAGENT_RUN_KEY: &str = "run";
pub const SUBAGENT_OK_KEY: &str = "ok";

/// `typeof body.message === "string" && !body.message.trim()` — a blank steer
/// is refused.
pub fn steer_message_valid(message: Option<&str>) -> bool {
    message.map(|message| !message.trim().is_empty()).unwrap_or(false)
}

/// The action dispatch: `steer`, `abort`, anything else.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubagentAction {
    Steer,
    Abort,
    Unknown,
}

pub fn subagent_action(action: &str) -> SubagentAction {
    match action {
        "steer" => SubagentAction::Steer,
        "abort" => SubagentAction::Abort,
        _ => SubagentAction::Unknown,
    }
}

/// The GET flow: NotFound (404), Found, Failed (500).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubagentGetDecision {
    NotFound,
    Found,
    Failed,
}

pub fn subagent_get_decision(run_found: bool, ok: bool) -> SubagentGetDecision {
    if !run_found {
        return SubagentGetDecision::NotFound;
    }
    if ok {
        SubagentGetDecision::Found
    } else {
        SubagentGetDecision::Failed
    }
}

/// The POST flow, in source order: BadMessage (400), BadAction (400),
/// Done (`{ ok: true, run }`), Failed (`httpErrorStatus(error)`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubagentPostDecision {
    BadMessage,
    BadAction,
    Done,
    Failed,
}

pub fn subagent_post_decision(
    action: SubagentAction,
    message_valid: bool,
    ok: bool,
) -> SubagentPostDecision {
    if action == SubagentAction::Steer && !message_valid {
        return SubagentPostDecision::BadMessage;
    }
    if action == SubagentAction::Unknown {
        return SubagentPostDecision::BadAction;
    }
    if ok {
        SubagentPostDecision::Done
    } else {
        SubagentPostDecision::Failed
    }
}

// TODO(untranslated): abortSubagent/getSubagentRun/steerSubagent
// (lib/rpc-manager.ts), errorMessage/httpErrorStatus (lib/errors.ts), and
// NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn action_dispatch() {
        assert_eq!(subagent_action("steer"), SubagentAction::Steer);
        assert_eq!(subagent_action("abort"), SubagentAction::Abort);
        assert_eq!(subagent_action("stop"), SubagentAction::Unknown);
        assert_eq!(SUBAGENT_ACTIONS, ["steer", "abort"]);
    }
    #[test]
    fn message_rules() {
        assert!(steer_message_valid(Some("hi")));
        assert!(!steer_message_valid(Some("   ")));
        assert!(!steer_message_valid(None));
    }
    #[test]
    fn decisions() {
        assert_eq!(subagent_get_decision(false, true), SubagentGetDecision::NotFound);
        assert_eq!(subagent_get_decision(true, true), SubagentGetDecision::Found);
        assert_eq!(subagent_get_decision(true, false), SubagentGetDecision::Failed);
        assert_eq!(subagent_post_decision(SubagentAction::Steer, false, true), SubagentPostDecision::BadMessage);
        assert_eq!(subagent_post_decision(SubagentAction::Unknown, true, true), SubagentPostDecision::BadAction);
        assert_eq!(subagent_post_decision(SubagentAction::Abort, false, true), SubagentPostDecision::Done);
        assert_eq!(subagent_post_decision(SubagentAction::Steer, true, false), SubagentPostDecision::Failed);
    }
    #[test]
    fn texts_and_constants() {
        assert_eq!(SUBAGENT_NOT_FOUND, "Subagent not found");
        assert_eq!(SUBAGENT_MESSAGE_REQUIRED, "message required");
        assert_eq!(SUBAGENT_ACTION_INVALID, "action must be steer or abort");
        assert_eq!(SUBAGENT_RUN_KEY, "run");
        assert_eq!(SUBAGENT_OK_KEY, "ok");
        assert_eq!(SUBAGENT_ID_DYNAMIC, "force-dynamic");
    }
}
