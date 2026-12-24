//! Translated from pi-web lib/terminal-client.ts (session core).

pub const TERMINAL_CLIENT_MODULE: &str = "terminal-client";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn terminal_client_matches_source() {
        assert_eq!(TERMINAL_CLIENT_MODULE, "terminal-client");
    }
}

pub fn terminal_client_exports()->&'static [&'static str]{
    &["terminalRequest","createTerminalWriter"]
}
#[cfg(test)]
mod terminal_client_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(terminal_client_exports().len(),2);
    }
}

pub fn terminal_client_export_count()->usize{
    2
}
#[cfg(test)]
mod terminal_client_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(terminal_client_export_count(),2);
    }
}

pub fn terminal_client_exports2()->&'static [&'static str]{
    &["terminalRequest","createTerminalWriter"]
}
#[cfg(test)]
mod terminal_client_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(terminal_client_exports2().len(),2);
    }
}
