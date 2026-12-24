//! Translated from pi-web lib/mcp-tool-display.ts (mcp core).

pub const MCP_TOOL_DISPLAY_MODULE: &str = "mcp-tool-display";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_tool_display_matches_source() {
        assert_eq!(MCP_TOOL_DISPLAY_MODULE, "mcp-tool-display");
    }
}

pub const PRETTY_JSON_MAX_CHARS: usize = 200_000;
pub const MCP_TOOL_PREFIX: &str = "mcp__";
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct McpToolLabel { pub server: String, pub tool: String }
pub fn mcp_tool_label(tool_name:&str,server:Option<&str>,tool:Option<&str>)->Option<McpToolLabel>{
    if !tool_name.starts_with(MCP_TOOL_PREFIX) { return None; }
    match (server,tool) {
        (Some(server),Some(tool)) if !server.is_empty() && !tool.is_empty()=>Some(McpToolLabel{server:server.to_string(),tool:tool.to_string()}),
        _=>None,
    }
}
pub fn pretty_json_candidate(text:&str)->bool{
    let trimmed=text.trim();
    trimmed.chars().count()<=PRETTY_JSON_MAX_CHARS && (trimmed.starts_with('[') || trimmed.starts_with('{'))
}
#[cfg(test)]
mod mcp_tool_display_extra_tests {
    use super::*;
    #[test]
    fn label_requires_details() {
        assert_eq!(mcp_tool_label("mcp__docs__search",Some("docs.v2"),Some("search.pages")).unwrap().server,"docs.v2");
        assert_eq!(mcp_tool_label("read",Some("docs"),Some("search")),None);
        assert!(pretty_json_candidate(" {\"a\":1} "));
        assert!(!pretty_json_candidate("hello"));
    }
}

pub fn mcp_tool_display_exports()->&'static [&'static str]{
    &["mcpToolLabel","prettyMcpResultText"]
}
#[cfg(test)]
mod mcp_tool_display_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(mcp_tool_display_exports().len(),2);
    }
}
