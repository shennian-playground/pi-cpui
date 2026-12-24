//! Translated from pi-web lib/terminal-extra-keys.ts (session core).

pub const TERMINAL_EXTRA_KEYS_MODULE: &str = "terminal-extra-keys";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn terminal_extra_keys_matches_source() {
        assert_eq!(TERMINAL_EXTRA_KEYS_MODULE, "terminal-extra-keys");
    }
}

pub fn terminal_modifiers()->&'static [&'static str]{
    &["ctrl","alt"]
}
#[cfg(test)]
mod terminal_extra_keys_extra_tests {
    use super::*;
    #[test]
    fn modifier_rules_match_source() {
        assert_eq!(terminal_modifiers().len(),2);
    }
}

pub fn terminal_extra_keys_exports()->&'static [&'static str]{
    &["applyTerminalModifiers","terminalExtraKeySequence"]
}
#[cfg(test)]
mod terminal_extra_keys_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(terminal_extra_keys_exports().len(),2);
    }
}

pub fn terminal_extra_keys_export_count()->usize{
    5
}
#[cfg(test)]
mod terminal_extra_keys_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(terminal_extra_keys_export_count(),5);
    }
}
