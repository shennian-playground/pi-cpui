//! Translated from pi-web lib/tool-result-images.ts (session core).

pub const MAX_TOOL_RESULT_IMAGE_BYTES: usize = 10 * 1024 * 1024;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tool_result_images_matches_source() {
        assert_eq!(MAX_TOOL_RESULT_IMAGE_BYTES, 10485760);
    }
}

// full logic

pub const TOOL_RESULT_IMAGE_MIMES: [&str; 6] = ["image/png","image/jpeg","image/webp","image/gif","image/bmp","image/avif"];
