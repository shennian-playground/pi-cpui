//! Translated from pi-web lib/tool-result-images.ts: the two constants only —
//! `MAX_TOOL_RESULT_IMAGE_BYTES = 10 * 1024 * 1024` and
//! `TOOL_RESULT_IMAGE_MIMES = { "image/png", "image/jpeg", "image/webp",
//! "image/gif", "image/bmp", "image/avif" }`.

pub const MODULE: &str = "lib/tool-result-images.ts";

/// The largest tool-result image carried: 10 MiB.
pub const MAX_TOOL_RESULT_IMAGE_BYTES: usize = 10 * 1024 * 1024;

/// The image media types a tool result may carry.
pub const TOOL_RESULT_IMAGE_MIMES: [&str; 6] = [
    "image/png",
    "image/jpeg",
    "image/webp",
    "image/gif",
    "image/bmp",
    "image/avif",
];

/// `TOOL_RESULT_IMAGE_MIMES.has(mime)`: whether a media type is one of the
/// six the source lists.
pub fn is_tool_result_image_mime(mime: &str) -> bool {
    TOOL_RESULT_IMAGE_MIMES.contains(&mime)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_constants_match_source() {
        assert_eq!(MAX_TOOL_RESULT_IMAGE_BYTES, 10_485_760);
        assert_eq!(
            TOOL_RESULT_IMAGE_MIMES,
            [
                "image/png",
                "image/jpeg",
                "image/webp",
                "image/gif",
                "image/bmp",
                "image/avif"
            ]
        );
    }

    #[test]
    fn the_mime_lookup_matches_the_set() {
        assert!(is_tool_result_image_mime("image/png"));
        assert!(is_tool_result_image_mime("image/webp"));
        assert!(!is_tool_result_image_mime("image/svg+xml"));
        assert!(!is_tool_result_image_mime("text/plain"));
    }
}
