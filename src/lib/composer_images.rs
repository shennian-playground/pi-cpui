//! Translated from pi-web lib/composer-images.ts.
//!
//! Images attached in the composer: read for pi, kept in drafts, restored from
//! a message being edited. Attached images go to pi as they are; pi resizes
//! prompt images itself.
//!
//! TODO(untranslated): readImageFile — `FileReader.readAsDataURL` is a browser
//! host API. `image_data_from_data_url` performs the same split/validation.
//! TODO(untranslated): restoreHistoryUploads — `fetch`, response headers and
//! `blob()` are host APIs; `restore_upload_request` is the pure validation.
//! TODO(untranslated): revokeImagePreview / attachPickedFiles — `URL.revokeObjectURL`
//! and `HTMLInputElement.files/value` are host APIs; their decisions are below.

use crate::lib::image_attachments::{is_base64_image_within_limits, MAX_ATTACHED_IMAGES};
use crate::lib::image_content::{inline_image_data, ImageContent};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttachedImage {
    /// base64, no prefix
    pub data: String,
    pub mime_type: String,
    /// object URL for display
    pub preview_url: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DraftImage {
    pub data: String,
    pub mime_type: String,
}

/// The `reader.result.split(",")[1]` step of `readImageFile`: rejects a
/// missing or empty data URL payload with "Failed to read image".
pub fn image_data_from_data_url(result: Option<&str>, mime_type: &str) -> Result<(String, String), String> {
    let data = result
        .and_then(|result| result.split_once(',').map(|(_, data)| data))
        .filter(|data| !data.is_empty());
    match data {
        Some(data) => Ok((data.to_string(), mime_type.to_string())),
        None => Err("Failed to read image".to_string()),
    }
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

/// `draftImagesToAttachedImages`: keep valid base64 images, at most
/// `MAX_ATTACHED_IMAGES`.
pub fn draft_images_to_attached_images(images: Option<&[DraftImage]>) -> Vec<AttachedImage> {
    images
        .unwrap_or(&[])
        .iter()
        .filter(|image| is_base64_image_within_limits(&image.data, &image.mime_type))
        .take(MAX_ATTACHED_IMAGES)
        .map(draft_image_to_attached_image)
        .collect()
}

pub fn can_restore_user_message(value: &str, attached_image_count: usize, pending_image_count: usize) -> bool {
    value.trim().is_empty() && attached_image_count == 0 && pending_image_count == 0
}

#[derive(Clone, Debug)]
pub enum UserContentBlock {
    Text { text: String },
    Image { image: MessageImage },
    Other,
}

/// An image block as stored in a user message: inline data or a source.
#[derive(Clone, Debug)]
pub struct MessageImage {
    pub content: ImageContent,
    /// `source.uploadBytes`, present only for upload references.
    pub upload_bytes: Option<u64>,
}

#[derive(Clone, Debug)]
pub enum UserMessageContent {
    Text(String),
    Blocks(Vec<UserContentBlock>),
}

#[derive(Clone, Debug)]
pub struct UserMessage {
    pub content: UserMessageContent,
}

/// `getUserMessageText`: a string, or text blocks joined with newlines.
pub fn get_user_message_text(message: &UserMessage) -> String {
    match &message.content {
        UserMessageContent::Text(text) => text.clone(),
        UserMessageContent::Blocks(blocks) => blocks
            .iter()
            .filter_map(|block| match block {
                UserContentBlock::Text { text } => Some(text.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

/// `getUserMessageDraftImages`: inline images that pass the size limits.
pub fn get_user_message_draft_images(message: &UserMessage) -> Vec<DraftImage> {
    let UserMessageContent::Blocks(blocks) = &message.content else {
        return Vec::new();
    };
    blocks
        .iter()
        .filter_map(|block| match block {
            UserContentBlock::Image { image } => {
                let (data, mime_type) = inline_image_data(&image.content)?;
                is_base64_image_within_limits(&data, &mime_type).then_some(DraftImage { data, mime_type })
            }
            _ => None,
        })
        .collect()
}

/// Only hydrate references issued by the upload route.
pub fn is_upload_url(src: &str) -> bool {
    let Some(rest) = src.strip_prefix("/api/sessions/") else {
        return false;
    };
    let Some((session, rest)) = rest.split_once("/entries/") else {
        return false;
    };
    let Some((entry, query)) = rest.split_once("/user-image?blockIndex=") else {
        return false;
    };
    let valid_id = |id: &str| {
        !id.is_empty()
            && id
                .chars()
                .all(|character| character.is_ascii_alphanumeric() || matches!(character, '_' | '.' | '-'))
    };
    valid_id(session) && valid_id(entry) && !query.is_empty() && query.chars().all(|character| character.is_ascii_digit())
}

/// A source-URL image with its media type, as `restoreHistoryUploads` reads it.
pub fn restore_upload_reference(
    image: &MessageImage,
    media_type: Option<&str>,
) -> Result<(String, String), String> {
    if image.upload_bytes.is_none() {
        return Err("Invalid image reference".to_string());
    }
    let ImageContent::SourceUrl { url } = &image.content else {
        return Err("Invalid image reference".to_string());
    };
    let Some(media_type) = media_type.filter(|media_type| !media_type.is_empty()) else {
        return Err("Invalid image reference".to_string());
    };
    if url.is_empty() || !is_upload_url(url) {
        return Err("Invalid image reference".to_string());
    }
    Ok((url.clone(), media_type.to_string()))
}

/// `restoreHistoryUploads`'s response checks: `response.ok` and the MIME type
/// before `;` in Content-Type. Returns "Cannot restore image" on failure.
pub fn restored_image_content_type_ok(response_ok: bool, content_type: Option<&str>, mime: &str) -> bool {
    if !response_ok {
        return false;
    }
    let base = content_type
        .map(|value| value.split(';').next().unwrap_or(""))
        .unwrap_or("");
    base == mime
}

/// `revokeImagePreview`: only `blob:` URLs are revoked.
pub fn revoke_image_preview(image: &AttachedImage) -> Option<&str> {
    if image.preview_url.starts_with("blob:") {
        Some(image.preview_url.as_str())
    } else {
        None
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PickedFilesAction {
    AttachFiles(Vec<String>),
    ProcessImages(Vec<String>),
}

/// `attachPickedFiles`: the input value is cleared so the same file can be
/// picked again; with no attach handler the files are attached as images.
pub fn attach_picked_files(
    files: Vec<String>,
    has_attach_handler: bool,
) -> (Vec<String>, PickedFilesAction) {
    let action = if has_attach_handler {
        PickedFilesAction::AttachFiles(files.clone())
    } else {
        PickedFilesAction::ProcessImages(files.clone())
    };
    // The caller resets `<input value>`; this returns the files to attach.
    (files, action)
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn attached(preview: &str) -> AttachedImage {
        AttachedImage { data: "aGVsbG8=".into(), mime_type: "image/png".into(), preview_url: preview.into() }
    }

    #[test]
    fn data_url_split_requires_a_payload() {
        assert_eq!(
            image_data_from_data_url(Some("data:image/png;base64,abc"), "image/png"),
            Ok(("abc".into(), "image/png".into()))
        );
        assert_eq!(image_data_from_data_url(Some("nocomma"), "image/png"), Err("Failed to read image".into()));
        assert_eq!(image_data_from_data_url(Some("data:,"), "image/png"), Err("Failed to read image".into()));
        assert_eq!(image_data_from_data_url(None, "image/png"), Err("Failed to read image".into()));
    }

    #[test]
    fn draft_image_round_trip() {
        let image = attached("blob:x");
        let draft = image_to_draft_image(&image);
        let back = draft_image_to_attached_image(&draft);
        assert_eq!(back.data, image.data);
        assert_eq!(back.mime_type, image.mime_type);
        assert_eq!(back.preview_url, "data:image/png;base64,aGVsbG8=");
    }

    #[test]
    fn drafts_filter_limits_and_count() {
        assert!(draft_images_to_attached_images(None).is_empty());
        let valid = DraftImage { data: "aGVsbG8=".into(), mime_type: "image/png".into() };
        let invalid = DraftImage { data: "aGVsbG8=".into(), mime_type: "text/plain".into() };
        let many: Vec<DraftImage> = (0..15).map(|_| valid.clone()).collect();
        assert_eq!(draft_images_to_attached_images(Some(&[valid.clone(), invalid])).len(), 1);
        assert_eq!(draft_images_to_attached_images(Some(&many)).len(), MAX_ATTACHED_IMAGES);
    }

    #[test]
    fn can_restore_only_an_empty_draft() {
        assert!(can_restore_user_message("  \n", 0, 0));
        assert!(!can_restore_user_message("hi", 0, 0));
        assert!(!can_restore_user_message("", 1, 0));
        assert!(!can_restore_user_message("", 0, 1));
    }

    fn text_message(blocks: Vec<UserContentBlock>) -> UserMessage {
        UserMessage { content: UserMessageContent::Blocks(blocks) }
    }

    #[test]
    fn user_message_text_joins_text_blocks() {
        let message = UserMessage { content: UserMessageContent::Text("a".into()) };
        assert_eq!(get_user_message_text(&message), "a");
        let message = text_message(vec![
            UserContentBlock::Text { text: "a".into() },
            UserContentBlock::Image { image: MessageImage { content: ImageContent::Inline { data: "x".into(), mime_type: "image/png".into() }, upload_bytes: None } },
            UserContentBlock::Text { text: "b".into() },
        ]);
        assert_eq!(get_user_message_text(&message), "a\nb");
    }

    #[test]
    fn draft_images_come_from_inline_blocks_only() {
        let image_block = |content| UserContentBlock::Image { image: MessageImage { content, upload_bytes: None } };
        let message = text_message(vec![
            image_block(ImageContent::Inline { data: "aGVsbG8=".into(), mime_type: "image/png".into() }),
            image_block(ImageContent::SourceBase64 { data: "aGVsbG8=".into(), media_type: "image/png".into() }),
            image_block(ImageContent::SourceUrl { url: "/x".into() }),
            UserContentBlock::Other,
        ]);
        let images = get_user_message_draft_images(&message);
        assert_eq!(images.len(), 2);
        let string_message = UserMessage { content: UserMessageContent::Text("x".into()) };
        assert!(get_user_message_draft_images(&string_message).is_empty());
    }

    #[test]
    fn upload_url_matches_only_the_route() {
        assert!(is_upload_url("/api/sessions/abc/entries/def/user-image?blockIndex=2"));
        assert!(is_upload_url("/api/sessions/a-b_c.d/entries/e/user-image?blockIndex=0"));
        assert!(!is_upload_url("/api/sessions//entries/x/user-image?blockIndex=1"));
        assert!(!is_upload_url("/api/sessions/abc/entries/def/user-image?blockIndex="));
        assert!(!is_upload_url("/api/sessions/abc/entries/def/user-image?blockIndex=x"));
        assert!(!is_upload_url("https://evil.example/x"));
        assert!(!is_upload_url("/api/sessions/abc/entries/def/user-image?blockIndex=1&x=2"));
    }

    #[test]
    fn upload_reference_validation() {
        let image = MessageImage {
            content: ImageContent::SourceUrl { url: "/api/sessions/s/entries/e/user-image?blockIndex=1".into() },
            upload_bytes: Some(10),
        };
        assert_eq!(
            restore_upload_reference(&image, Some("image/png")),
            Ok(("/api/sessions/s/entries/e/user-image?blockIndex=1".into(), "image/png".into()))
        );
        assert_eq!(restore_upload_reference(&image, None), Err("Invalid image reference".into()));
        assert_eq!(restore_upload_reference(&image, Some("")), Err("Invalid image reference".into()));
        let no_bytes = MessageImage { upload_bytes: None, ..image.clone() };
        assert_eq!(restore_upload_reference(&no_bytes, Some("image/png")), Err("Invalid image reference".into()));
        let inline = MessageImage { content: ImageContent::Inline { data: "x".into(), mime_type: "image/png".into() }, upload_bytes: Some(1) };
        assert!(restore_upload_reference(&inline, Some("image/png")).is_err());
    }

    #[test]
    fn restored_content_type_must_match_exactly() {
        assert!(restored_image_content_type_ok(true, Some("image/png; charset=x"), "image/png"));
        assert!(!restored_image_content_type_ok(false, Some("image/png"), "image/png"));
        assert!(!restored_image_content_type_ok(true, Some("image/jpeg"), "image/png"));
        assert!(!restored_image_content_type_ok(true, None, "image/png"));
    }

    #[test]
    fn revoke_only_blob_urls() {
        assert_eq!(revoke_image_preview(&attached("blob:https://x/1")), Some("blob:https://x/1"));
        assert_eq!(revoke_image_preview(&attached("data:image/png;base64,x")), None);
    }

    #[test]
    fn picked_files_route_by_attach_handler() {
        let (files, action) = attach_picked_files(vec!["a".into()], true);
        assert_eq!(files, vec!["a"]);
        assert_eq!(action, PickedFilesAction::AttachFiles(vec!["a".into()]));
        let (_, action) = attach_picked_files(vec!["b".into()], false);
        assert_eq!(action, PickedFilesAction::ProcessImages(vec!["b".into()]));
    }
}

#[cfg(test)]
mod composer_images_depth_tests {
    use super::*;
    use super::tests::*;

    #[test]
    fn the_upload_route_matches_the_source_character_classes() {
        // `[\w.-]+` covers underscore and dot; `\d+` is ASCII digits only.
        assert!(is_upload_url("/api/sessions/a_b.c-d/entries/0/user-image?blockIndex=10"));
        assert!(!is_upload_url("/api/sessions/a b/entries/e/user-image?blockIndex=1"));
        assert!(!is_upload_url("/api/sessions/abc/entries/def/user-image?blockIndex=١"));
        assert!(!is_upload_url("/api/sessions/abc/entries/def/user-image?blockIndex=-1"));
        assert!(!is_upload_url("/api/sessions/abc/entries/def/user-image?blockIndex=1 "));
        assert!(!is_upload_url(""));
    }

    #[test]
    fn the_content_type_stops_at_the_first_semicolon() {
        assert!(restored_image_content_type_ok(
            true,
            Some("image/png;charset=utf-8;foo=bar"),
            "image/png"
        ));
        assert!(!restored_image_content_type_ok(true, Some("image/png "), "image/png"));
        assert!(!restored_image_content_type_ok(true, Some(";image/png"), "image/png"));
        assert!(!restored_image_content_type_ok(true, Some("image/PNG"), "image/png"));
    }

    #[test]
    fn draft_order_is_kept_and_the_source_cap_applies_last() {
        let draft = |data: &str| DraftImage {
            data: data.into(),
            mime_type: "image/png".into(),
        };
        let images = vec![
            draft("b25l"),
            DraftImage { data: "YmFk".into(), mime_type: "text/plain".into() },
            draft("dHdv"),
        ];
        let attached = draft_images_to_attached_images(Some(&images));
        assert_eq!(attached.len(), 2);
        assert_eq!(attached[0].preview_url, "data:image/png;base64,b25l");
        assert_eq!(attached[1].preview_url, "data:image/png;base64,dHdv");

        let many: Vec<DraftImage> = (0..MAX_ATTACHED_IMAGES + 3).map(|_| draft("eA==")).collect();
        assert_eq!(
            draft_images_to_attached_images(Some(&many)).len(),
            MAX_ATTACHED_IMAGES
        );
    }

    #[test]
    fn restoring_a_reference_rejects_a_url_that_is_not_the_route() {
        let image = MessageImage {
            content: ImageContent::SourceUrl { url: "https://example/x".into() },
            upload_bytes: Some(1),
        };
        assert_eq!(
            restore_upload_reference(&image, Some("image/png")),
            Err("Invalid image reference".into())
        );
        let empty = MessageImage {
            content: ImageContent::SourceUrl { url: String::new() },
            upload_bytes: Some(1),
        };
        assert!(restore_upload_reference(&empty, Some("image/png")).is_err());
    }

    #[test]
    fn only_a_blob_preview_is_revoked() {
        let images = [
            AttachedImage { preview_url: "blob:".into(), ..attached("") },
            AttachedImage { preview_url: "blob:https://x/y".into(), ..attached("") },
            AttachedImage { preview_url: "data:image/png;base64,x".into(), ..attached("") },
            AttachedImage { preview_url: "/api/x".into(), ..attached("") },
        ];
        assert_eq!(revoke_image_preview(&images[0]), Some("blob:"));
        assert_eq!(revoke_image_preview(&images[1]), Some("blob:https://x/y"));
        assert_eq!(revoke_image_preview(&images[2]), None);
        assert_eq!(revoke_image_preview(&images[3]), None);
    }

    #[test]
    fn attached_previews_are_data_urls_and_never_blob_urls() {
        let attached = draft_image_to_attached_image(&DraftImage {
            data: "eA==".into(),
            mime_type: "image/jpeg".into(),
        });
        assert_eq!(attached.preview_url, "data:image/jpeg;base64,eA==");
        assert_eq!(revoke_image_preview(&attached), None);
    }
}
