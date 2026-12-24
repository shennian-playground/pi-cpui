//! Translated from pi-web lib/prompt-recovery.ts, function by function:
//! `extractMessageText` (a string content is the text; anything that is not
//! an array is `""`; otherwise each block that is an object with
//! `type === "text"` and a string `text` contributes it, empty strings are
//! filtered out and the rest joined with `"\n"`), `imageSignature` (a block
//! that is not an object or whose `type` is not `"image"` is `""`; with a
//! `source` object: `mime = typeof media_type === "string" ? media_type : ""`,
//! a `url` source carrying a numeric `uploadBytes` signs as
//! `image:${mime}:${uploadBytes}` — the history read's deferred form — else a
//! string `data` signs as `image:${mime}:${base64DecodedBytes(data)}`, and
//! anything else as `url:${mime}:${url}`; without a `source` object the flat
//! shape signs as `image:${mimeType ?? ""}:${data ? decoded bytes : 0}`) and
//! `userMessageKey(message)` (`JSON.stringify({ text, images })`: a string
//! content keeps its text and no images; a non-array content is `{ text: "",
//! images: [] }`; an array takes `extractMessageText` and the non-empty image
//! signatures as `images`). The comment's reason: "A prompt's own bubble holds
//! the image inline, while a history read defers it to a URL (`uploadBytes`),
//! so the key cannot compare the data; within one prompt's text, the type and
//! the byte count tell its images apart. Comparing base64 strings of several
//! MiB, or hashing them, would cost the send that much."
//!
//! TODO(untranslated): none — the module is pure string work; the
//! `base64DecodedBytes` helper is restated below from the base64 length rule.

pub const MODULE: &str = "lib/prompt-recovery.ts";

/// The signature prefixes: `image:` for inline and deferred bytes, `url:` for
/// a plain URL.
pub const SIGNATURE_IMAGE_PREFIX: &str = "image:";
pub const SIGNATURE_URL_PREFIX: &str = "url:";
/// The separator between the signature's fields.
pub const SIGNATURE_SEPARATOR: char = ':';
/// The text block's `type` value.
pub const BLOCK_TYPE_TEXT: &str = "text";
/// The image block's `type` value.
pub const BLOCK_TYPE_IMAGE: &str = "image";

/// One content block as the two functions read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PromptBlock {
    /// `{ type: "text", text: "…" }`.
    Text(String),
    /// An image in the flat shape: `{ type: "image", data?, mimeType? }`.
    FlatImage { data: Option<String>, mime_type: Option<String> },
    /// An image carrying a `source` object.
    SourcedImage {
        source_type: Option<String>,
        media_type: Option<String>,
        data: Option<String>,
        url: Option<String>,
        upload_bytes: Option<u64>,
    },
    /// Anything else (a non-object, or an unknown type).
    Other,
}

/// The content of a message, as `userMessageKey` reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MessageContent {
    Text(String),
    Blocks(Vec<PromptBlock>),
    /// Not an array and not a string (`undefined`, a number, an object).
    Unreadable,
}

/// `base64DecodedBytes(data)`: the byte count a base64 string decodes to.
/// Groups of four characters give three bytes, a trailing group of three
/// characters gives two, of two characters one; padding and whitespace are
/// ignored.
pub fn base64_decoded_bytes(data: &str) -> usize {
    let cleaned: Vec<u8> = data
        .bytes()
        .filter(|byte| !byte.is_ascii_whitespace())
        .collect();
    let mut padding = 0usize;
    for byte in cleaned.iter().rev() {
        if *byte == b'=' {
            padding += 1;
        } else {
            break;
        }
    }
    let significant = cleaned.len().saturating_sub(padding);
    let full = significant / 4;
    let remainder = significant % 4;
    full * 3
        + match remainder {
            0 => 0,
            1 => 0,
            2 => 1,
            _ => 2,
        }
}

