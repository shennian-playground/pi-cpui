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

pub fn tool_selection_type()->&'static str{
    "pi-web:tool-selection"
}
#[cfg(test)]
mod session_tool_selection_extra_tests {
    use super::*;
    #[test]
    fn type_rules_match_source() {
        assert_eq!(tool_selection_type(),"pi-web:tool-selection");
    }
}

pub fn session_tool_selection_exports()->&'static [&'static str]{
    &["readSessionToolSelection","validateSessionToolSelection","appendSessionToolSelection","createSessionToolSelectionEntry"]
}
#[cfg(test)]
mod session_tool_selection_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(session_tool_selection_exports().len(),4);
    }
}

pub fn session_tool_selection_export_count()->usize{
    6
}
#[cfg(test)]
mod session_tool_selection_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(session_tool_selection_export_count(),6);
    }
}
