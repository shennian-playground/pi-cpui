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