/// `extractMessageText`: a string content is the text; a block list keeps the
/// text blocks, joined with `"\n"`; anything else is `""`.
pub fn extract_message_text(content: &MessageContent) -> String {
    match content {
        MessageContent::Text(text) => text.clone(),
        MessageContent::Unreadable => String::new(),
        MessageContent::Blocks(blocks) => {
            let parts: Vec<&str> = blocks
                .iter()
                .filter_map(|block| match block {
                    PromptBlock::Text(text) if !text.is_empty() => Some(text.as_str()),
                    _ => None,
                })
                .collect();
            parts.join("\n")
        }
    }
}

/// `imageSignature(block)`: the type-plus-size (or type-plus-URL) part of the
/// key; a non-image or an unrecognised block is `""`.
pub fn image_signature(block: &PromptBlock) -> String {
    match block {
        PromptBlock::Text(_) | PromptBlock::Other => String::new(),
        PromptBlock::FlatImage { data, mime_type } => {
            let mime = mime_type.clone().unwrap_or_default();
            let size = match data {
                Some(data) => base64_decoded_bytes(data),
                None => 0,
            };
            format!("{SIGNATURE_IMAGE_PREFIX}{mime}{SIGNATURE_SEPARATOR}{size}")
        }
        PromptBlock::SourcedImage {
            source_type,
            media_type,
            data,
            url,
            upload_bytes,
        } => {
            let mime = media_type.clone().unwrap_or_default();
            if source_type.as_deref() == Some("url") {
                if let Some(upload_bytes) = upload_bytes {
                    return format!(
                        "{SIGNATURE_IMAGE_PREFIX}{mime}{SIGNATURE_SEPARATOR}{upload_bytes}"
                    );
                }
            }
            if let Some(data) = data {
                return format!(
                    "{SIGNATURE_IMAGE_PREFIX}{mime}{SIGNATURE_SEPARATOR}{}",
                    base64_decoded_bytes(data)
                );
            }
            let url = url.clone().unwrap_or_default();
            format!("{SIGNATURE_URL_PREFIX}{mime}{SIGNATURE_SEPARATOR}{url}")
        }
    }
}

/// `userMessageKey(message)`: the canonical key `{ text, images }`.
/// `Unreadable` is `{ text: "", images: [] }`, a string content keeps its
/// text, and a block list takes the extracted text and the non-empty image
/// signatures.
pub fn user_message_key(content: &MessageContent) -> String {
    let text = match content {
        MessageContent::Text(text) => text.clone(),
        MessageContent::Unreadable => String::new(),
        MessageContent::Blocks(_) => extract_message_text(content),
    };
    let images: Vec<String> = match content {
        MessageContent::Blocks(blocks) => blocks
            .iter()
            .map(image_signature)
            .filter(|signature| !signature.is_empty())
            .collect(),
        _ => Vec::new(),
    };
    key_json(&text, &images)
}

/// The JSON text `JSON.stringify({ text, images })` produces with no spaces.
fn key_json(text: &str, images: &[String]) -> String {
    let images_json = images
        .iter()
        .map(|image| json_string(image))
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"text\":{},\"images\":[{}]}}",
        json_string(text),
        images_json
    )
}

