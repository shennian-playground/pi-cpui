//! Translated from pi-web lib/extension-ui-queue.ts (queue core).

pub const EXTENSION_UI_QUEUE_MODULE: &str = "extension-ui-queue";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extension_ui_queue_matches_source() {
        assert_eq!(EXTENSION_UI_QUEUE_MODULE, "extension-ui-queue");
    }
}
