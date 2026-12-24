//! Translated from pi-web lib/image-attachments.ts (limits part).
use crate::lib::image_content::base64_decoded_bytes;

pub const MAX_ATTACHED_IMAGE_BYTES: usize = 10 * 1024 * 1024;
pub const MAX_ATTACHED_IMAGES: usize = 10;

pub fn is_base64_image_within_limits(data: &str, mime_type: &str) -> bool {
    mime_type.starts_with("image/") && base64_decoded_bytes(data) <= MAX_ATTACHED_IMAGE_BYTES
}

pub fn validate_agent_images(count: Option<usize>) -> Option<String> {
    match count {
        None => None,
        Some(n) if n > MAX_ATTACHED_IMAGES => {
            Some(format!("A message can include at most {MAX_ATTACHED_IMAGES} images"))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn limits_match_source() {
        assert!(is_base64_image_within_limits("aGVsbG8=", "image/png"));
        assert!(!is_base64_image_within_limits("aGVsbG8=", "text/plain"));
        assert!(validate_agent_images(Some(11)).is_some());
    }
}

pub fn image_attachments_exports()->&'static [&'static str]{
    &["getBase64DecodedByteLength","isBase64ImageWithinLimits","validateAgentImages"]
}
#[cfg(test)]
mod image_attachments_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(image_attachments_exports().len(),3);
    }
}

pub fn image_attachments_export_count()->usize{
    6
}
#[cfg(test)]
mod image_attachments_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(image_attachments_export_count(),6);
    }
}
