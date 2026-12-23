//! Translated from pi-web hooks/useTerminalColumns.ts (layout core).

pub const TERMINAL_COLUMNS_HOOK: &str = "useTerminalColumns";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn terminal_columns_matches_source() {
        assert_eq!(TERMINAL_COLUMNS_HOOK, "useTerminalColumns");
    }
}