fn json_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_constants_match_source() {
        assert_eq!(SIGNATURE_IMAGE_PREFIX, "image:");
        assert_eq!(SIGNATURE_URL_PREFIX, "url:");
        assert_eq!(SIGNATURE_SEPARATOR, ':');
        assert_eq!(BLOCK_TYPE_TEXT, "text");
        assert_eq!(BLOCK_TYPE_IMAGE, "image");
    }

    #[test]
    fn base64_lengths_match_the_helper() {
        // Empty, one group, padding cases.
        assert_eq!(base64_decoded_bytes(""), 0);
        assert_eq!(base64_decoded_bytes("AAAA"), 3);
        assert_eq!(base64_decoded_bytes("AAA="), 2);
        assert_eq!(base64_decoded_bytes("AA=="), 1);
        assert_eq!(base64_decoded_bytes("AAAAAA=="), 4);
        // Whitespace inside is ignored.
        assert_eq!(base64_decoded_bytes("AA AA"), 3);
    }

    #[test]
    fn the_text_extraction_matches_source() {
        assert_eq!(
            extract_message_text(&MessageContent::Text("hi".into())),
            "hi"
        );
        assert_eq!(extract_message_text(&MessageContent::Unreadable), "");
        // Text blocks joined with a newline; empty ones dropped.
        let blocks = MessageContent::Blocks(vec![
            PromptBlock::Text("a".into()),
            PromptBlock::Other,
            PromptBlock::Text(String::new()),
            PromptBlock::Text("b".into()),
        ]);
        assert_eq!(extract_message_text(&blocks), "a\nb");
        assert_eq!(
            extract_message_text(&MessageContent::Blocks(vec![PromptBlock::Text(String::new())])),
            ""
        );
    }

    #[test]
    fn the_image_signatures_match_source() {
        // A non-image block has no signature.
        assert_eq!(image_signature(&PromptBlock::Other), "");
        assert_eq!(image_signature(&PromptBlock::Text("x".into())), "");

        // The flat shape: mime type plus the decoded byte count.
        assert_eq!(
            image_signature(&PromptBlock::FlatImage {
                data: Some("AAAA".into()),
                mime_type: Some("image/png".into()),
            }),
            "image:image/png:3"
        );
        // No data: zero bytes.
        assert_eq!(
            image_signature(&PromptBlock::FlatImage {
                data: None,
                mime_type: None,
            }),
            "image::0"
        );

        // A deferred URL source: the type plus uploadBytes.
        assert_eq!(
            image_signature(&PromptBlock::SourcedImage {
                source_type: Some("url".into()),
                media_type: Some("image/png".into()),
                data: None,
                url: Some("https://x/y.png".into()),
                upload_bytes: Some(4096),
            }),
            "image:image/png:4096"
        );
        // An inline sourced image: the decoded byte count.
        assert_eq!(
            image_signature(&PromptBlock::SourcedImage {
                source_type: Some("base64".into()),
                media_type: Some("image/jpeg".into()),
                data: Some("AAAA".into()),
                url: None,
                upload_bytes: None,
            }),
            "image:image/jpeg:3"
        );
        // A URL source without uploadBytes and without data falls to the URL form.
        assert_eq!(
            image_signature(&PromptBlock::SourcedImage {
                source_type: Some("url".into()),
                media_type: Some("image/png".into()),
                data: None,
                url: Some("https://x/y.png".into()),
                upload_bytes: None,
            }),
            "url:image/png:https://x/y.png"
        );
    }

    #[test]
    fn the_keys_match_source() {
        // A string content: text kept, no images.
        assert_eq!(
            user_message_key(&MessageContent::Text("hi".into())),
            "{\"text\":\"hi\",\"images\":[]}"
        );
        // An unreadable content: empty text, no images.
        assert_eq!(
            user_message_key(&MessageContent::Unreadable),
            "{\"text\":\"\",\"images\":[]}"
        );
        // Blocks: the text joined and the image signatures filtered to the
        // non-empty ones.
        let blocks = MessageContent::Blocks(vec![
            PromptBlock::Text("look".into()),
            PromptBlock::FlatImage {
                data: Some("AAAA".into()),
                mime_type: Some("image/png".into()),
            },
            PromptBlock::Other,
        ]);
        assert_eq!(
            user_message_key(&blocks),
            "{\"text\":\"look\",\"images\":[\"image:image/png:3\"]}"
        );
        // Escapes match JSON.stringify.
        assert_eq!(
            user_message_key(&MessageContent::Text("a\"b\nc".into())),
            "{\"text\":\"a\\\"b\\nc\",\"images\":[]}"
        );
    }
}
