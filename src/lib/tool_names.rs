//! Translated from pi-web lib/tool-names.ts, function by function: tool-name
//! predicates shared by the chat views. Pi's built-in names are plain `write` /
//! `edit`, but MCP servers expose the same operations under prefixed or
//! namespaced names, so each predicate also accepts the common decorated
//! forms. All three lowercase the name and test the same shapes:
//! `isWriteToolName` — `write`, `write_*`, `*.write`, `*_write`;
//! `isEditToolName` — `edit`, `edit_*`, `*.edit`, `*_edit`, or containing
//! `str_replace` or `replace_editor`; `isApplyPatchToolName` (Codex-style patch
//! tools, e.g. the pi-apply-patch extension) — `apply_patch`, `apply_patch_*`,
//! `*.apply_patch`, `*_apply_patch`.

pub const MODULE: &str = "lib/tool-names.ts";

/// `isWriteToolName`.
pub fn is_write_tool_name(tool_name: &str) -> bool {
    let name = tool_name.to_lowercase();
    name == "write"
        || name.starts_with("write_")
        || name.ends_with(".write")
        || name.ends_with("_write")
}

/// `isEditToolName`.
pub fn is_edit_tool_name(tool_name: &str) -> bool {
    let name = tool_name.to_lowercase();
    name == "edit"
        || name.starts_with("edit_")
        || name.ends_with(".edit")
        || name.ends_with("_edit")
        || name.contains("str_replace")
        || name.contains("replace_editor")
}

/// `isApplyPatchToolName`.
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
    fn the_write_predicate_matches_source() {
        assert!(is_write_tool_name("write"));
        assert!(is_write_tool_name("Write"));
        assert!(is_write_tool_name("write_file"));
        assert!(is_write_tool_name("fs.write"));
        assert!(is_write_tool_name("file_write"));
        assert!(!is_write_tool_name("read"));
        // A suffix that is not the shape does not count.
        assert!(!is_write_tool_name("overwrite"));
        assert!(!is_write_tool_name("writes"));
    }

    #[test]
    fn the_edit_predicate_matches_source() {
        assert!(is_edit_tool_name("edit"));
        assert!(is_edit_tool_name("EDIT"));
        assert!(is_edit_tool_name("edit_file"));
        assert!(is_edit_tool_name("fs.edit"));
        assert!(is_edit_tool_name("file_edit"));
        // The decorated forms.
        assert!(is_edit_tool_name("mcp__server__str_replace"));
        assert!(is_edit_tool_name("x_replace_editor_y"));
        assert!(!is_edit_tool_name("read"));
    }

    #[test]
    fn the_apply_patch_predicate_matches_source() {
        assert!(is_apply_patch_tool_name("apply_patch"));
        assert!(is_apply_patch_tool_name("Apply_Patch"));
        assert!(is_apply_patch_tool_name("apply_patch_v2"));
        assert!(is_apply_patch_tool_name("pi.apply_patch"));
        assert!(is_apply_patch_tool_name("ext_apply_patch"));
        assert!(!is_apply_patch_tool_name("patch"));
        assert!(!is_apply_patch_tool_name("apply"));
    }
}
