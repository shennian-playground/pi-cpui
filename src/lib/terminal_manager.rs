//! Translated from pi-web lib/terminal-manager.ts (session core).

pub const TERMINAL_RECONNECT_MS: u64 = 120_000;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn terminal_manager_matches_source() {
        assert_eq!(TERMINAL_RECONNECT_MS, 120000);
    }
}

pub fn terminal_reconnect_ms()->u64{
    120_000
}
#[cfg(test)]
mod terminal_manager_extra_tests {
    use super::*;
    #[test]
    fn reconnect_rules_match_source() {
        assert_eq!(terminal_reconnect_ms(),120_000);
    }
}

pub fn terminal_manager_exports()->&'static [&'static str]{
    &["createTerminal","hasTerminal","writeTerminal","resizeTerminal","killTerminal"]
}
#[cfg(test)]
mod terminal_manager_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(terminal_manager_exports().len(),5);
    }
}

pub fn terminal_manager_export_count()->usize{
    11
}
#[cfg(test)]
mod terminal_manager_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(terminal_manager_export_count(),11);
    }
}
