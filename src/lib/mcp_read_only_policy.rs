//! Translated from pi-web lib/mcp-read-only-policy.ts (mcp core).

pub const READ_ONLY_MCP_POLICY_EXTENSION_NAME: &str = "pi-web-read-only-mcp";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_read_only_policy_matches_source() {
        assert_eq!(READ_ONLY_MCP_POLICY_EXTENSION_NAME, "pi-web-read-only-mcp");
    }
}

pub const WRITE_CAPABLE_TOOLS: [&str;4] = ["bash","powershell","edit","write"];
pub const MCP_TOOL_PREFIX: &str = "mcp__";
pub const SUBAGENT_MCP_POLICY_EXTENSION_NAME: &str = "pi-web-subagent-mcp-policy";
pub fn is_write_capable_tool(name:&str)->bool{ WRITE_CAPABLE_TOOLS.contains(&name) }
pub fn is_read_only_selection(tools:Option<&[&str]>)->bool{
    match tools {
        Some(tools)=>!tools.is_empty() && !tools.iter().any(|name|is_write_capable_tool(name)),
        None=>false,
    }
}
pub fn is_mcp_tool(name:&str,source_path:Option<&str>,mcp_extension_path:&str)->bool{
    source_path==Some(mcp_extension_path) || name.starts_with(MCP_TOOL_PREFIX)
}
pub fn read_only_mcp_block_reason(tool_name:&str)->String{
    format!("This session uses a read-only tool selection, and the MCP server does not mark \"{}\" as read-only (readOnlyHint), so the call was blocked. Switch the session to a preset that allows changes to use it.",tool_name)
}
pub fn subagent_read_only_mcp_block_reason(tool_name:&str)->String{
    format!("This subagent's profile gives it read-only tools, and the MCP server does not mark \"{}\" as read-only (readOnlyHint), so the call was blocked.",tool_name)
}
pub fn unselected_mcp_tool_block_reason(tool_name:&str)->String{
    format!("\"{}\" comes from an extension this subagent's profile did not select, so the call was blocked.",tool_name)
}
#[cfg(test)]
mod mcp_read_only_policy_extra_tests {
    use super::*;
    #[test]
    fn read_only_selection_matches_source() {
        assert!(is_read_only_selection(Some(&["read","grep"])));
        assert!(!is_read_only_selection(Some(&["read","bash"])));
        assert!(!is_read_only_selection(None));
        assert!(!is_read_only_selection(Some(&[])));
        assert!(is_mcp_tool("mcp__x",None,"/ext"));
    }
}
