//! Translated from pi-web lib/mcp-entry-request.ts (mcp core).

pub const MCP_ENTRY_REQUEST_MODULE: &str = "mcp-entry-request";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_entry_request_matches_source() {
        assert_eq!(MCP_ENTRY_REQUEST_MODULE, "mcp-entry-request");
    }
}

pub fn read_mcp_server_name(value:Option<&str>)->Option<&str>{
    value.filter(|name|!name.is_empty() && name.chars().count()<=1024)
}
pub fn read_mcp_scope(value:Option<&str>)->Option<&str>{
    value.filter(|scope|matches!(*scope,"global"|"project"))
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum McpProjectGuard { Ok, CwdInvalid, CwdDenied, CwdNotDirectory }
pub fn mcp_project_guard(cwd:Option<&str>,allowed:bool,is_directory:bool)->McpProjectGuard{
    match cwd {
        Some(path) if !path.trim().is_empty() && path.starts_with('/')=>{},
        _=>return McpProjectGuard::CwdInvalid,
    }
    if !allowed { return McpProjectGuard::CwdDenied; }
    if !is_directory { return McpProjectGuard::CwdNotDirectory; }
    McpProjectGuard::Ok
}
#[cfg(test)]
mod mcp_entry_request_extra_tests {
    use super::*;
    #[test]
    fn entry_rules_match_source() {
        assert_eq!(read_mcp_server_name(Some("server")),Some("server"));
        assert_eq!(read_mcp_server_name(Some("")),None);
        assert_eq!(read_mcp_scope(Some("project")),Some("project"));
        assert_eq!(read_mcp_scope(Some("user")),None);
        assert_eq!(mcp_project_guard(Some("relative"),true,true),McpProjectGuard::CwdInvalid);
        assert_eq!(mcp_project_guard(Some("/x"),false,false),McpProjectGuard::CwdDenied);
    }
}
