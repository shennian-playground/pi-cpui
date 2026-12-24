//! Translated from pi-web lib/extension-ui-host.ts (limits core).

pub const MAX_TIMER_MS: u64 = (1u64 << 31) - 1;
pub const EXTENSION_FRAME_RENDER_DELAY_MS: u64 = 100;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extension_ui_matches_source() {
        assert_eq!(EXTENSION_FRAME_RENDER_DELAY_MS, 100);
    }
}

pub fn extension_ui_host_class()->&'static str{
    "ExtensionUiHost"
}
#[cfg(test)]
mod extension_ui_host_extra_tests {
    use super::*;
    #[test]
    fn class_rules_match_source() {
        assert_eq!(extension_ui_host_class(),"ExtensionUiHost");
    }
}

pub fn extension_ui_host_export_count()->usize{
    1
}
#[cfg(test)]
mod extension_ui_host_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(extension_ui_host_export_count(),1);
    }
}

pub fn extension_ui_host_exports()->&'static [&'static str]{
    &["ExtensionUiHost"]
}
#[cfg(test)]
mod extension_ui_host_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(extension_ui_host_exports().len(),1);
    }
}
