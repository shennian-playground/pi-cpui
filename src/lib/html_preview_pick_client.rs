//! Translated from pi-web lib/html-preview-pick-client.ts (pick core).

pub const PICK_HELLO: &str = "pi-web/pick-hello";
pub const PICK_READY: &str = "pi-web/pick-ready";
pub const PICK_SET: &str = "pi-web/pick";
pub const PICK_DONE: &str = "pi-web/picked";
pub const PICK_CANCEL: &str = "pi-web/pick-cancel";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn html_preview_pick_client_matches_source() {
        assert_eq!(PICK_HELLO, "pi-web/pick-hello");
        assert_eq!(PICK_CANCEL, "pi-web/pick-cancel");
    }
}
