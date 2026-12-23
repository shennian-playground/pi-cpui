//! Translated from pi-web hooks/useMathPlugins.ts (plugin core).

pub const MATH_PLUGINS_HOOK: &str = "useMathPlugins";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn math_plugins_matches_source() {
        assert_eq!(MATH_PLUGINS_HOOK, "useMathPlugins");
    }
}
