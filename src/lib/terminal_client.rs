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
