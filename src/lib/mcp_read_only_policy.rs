//! Translated from pi-web `lib/mcp-read-only-policy.ts`: the MCP side of a read-only tool
//! selection.
//!
//! A Read-only session pins coding tools that cannot change anything, but MCP tools stay
//! callable beside them, directly or from a codemode script. While such a selection is pinned,
//! this policy blocks every MCP tool its server does not mark `readOnlyHint: true` (ADR 0006,
//! "Safety → Read-only"). The hint comes from the server: the policy keeps the model from
//! writing through a tool by mistake, it does not defend against a malicious server.
//!
//! TODO(untranslated): `InlineExtension`/`pi.on("tool_call")`/`pi.getAllTools()` — the crate has
//! no pi extension host, so the handlers are the `decide()` methods of
//! `ReadOnlyMcpPolicy`/`SubagentMcpPolicy`, and the tool a call names is looked up by the
//! caller.
//! TODO(untranslated): `readSessionToolSelection(ctx.sessionManager.getEntries())`
//! (`lib/session-tool-selection.ts`) — the pinned selection comes in as `selection`.
//! TODO(untranslated): `SDK_BUILTIN_TOOLS` (`lib/subagents.ts`, not in this line's manifest) —
//! the list is repeated here; integration should import it from the translated `subagents`.

use crate::lib::mcp_command::MCP_EXTENSION_PATH;

pub const MODULE: &str = "lib/mcp-read-only-policy.ts";

pub const WRITE_CAPABLE_TOOLS: [&str; 4] = ["bash", "powershell", "edit", "write"];
pub const MCP_TOOL_PREFIX: &str = "mcp__";

/// `SDK_BUILTIN_TOOLS` (`lib/subagents.ts`): pi's own tools.
pub const SDK_BUILTIN_TOOLS: [&str; 8] = [
    "read",
    "bash",
    "powershell",
    "edit",
    "write",
    "grep",
    "find",
    "ls",
];

pub const READ_ONLY_MCP_POLICY_EXTENSION_NAME: &str = "pi-web-read-only-mcp";
pub const SUBAGENT_MCP_POLICY_EXTENSION_NAME: &str = "pi-web-subagent-mcp-policy";

/// The part of a registered tool the policy reads (`ToolInfo`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ToolInfo {
    pub name: String,
    /// `sourceInfo?.path`: the extension that registered it.
    pub source_path: Option<String>,
    /// `annotations?.readOnlyHint`: the server's word that it changes nothing.
    pub read_only_hint: Option<bool>,
}

impl ToolInfo {
    pub fn new(name: &str, source_path: Option<&str>, read_only_hint: Option<bool>) -> Self {
        Self {
            name: name.to_string(),
            source_path: source_path.map(|path| path.to_string()),
            read_only_hint,
        }
    }
}

/// Whether a pinned tool selection is read-only: it names tools, and none of them can write or
/// run commands. The Read-only preset is one; so is a subset of it. No pin (pi's configured
/// tools) is not.
pub fn is_read_only_selection(tools: Option<&[String]>) -> bool {
    match tools {
        Some(tools) => {
            !tools.is_empty()
                && !tools
                    .iter()
                    .any(|name| WRITE_CAPABLE_TOOLS.contains(&name.as_str()))
        }
        None => false,
    }
}

/// A coding tool that can write files or run commands.
pub fn is_write_capable_tool(name: &str) -> bool {
    WRITE_CAPABLE_TOOLS.contains(&name)
}

/// A tool the MCP extension registered, or one named like an MCP tool by another MCP extension.
pub fn is_mcp_tool(tool: &ToolInfo) -> bool {
    tool.source_path.as_deref() == Some(MCP_EXTENSION_PATH)
        || tool.name.starts_with(MCP_TOOL_PREFIX)
}

pub fn read_only_mcp_block_reason(tool_name: &str) -> String {
    format!(
        "This session uses a read-only tool selection, and the MCP server does not mark \"{tool_name}\" as read-only (readOnlyHint), so the call was blocked. Switch the session to a preset that allows changes to use it."
    )
}

pub fn subagent_read_only_mcp_block_reason(tool_name: &str) -> String {
    format!(
        "This subagent's profile gives it read-only tools, and the MCP server does not mark \"{tool_name}\" as read-only (readOnlyHint), so the call was blocked."
    )
}

pub fn unselected_mcp_tool_block_reason(tool_name: &str) -> String {
    format!(
        "\"{tool_name}\" comes from an extension this subagent's profile did not select, so the call was blocked."
    )
}

/// `createReadOnlyMcpPolicyExtension()`'s `tool_call` handler: block an MCP tool without the
/// read-only hint while the session's selection is read-only.
pub struct ReadOnlyMcpPolicy;

