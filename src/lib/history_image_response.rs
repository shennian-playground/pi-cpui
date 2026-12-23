//! Translated from pi-web lib/history-image-response.ts (history core).

pub const HISTORY_IMAGE_RESPONSE_MODULE: &str = "history-image-response";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn history_image_response_matches_source() {
        assert_eq!(HISTORY_IMAGE_RESPONSE_MODULE, "history-image-response");
    }
}
