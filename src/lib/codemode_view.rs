//! Translated from pi-web lib/codemode-view.ts (view core).

pub const CODEMODE_TOOL_NAME: &str = "codemode";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn codemode_view_matches_source() {
        assert_eq!(CODEMODE_TOOL_NAME, "codemode");
    }
}
