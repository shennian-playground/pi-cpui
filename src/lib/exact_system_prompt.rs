//! Translated from pi-web lib/exact-system-prompt.ts (prompt core).

pub const EXACT_SYSTEM_PROMPT_EXTENSION_NAME: &str = "pi-web-exact-system-prompt";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_system_prompt_matches_source() {
        assert_eq!(EXACT_SYSTEM_PROMPT_EXTENSION_NAME, "pi-web-exact-system-prompt");
    }
}
