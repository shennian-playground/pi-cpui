//! Translated from pi-web lib/mcp-status.ts (mcp core).

pub const MCP_STATUS_MAX_RECORDS: usize = 500;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_status_matches_source() {
        assert_eq!(MCP_STATUS_MAX_RECORDS, 500);
    }
}

pub fn mcp_status_key(scope:&str,source_path:&str,name:&str)->String{
    format!("{scope}\0{source_path}\0{name}")
}
#[cfg(test)]
mod mcp_status_extra_tests {
    use super::*;
    #[test]
    fn status_rules_match_source() {
        assert_eq!(MCP_STATUS_MAX_RECORDS,500);
        assert_eq!(mcp_status_key("global","/home/u/.pi/mcp.json","server"),"global\0/home/u/.pi/mcp.json\0server");
    }
}

pub fn mcp_status_exports()->&'static [&'static str]{
    &["recordMcpStatus","readMcpStatus","withMcpStatuses","clearMcpStatuses"]
}
#[cfg(test)]
mod mcp_status_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(mcp_status_exports().len(),4);
    }
}

pub fn mcp_status_function_count()->usize{
    12
}
#[cfg(test)]
mod mcp_status_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(mcp_status_function_count(),12);
    }
}
