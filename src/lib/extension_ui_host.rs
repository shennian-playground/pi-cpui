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
