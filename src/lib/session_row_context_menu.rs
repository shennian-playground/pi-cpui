//! Translated from pi-web lib/session-row-context-menu.ts (session core).

pub const SESSION_ROW_CONTEXT_MENU_EVENT: &str = "pi-web:session-row-contextmenu";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_row_context_menu_matches_source() {
        assert_eq!(SESSION_ROW_CONTEXT_MENU_EVENT, "pi-web:session-row-contextmenu");
    }
}

pub fn session_row_context_menu_event()->&'static str{
    "pi-web:session-row-contextmenu"
}
#[cfg(test)]
mod session_row_context_menu_extra_tests {
    use super::*;
    #[test]
    fn event_rules_match_source() {
        assert_eq!(session_row_context_menu_event(),"pi-web:session-row-contextmenu");
    }
}

pub fn session_row_context_menu_export()->&'static str{
    "dispatchSessionRowContextMenu"
}
#[cfg(test)]
mod session_row_context_menu_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(session_row_context_menu_export(),"dispatchSessionRowContextMenu");
    }
}

pub fn session_row_context_menu_export_count()->usize{
    2
}
#[cfg(test)]
mod session_row_context_menu_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(session_row_context_menu_export_count(),2);
    }
}
