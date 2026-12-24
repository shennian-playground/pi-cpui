//! Translated from pi-web hooks/useKeyboardShortcuts.ts (core).

pub fn is_new_session_shortcut(key: &str, code: Option<&str>, ctrl: bool, alt: bool) -> bool {
    if !ctrl || !alt {
        return false;
    }
    if key.eq_ignore_ascii_case("n") {
        return true;
    }
    key == "Dead" && code == Some("KeyN")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keyboard_matches_source() {
        assert!(is_new_session_shortcut("n", None, true, true));
        assert!(is_new_session_shortcut("Dead", Some("KeyN"), true, true));
        assert!(!is_new_session_shortcut("n", None, true, false));
    }
}

pub fn should_handle_global_escape(key:&str,default_prevented:bool,has_abort_handler:bool,target_tag:Option<&str>)->bool{
    if key!="Escape" || default_prevented || !has_abort_handler { return false; }
    !matches!(target_tag,Some("TEXTAREA")|Some("INPUT"))
}
#[cfg(test)]
mod use_keyboard_shortcuts_extra_tests {
    use super::*;
    #[test]
    fn escape_belongs_to_fields_first() {
        assert!(should_handle_global_escape("Escape",false,true,Some("DIV")));
        assert!(!should_handle_global_escape("Escape",false,true,Some("TEXTAREA")));
        assert!(!should_handle_global_escape("Escape",true,true,None));
        assert!(!should_handle_global_escape("Enter",false,true,None));
    }
}
