//! Translated from pi-web lib/side-tool-policy.ts.
//!
//! ADR 0007 (revised): a side chat's request names the parent's full tool list, so
//! its prompt prefix matches the parent's and the parent's prompt cache is reused.
//! The side chat itself runs only the parent's read-mostly tools; this policy
//! enforces that at call time. Blocking instead of unregistering is what keeps the
//! prefix identical: an allow-list would make pi record a tool delta, which
//! providers that fold updates into the head would turn into a different prefix
//! from token one.

/// `SIDE_TOOL_POLICY_EXTENSION_NAME`.
pub const SIDE_TOOL_POLICY_EXTENSION_NAME: &str = "pi-web-side-tool-policy";

/// `sideToolBlockReason()`: the message a blocked call is answered with.
pub fn side_tool_block_reason(tool_name: &str, runnable: &[String]) -> String {
    let runs = if runnable.is_empty() {
        "runs no tools".to_string()
    } else {
        format!("only runs {}", runnable.join(", "))
    };
    format!(
        "\"{}\" was blocked: this side chat {} (ADR 0007).",
        tool_name, runs
    )
}

/// What the policy answers a `tool_call` event with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SideToolCallDecision {
    /// `undefined`: the call runs unchanged.
    Allow,
    /// `{ block: true, reason }`.
    Block(String),
}

/// The `tool_call` handler of a side chat's session: it blocks every call to a
/// tool outside `runnable` (`sideExecutableToolNames()`: the parent's tools, its
/// pin first, cut down to `SIDE_TOOLS`), whatever tools its request named, and lets
/// the rest through unchanged. The list is exact, not `SIDE_TOOLS`: the request
/// names the parent's recorded loadout, which behind a Read-only pin still holds
/// `bash`. Nested calls (a tool calling another) reach `tool_call` too.
pub fn side_tool_call_decision(tool_name: &str, runnable: &[String]) -> SideToolCallDecision {
    if runnable.iter().any(|name| name == tool_name) {
        return SideToolCallDecision::Allow;
    }
    SideToolCallDecision::Block(side_tool_block_reason(tool_name, runnable))
}

// TODO(untranslated): createSideChatToolPolicyExtension — the `InlineExtension`
// object (`{ name, hidden: true, factory: (pi) => pi.on("tool_call", …) }`) is the
// SDK's extension registry. The policy itself is
// `side_tool_call_decision()` above.

#[cfg(test)]
mod tests {
    use super::*;

    fn runnable(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| name.to_string()).collect()
    }

    #[test]
    fn a_listed_tool_runs_and_another_is_blocked_with_its_reason() {
        let tools = runnable(&["read", "grep"]);
        assert_eq!(side_tool_call_decision("read", &tools), SideToolCallDecision::Allow);
        assert_eq!(
            side_tool_call_decision("bash", &tools),
            SideToolCallDecision::Block(
                "\"bash\" was blocked: this side chat only runs read, grep (ADR 0007).".to_string()
            )
        );
    }

    #[test]
    fn an_empty_list_says_so() {
        assert_eq!(
            side_tool_block_reason("bash", &[]),
            "\"bash\" was blocked: this side chat runs no tools (ADR 0007)."
        );
        assert_eq!(
            side_tool_call_decision("read", &[]),
            SideToolCallDecision::Block(
                "\"read\" was blocked: this side chat runs no tools (ADR 0007).".to_string()
            )
        );
    }

    #[test]
    fn the_extension_is_named_and_hidden() {
        assert_eq!(SIDE_TOOL_POLICY_EXTENSION_NAME, "pi-web-side-tool-policy");
    }
}

#[cfg(test)]
mod side_tool_policy_depth_tests {
    use super::*;

    #[test]
    fn the_check_is_exact_and_case_sensitive() {
        let tools = vec!["read".to_string(), "codemode".to_string()];
        assert_eq!(side_tool_call_decision("read", &tools), SideToolCallDecision::Allow);
        assert_eq!(side_tool_call_decision("codemode", &tools), SideToolCallDecision::Allow);
        assert!(matches!(
            side_tool_call_decision("Read", &tools),
            SideToolCallDecision::Block(_)
        ));
        assert!(matches!(
            side_tool_call_decision("read ", &tools),
            SideToolCallDecision::Block(_)
        ));
    }

    #[test]
    fn the_reason_joins_the_list_verbatim_even_with_duplicates() {
        let tools = vec!["read".to_string(), "read".to_string()];
        assert_eq!(
            side_tool_block_reason("bash", &tools),
            "\"bash\" was blocked: this side chat only runs read, read (ADR 0007)."
        );
    }

    #[test]
    fn a_blocked_call_carries_the_tool_name_in_quotes() {
        let decision = side_tool_call_decision("web_search", &["read".to_string()]);
        match decision {
            SideToolCallDecision::Block(reason) => {
                assert!(reason.starts_with("\"web_search\" was blocked:"));
            }
            SideToolCallDecision::Allow => panic!("expected a block"),
        }
    }
}
