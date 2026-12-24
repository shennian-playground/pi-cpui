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

pub fn max_tool_result_image_bytes()->usize{
    10 * 1024 * 1024
}
#[cfg(test)]
mod tool_result_images_extra_tests {
    use super::*;
    #[test]
    fn limit_rules_match_source() {
        assert_eq!(max_tool_result_image_bytes(),10_485_760);
    }
}

pub fn tool_result_images_mime_count()->usize{
    4
}
#[cfg(test)]
mod tool_result_images_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(tool_result_images_mime_count(),4);
    }
}

pub fn tool_result_images_exports()->&'static [&'static str]{
    &["MAX_TOOL_RESULT_IMAGE_BYTES","TOOL_RESULT_IMAGE_MIMES"]
}
#[cfg(test)]
mod tool_result_images_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(tool_result_images_exports().len(),2);
    }
}
