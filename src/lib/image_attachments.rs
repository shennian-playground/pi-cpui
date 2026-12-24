//! Translated from pi-web lib/image-attachments.ts.

use crate::lib::codemode_settings::SettingsValue;

pub const MAX_ATTACHED_IMAGE_BYTES: usize = 10 * 1024 * 1024;
pub const MAX_ATTACHED_IMAGES: usize = 10;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Base64ImageAttachment {
    pub data: String,
    pub mime_type: String,
}

fn is_base64_data_char(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'+' || byte == b'/'
}

/// `getBase64DecodedByteLength`: null for empty, misaligned, or illegal
/// base64; otherwise the decoded byte length.
pub fn get_base64_decoded_byte_length(data: &str) -> Option<usize> {
    if data.is_empty() || data.len() % 4 != 0 {
        return None;
    }
    let padding = if data.ends_with("==") { 2 } else if data.ends_with('=') { 1 } else { 0 };
    let bytes = data.as_bytes();
    let data_end = bytes.len() - padding;
    if !bytes[..data_end].iter().all(|byte| is_base64_data_char(*byte)) {
        return None;
    }
    if !bytes[data_end..].iter().all(|byte| *byte == b'=') {
        return None;
    }
    Some((bytes.len() / 4) * 3 - padding)
}

/// `isBase64ImageWithinLimits`: an image MIME and valid base64 within the byte
/// limit.
pub fn is_base64_image_within_limits(data: &str, mime_type: &str) -> bool {
    if !mime_type.starts_with("image/") {
        return false;
    }
    matches!(get_base64_decoded_byte_length(data), Some(bytes) if bytes <= MAX_ATTACHED_IMAGE_BYTES)
}

/// `base64DecodedBytes` from lib/image-content.ts (no validation).
pub fn base64_decoded_bytes(data: &str) -> usize {
    let padding = if data.ends_with("==") { 2 } else if data.ends_with('=') { 1 } else { 0 };
    (data.len() * 3 / 4).saturating_sub(padding)
}

/// A prompt/steering/follow-up image entry: `{type:"image", data, mimeType}`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentImage {
    pub kind: String,
    pub data: String,
    pub mime_type: String,
}

/// `validateAgentImages`: undefined is fine; otherwise an array of at most 10
/// valid base64 images.
pub fn validate_agent_images(value: Option<&[SettingsValue]>) -> Option<String> {
    let Some(value) = value else {
        return None;
    };
    if value.len() > MAX_ATTACHED_IMAGES {
        return Some(format!("A message can include at most {MAX_ATTACHED_IMAGES} images"));
    }
    for image in value {
        let SettingsValue::Object(object) = image else {
            return Some("Each attachment must be an image".to_string());
        };
        if object.get("type").and_then(SettingsValue::as_str) != Some("image") {
            return Some("Each attachment must be an image".to_string());
        }
        let data = object.get("data").and_then(SettingsValue::as_str);
        let mime = object.get("mimeType").and_then(SettingsValue::as_str);
        let valid = match (data, mime) {
            (Some(data), Some(mime)) => is_base64_image_within_limits(data, mime),
            _ => false,
        };
        if !valid {
            return Some(format!(
                "Each image must be valid base64 image data of {}MB or smaller",
                MAX_ATTACHED_IMAGE_BYTES / (1024 * 1024)
            ));
        }
    }
    None
}

/// `validateAgentImages` over typed entries (the shape after parsing).
pub fn validate_typed_agent_images(value: Option<&[AgentImage]>) -> Option<String> {
    let Some(value) = value else {
        return None;
    };
    if value.len() > MAX_ATTACHED_IMAGES {
        return Some(format!("A message can include at most {MAX_ATTACHED_IMAGES} images"));
    }
    for image in value {
        if image.kind != "image" {
            return Some("Each attachment must be an image".to_string());
        }
        if !is_base64_image_within_limits(&image.data, &image.mime_type) {
            return Some(format!(
                "Each image must be valid base64 image data of {}MB or smaller",
                MAX_ATTACHED_IMAGE_BYTES / (1024 * 1024)
            ));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn limits_match_source() {
        assert_eq!(MAX_ATTACHED_IMAGE_BYTES, 10_485_760);
        assert_eq!(MAX_ATTACHED_IMAGES, 10);
    }

    #[test]
    fn byte_length_validates_base64() {
        assert_eq!(get_base64_decoded_byte_length("aGVsbG8="), Some(5));
        assert_eq!(get_base64_decoded_byte_length("YQ=="), Some(1));
        assert_eq!(get_base64_decoded_byte_length("YWJj"), Some(3));
        assert_eq!(get_base64_decoded_byte_length(""), None);
        assert_eq!(get_base64_decoded_byte_length("abc"), None);
        assert_eq!(get_base64_decoded_byte_length("ab=c"), None);
        assert_eq!(get_base64_decoded_byte_length("a b="), None);
        assert_eq!(get_base64_decoded_byte_length("YQ==="), None);
    }

    #[test]
    fn image_limits_require_image_mime() {
        assert!(is_base64_image_within_limits("aGVsbG8=", "image/png"));
        assert!(!is_base64_image_within_limits("aGVsbG8=", "text/plain"));
        assert!(!is_base64_image_within_limits("bad", "image/png"));
        assert!(is_base64_image_within_limits("aGVsbG8=", "image/anything"));
    }

    #[test]
    fn unvalidated_decoded_bytes_match_image_content() {
        assert_eq!(base64_decoded_bytes("aGVsbG8="), 5);
        assert_eq!(base64_decoded_bytes("YQ=="), 1);
        assert_eq!(base64_decoded_bytes(""), 0);
    }

    fn image_object(kind: &str, data: &str, mime: &str) -> SettingsValue {
        let mut object = BTreeMap::new();
        object.insert("type".to_string(), SettingsValue::String(kind.to_string()));
        object.insert("data".to_string(), SettingsValue::String(data.to_string()));
        object.insert("mimeType".to_string(), SettingsValue::String(mime.to_string()));
        SettingsValue::Object(object)
    }

    #[test]
    fn agent_images_are_validated() {
        assert_eq!(validate_agent_images(None), None);
        assert_eq!(validate_agent_images(Some(&[])), None);
        assert_eq!(validate_agent_images(Some(&[image_object("image", "aGVsbG8=", "image/png")])), None);
        assert_eq!(
            validate_agent_images(Some(&[image_object("text", "aGVsbG8=", "image/png")])).as_deref(),
            Some("Each attachment must be an image")
        );
        assert_eq!(
            validate_agent_images(Some(&[image_object("image", "bad", "image/png")])).as_deref(),
            Some("Each image must be valid base64 image data of 10MB or smaller")
        );
        let many: Vec<SettingsValue> = (0..11).map(|_| image_object("image", "aGVsbG8=", "image/png")).collect();
        assert!(validate_agent_images(Some(&many)).unwrap().contains("at most 10"));
    }

    #[test]
    fn typed_agent_images_are_validated() {
        let valid = AgentImage { kind: "image".into(), data: "aGVsbG8=".into(), mime_type: "image/png".into() };
        assert_eq!(validate_typed_agent_images(Some(&[valid.clone()])), None);
        assert!(validate_typed_agent_images(Some(&[AgentImage { kind: "text".into(), ..valid.clone() }])).is_some());
        assert!(validate_typed_agent_images(Some(&[AgentImage { data: "bad".into(), ..valid }])).is_some());
    }
}