impl ReadOnlyMcpPolicy {
    /// The reason a call is blocked, or `None` to let it through. `selection` is what the
    /// session's `tools` entries pin, which the handler reads last: most calls are not MCP
    /// calls.
    pub fn decide(tool: Option<&ToolInfo>, selection: Option<&[String]>) -> Option<String> {
        let tool = tool?;
        if !is_mcp_tool(tool) || tool.read_only_hint == Some(true) {
            return None;
        }
        if !is_read_only_selection(selection) {
            return None;
        }
        Some(read_only_mcp_block_reason(&tool.name))
    }
}

/// The MCP policy of a subagent with `mcp: on`, whose tools are its profile's, not a pin. While
/// its built-in tools are read-only (Explore, Plan), it blocks MCP tools without
/// `readOnlyHint: true` as the Read-only policy does; a profile of extension tools alone is not
/// read-only. An allowlist admits MCP tools by name alone (`mcp__*`, the SDK's only test), so it
/// would also admit those of an extension the profile's `ext:` selectors left out: only pi's
/// built-in MCP extension's tools and the ones the profile named may run.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SubagentMcpPolicy {
    /// `scope().allExtensionTools`: every extension's tools are selected.
    pub all_extension_tools: bool,
}

impl SubagentMcpPolicy {
    /// The reason a call is blocked, or `None` to let it through. `tools` is the profile's tool
    /// list, read at every call.
    pub fn decide(&self, tool: Option<&ToolInfo>, tools: &[String]) -> Option<String> {
        let tool = tool?;
        if !is_mcp_tool(tool) {
            return None;
        }
        if !self.all_extension_tools
            && tool.source_path.as_deref() != Some(MCP_EXTENSION_PATH)
            && !tools.iter().any(|name| *name == tool.name)
        {
            return Some(unselected_mcp_tool_block_reason(&tool.name));
        }
        if tool.read_only_hint == Some(true) {
            return None;
        }
        let builtins: Vec<String> = tools
            .iter()
            .filter(|name| SDK_BUILTIN_TOOLS.contains(&name.as_str()))
            .cloned()
            .collect();
        if !is_read_only_selection(Some(&builtins)) {
            return None;
        }
        Some(subagent_read_only_mcp_block_reason(&tool.name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn a_pin_is_read_only_only_when_it_names_no_writer() {
        assert!(is_read_only_selection(Some(&names(&["read", "grep"]))));
        assert!(!is_read_only_selection(Some(&names(&["read", "bash"]))));
        assert!(!is_read_only_selection(Some(&[])), "no names is no pin");
        assert!(
            !is_read_only_selection(None),
            "pi's configured tools are not a pin"
        );
        assert!(is_write_capable_tool("write"));
        assert!(is_write_capable_tool("powershell"));
        assert!(!is_write_capable_tool("read"));
    }

    #[test]
    fn an_mcp_tool_is_the_extensions_or_named_like_one() {
        assert!(is_mcp_tool(&ToolInfo::new(
            "anything",
            Some(MCP_EXTENSION_PATH),
            None
        )));
        assert!(is_mcp_tool(&ToolInfo::new(
            "mcp__docs__search",
            Some("builtin:other"),
            None
        )));
        assert!(!is_mcp_tool(&ToolInfo::new(
            "bash",
            Some("builtin:other"),
            None
        )));
        assert_eq!(MCP_EXTENSION_PATH, "builtin:mcp");
    }

    #[test]
    fn a_read_only_selection_blocks_an_unmarked_mcp_tool() {
        let tool = ToolInfo::new("mcp__docs__write", Some(MCP_EXTENSION_PATH), None);
        let selection = names(&["read", "grep"]);
        let reason = ReadOnlyMcpPolicy::decide(Some(&tool), Some(&selection)).unwrap();
        assert_eq!(
            reason,
            "This session uses a read-only tool selection, and the MCP server does not mark \"mcp__docs__write\" as read-only (readOnlyHint), so the call was blocked. Switch the session to a preset that allows changes to use it."
        );
        let marked = ToolInfo::new("mcp__docs__read", Some(MCP_EXTENSION_PATH), Some(true));
        assert_eq!(
            ReadOnlyMcpPolicy::decide(Some(&marked), Some(&selection)),
            None
        );
        let writer = names(&["read", "bash"]);
        assert_eq!(ReadOnlyMcpPolicy::decide(Some(&tool), Some(&writer)), None);
        assert_eq!(ReadOnlyMcpPolicy::decide(Some(&tool), None), None);
        let bash = ToolInfo::new("bash", Some("builtin:other"), None);
        assert_eq!(
            ReadOnlyMcpPolicy::decide(Some(&bash), Some(&selection)),
            None
        );
        assert_eq!(ReadOnlyMcpPolicy::decide(None, Some(&selection)), None);
    }

    #[test]
    fn a_subagent_policy_admits_only_its_own_mcp_tools() {
        let policy = SubagentMcpPolicy::default();
        let foreign = ToolInfo::new("mcp__other__do", Some("builtin:other-mcp"), None);
        let tools = names(&["read", "bash"]);
        assert_eq!(
            policy.decide(Some(&foreign), &tools),
            Some("\"mcp__other__do\" comes from an extension this subagent's profile did not select, so the call was blocked.".to_string())
        );
        let selected = ToolInfo::new("mcp__other__do", Some("builtin:other-mcp"), None);
        assert_eq!(
            policy.decide(Some(&selected), &names(&["read", "bash", "mcp__other__do"])),
            None
        );
        let all = SubagentMcpPolicy {
            all_extension_tools: true,
        };
        assert_eq!(all.decide(Some(&selected), &tools), None);
        let builtin_mcp = ToolInfo::new("mcp__docs__write", Some(MCP_EXTENSION_PATH), None);
        assert_eq!(
            all.decide(Some(&builtin_mcp), &names(&["read"])),
            Some(subagent_read_only_mcp_block_reason("mcp__docs__write"))
        );
        assert_eq!(
            all.decide(Some(&builtin_mcp), &tools),
            None,
            "bash is not read-only"
        );
        assert_eq!(
            all.decide(Some(&ToolInfo::new("read", None, None)), &names(&["read"])),
            None
        );
    }

    #[test]
    fn a_profile_of_extension_tools_alone_is_not_read_only() {
        let policy = SubagentMcpPolicy::default();
        let tool = ToolInfo::new("mcp__docs__write", Some(MCP_EXTENSION_PATH), None);
        let tools = names(&["mcp__docs__write"]);
        assert_eq!(policy.decide(Some(&tool), &tools), None);
        assert_eq!(
            SubagentMcpPolicy::default().decide(Some(&tool), &names(&[])),
            None,
            "an empty selection is no pin"
        );
    }

    #[test]
    fn the_extension_names_are_the_sources() {
        assert_eq!(READ_ONLY_MCP_POLICY_EXTENSION_NAME, "pi-web-read-only-mcp");
        assert_eq!(
            SUBAGENT_MCP_POLICY_EXTENSION_NAME,
            "pi-web-subagent-mcp-policy"
        );
        assert_eq!(MCP_TOOL_PREFIX, "mcp__");
        assert_eq!(SDK_BUILTIN_TOOLS.len(), 8);
    }
}


#[cfg(test)]
mod mcp_read_only_policy_depth_tests {
    use super::*;

    #[test]
    fn all_policy_error_messages_quote_the_tool_name() {
        assert!(read_only_mcp_block_reason("mcp__x__w").contains("\"mcp__x__w\""));
        assert!(subagent_read_only_mcp_block_reason("mcp__x__w").contains("\"mcp__x__w\""));
        assert!(unselected_mcp_tool_block_reason("mcp__x__w").contains("\"mcp__x__w\""));
    }

    #[test]
    fn a_read_only_selection_with_only_unknown_tools_is_still_a_pin() {
        assert!(is_read_only_selection(Some(&["custom".to_string()])));
        assert!(!is_read_only_selection(Some(&["custom".to_string(), "write".to_string()])));
        assert!(is_write_capable_tool("edit"));
        assert!(!is_write_capable_tool("grep"));
    }

    #[test]
    fn a_marked_read_only_mcp_tool_is_allowed_even_in_read_only_mode() {
        let tool = ToolInfo::new("mcp__x__read", Some(MCP_EXTENSION_PATH), Some(true));
        let selection = vec!["read".to_string()];
        assert_eq!(ReadOnlyMcpPolicy::decide(Some(&tool), Some(&selection)), None);
    }

    #[test]
    fn a_foreign_subagent_mcp_tool_needs_an_explicit_allowlist() {
        let policy = SubagentMcpPolicy::default();
        let foreign = ToolInfo::new("mcp__x__read", Some("builtin:other"), Some(true));
        assert!(policy.decide(Some(&foreign), &[]).is_some());
        assert_eq!(
            policy.decide(Some(&foreign), &["mcp__x__read".to_string()]),
            None
        );
    }

    #[test]
    fn the_sdk_builtin_tool_list_has_the_source_entries() {
        assert_eq!(SDK_BUILTIN_TOOLS.len(), 8);
        assert!(SDK_BUILTIN_TOOLS.contains(&"read"));
        assert!(SDK_BUILTIN_TOOLS.contains(&"powershell"));
        assert_eq!(WRITE_CAPABLE_TOOLS, ["bash", "powershell", "edit", "write"]);
    }
}

/// `createSubagentMcpPolicyExtension`: the hidden inline extension carrying
/// the subagent MCP policy; its factory registers the tool-call guard.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubagentMcpPolicyExtension {
    pub name: &'static str,
    pub hidden: bool,
}

pub fn create_subagent_mcp_policy_extension() -> SubagentMcpPolicyExtension {
    SubagentMcpPolicyExtension {
        name: SUBAGENT_MCP_POLICY_EXTENSION_NAME,
        hidden: true,
    }
}

