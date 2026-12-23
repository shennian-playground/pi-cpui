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
