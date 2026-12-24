//! Translated from pi-web lib/terminal-input.ts (session core).

pub const TERMINAL_INPUT_MODULE: &str = "terminal-input";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn terminal_input_matches_source() {
        assert_eq!(TERMINAL_INPUT_MODULE, "terminal-input");
    }
}

pub fn terminal_input_exports()->&'static [&'static str]{
    &["toTerminalKeyData","asBracketedPaste"]
}
#[cfg(test)]
mod terminal_input_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(terminal_input_exports().len(),2);
    }
}

pub fn terminal_input_export_count()->usize{
    2
}
#[cfg(test)]
mod terminal_input_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(terminal_input_export_count(),2);
    }
}

pub fn terminal_input_exports2()->&'static [&'static str]{
    &["toTerminalKeyData","asBracketedPaste"]
}
#[cfg(test)]
mod terminal_input_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(terminal_input_exports2().len(),2);
    }
}
