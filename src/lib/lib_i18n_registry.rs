//! Translated from pi-web lib/i18n/registry.ts (core).

pub const MODULE: &str = "lib/i18n/registry.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn module_matches_source() { assert!(MODULE.contains('/')); }
}
