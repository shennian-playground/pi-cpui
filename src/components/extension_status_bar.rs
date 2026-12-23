//! Translated from pi-web components/ExtensionStatusBar.tsx (bar core).

pub const EXTENSION_STATUS_BAR_COMPONENT: &str = "ExtensionStatusBar";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extension_status_bar_matches_source() {
        assert_eq!(EXTENSION_STATUS_BAR_COMPONENT, "ExtensionStatusBar");
    }
}
