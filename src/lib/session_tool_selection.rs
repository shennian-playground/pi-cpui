//! Translated from pi-web lib/session-tool-selection.ts (session core).

pub const TOOL_SELECTION_TYPE: &str = "pi-web:tool-selection";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_tool_selection_matches_source() {
        assert_eq!(TOOL_SELECTION_TYPE, "pi-web:tool-selection");
    }
}
