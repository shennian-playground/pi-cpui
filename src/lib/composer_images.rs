//! Translated from pi-web lib/composer-images.ts (pure parts).
use crate::lib::image_attachments::{is_base64_image_within_limits, MAX_ATTACHED_IMAGES};

#[derive(Clone, Debug, PartialEq)]
pub struct AttachedImage {
    pub data: String,
    pub mime_type: String,
    pub preview_url: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DraftImage {
    pub data: String,
    pub mime_type: String,
}

pub fn image_to_draft_image(image: &AttachedImage) -> DraftImage {
    DraftImage { data: image.data.clone(), mime_type: image.mime_type.clone() }
}

pub fn draft_image_to_attached_image(image: &DraftImage) -> AttachedImage {
    AttachedImage {
        data: image.data.clone(),
        mime_type: image.mime_type.clone(),
        preview_url: format!("data:{};base64,{}", image.mime_type, image.data),
    }
}

pub fn draft_images_to_attached_images(images: Option<&[DraftImage]>) -> Vec<AttachedImage> {
    images
        .unwrap_or(&[])
        .iter()
        .filter(|image| is_base64_image_within_limits(&image.data, &image.mime_type))
        .take(MAX_ATTACHED_IMAGES)
        .map(draft_image_to_attached_image)
        .collect()
}

pub fn can_restore_user_message(value: &str, attached: usize, pending: usize) -> bool {
    value.trim().is_empty() && attached == 0 && pending == 0
}

pub fn is_upload_url(src: &str) -> bool {
    let Some(rest) = src.strip_prefix("/api/sessions/") else { return false };
    let Some((session, rest)) = rest.split_once("/entries/") else { return false };
    let Some((entry, query)) = rest.split_once("/user-image?blockIndex=") else { return false };
    let valid_id = |id: &str| !id.is_empty() && id.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '.' || c == '-');
    valid_id(session) && valid_id(entry) && !query.is_empty() && query.chars().all(|c| c.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn images_match_source() {
        assert!(can_restore_user_message("  ", 0, 0));
        assert!(!can_restore_user_message("hi", 0, 0));
        assert!(is_upload_url("/api/sessions/abc/entries/def/user-image?blockIndex=2"));
        assert!(!is_upload_url("https://evil.example/x"));
    }
}
