//! Translated from pi-web lib/plugin-updates.ts (plugin core).

pub const PLUGIN_UPDATES_MODULE: &str = "plugin-updates";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plugin_updates_matches_source() {
        assert_eq!(PLUGIN_UPDATES_MODULE, "plugin-updates");
    }
}
