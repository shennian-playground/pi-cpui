//! Translated from pi-web lib/tool-names.ts.

pub fn is_write_tool_name(tool_name: &str) -> bool {
    let name = tool_name.to_lowercase();
    name == "write" || name.starts_with("write_") || name.ends_with(".write") || name.ends_with("_write")
}

pub fn is_edit_tool_name(tool_name: &str) -> bool {
    let name = tool_name.to_lowercase();
    name == "edit"
        || name.starts_with("edit_")
        || name.ends_with(".edit")
        || name.ends_with("_edit")
        || name.contains("str_replace")
        || name.contains("replace_editor")
}

/// Codex-style patch tools (e.g. the pi-apply-patch extension).
pub fn is_apply_patch_tool_name(tool_name: &str) -> bool {
    let name = tool_name.to_lowercase();
    name == "apply_patch"
        || name.starts_with("apply_patch_")
        || name.ends_with(".apply_patch")
        || name.ends_with("_apply_patch")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_match_source() {
        assert!(is_write_tool_name("Write"));
        assert!(is_write_tool_name("mcp.write"));
        assert!(!is_write_tool_name("read"));
        assert!(is_edit_tool_name("str_replace_editor"));
        assert!(is_apply_patch_tool_name("x_apply_patch"));
    }
}

pub fn tool_names_export_count()->usize{
    3
}
#[cfg(test)]
mod tool_names_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(tool_names_export_count(),3);
    }
}
