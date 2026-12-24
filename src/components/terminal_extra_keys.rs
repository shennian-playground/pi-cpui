//! Translated from pi-web components/TerminalExtraKeys.tsx (keys core).

pub const TERMINAL_EXTRA_KEYS_COMPONENT: &str = "TerminalExtraKeys";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn terminal_extra_keys_matches_source() {
        assert_eq!(TERMINAL_EXTRA_KEYS_COMPONENT, "TerminalExtraKeys");
    }
}

pub fn terminal_extra_keys_visible(coarse_pointer:bool,portrait:bool)->bool{
    coarse_pointer && portrait
}
pub fn terminal_is_portrait(inner_height:f64,inner_width:f64)->bool{
    inner_height>=inner_width
}
#[cfg(test)]
mod terminal_extra_keys_extra_tests {
    use super::*;
    #[test]
    fn visibility_rules_match_source() {
        assert!(terminal_extra_keys_visible(true,true));
        assert!(!terminal_extra_keys_visible(true,false));
        assert!(terminal_is_portrait(800.0,400.0));
    }
}
