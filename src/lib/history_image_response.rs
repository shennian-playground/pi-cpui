//! Translated from pi-web lib/history-image-response.ts.
//!
//! `GET /api/…/user-image`: serve one base64 image block from a session entry,
//! with bounded decoding and immutable caching.
//!
//! TODO(untranslated): historyImageResponse — `NextResponse`, `Request` URL
//! parsing and `readSessionEntryById` are host APIs. The block/index/mime/size
//! decisions and the base64 decoder are translated.

use crate::lib::codemode_settings::SettingsValue;

pub const MAX_TOOL_RESULT_IMAGE_BYTES: usize = 10 * 1024 * 1024;
pub const TOOL_RESULT_IMAGE_MIMES: [&str; 6] = [
    "image/png", "image/jpeg", "image/webp", "image/gif", "image/bmp", "image/avif",
];
pub const HISTORY_IMAGE_CACHE_CONTROL: &str = "private, max-age=31536000, immutable";

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct ImageSource {
    pub kind: String,
    pub data: String,
    pub media_type: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct ImageBlock {
    pub kind: String,
    pub data: Option<String>,
    pub mime_type: Option<String>,
    pub source: Option<ImageSource>,
}

/// `readBase64Image`: inline `{data, mimeType}` or `{source: {type:"base64",…}}`.
pub fn read_base64_image(block: Option<&ImageBlock>) -> Option<(String, String)> {
    let block = block?;
    if block.kind != "image" {
        return None;
    }
    if let (Some(data), Some(mime)) = (&block.data, &block.mime_type) {
        return Some((data.clone(), mime.clone()));
    }
    let source = block.source.as_ref()?;
    if source.kind == "base64" {
        return Some((source.data.clone(), source.media_type.clone()));
    }
    None
}

/// The block index query: digits only, a safe integer >= 0.
pub fn parse_block_index(value: Option<&str>) -> Result<usize, (u16, &'static str)> {
    let Some(value) = value else {
        return Err((400, "Valid blockIndex is required"));
    };
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err((400, "Valid blockIndex is required"));
    }
    let index: u64 = value.parse().map_err(|_| (400, "Valid blockIndex is required"))?;
    if index > 9_007_199_254_740_991 {
        return Err((400, "Valid blockIndex is required"));
    }
    Ok(index as usize)
}

fn base64_value(byte: u8) -> Option<u8> {
    match byte {
        b'A'..=b'Z' => Some(byte - b'A'),
        b'a'..=b'z' => Some(byte - b'a' + 26),
        b'0'..=b'9' => Some(byte - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

/// `decodeBoundedBase64`: reject malformed/oversized payloads before
/// allocating; then decode and bound the byte length.
pub fn decode_bounded_base64(data: &str) -> Option<Vec<u8>> {
    let max_length = MAX_TOOL_RESULT_IMAGE_BYTES.div_ceil(3) * 4 + 4;
    if data.is_empty()
        || data.len() > max_length
        || data.len() % 4 != 0
    {
        return None;
    }
    let bytes = data.as_bytes();
    let padding = bytes.iter().rev().take_while(|byte| **byte == b'=').count();
    if padding > 2 {
        return None;
    }
    let body_len = bytes.len() - padding;
    if !bytes[..body_len].iter().all(|byte| base64_value(*byte).is_some()) {
        return None;
    }
    if !bytes[body_len..].iter().all(|byte| *byte == b'=') {
        return None;
    }
    let mut out = Vec::with_capacity(body_len * 3 / 4);
    let mut chunk = [0u8; 4];
    let mut index = 0;
    while index < body_len {
        let take = (body_len - index).min(4);
        for slot in 0..take {
            chunk[slot] = base64_value(bytes[index + slot])?;
        }
        for slot in take..4 {
            chunk[slot] = 0;
        }
        let combined = ((chunk[0] as u32) << 18) | ((chunk[1] as u32) << 12) | ((chunk[2] as u32) << 6) | chunk[3] as u32;
        out.push((combined >> 16) as u8);
        if take > 2 {
            out.push((combined >> 8) as u8);
        }
        if take > 3 {
            out.push(combined as u8);
        }
        index += take;
    }
    if out.is_empty() || out.len() > MAX_TOOL_RESULT_IMAGE_BYTES {
        return None;
    }
    Some(out)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HistoryImageOutcome {
    Error { status: u16, message: &'static str },
    Image { mime: String, bytes: Vec<u8> },
}

/// The response decisions after the entry/block lookup.
pub fn history_image_from_block(
    block: Option<&ImageBlock>,
    mime_supported: impl Fn(&str) -> bool,
) -> HistoryImageOutcome {
    let Some(image) = read_base64_image(block) else {
        return HistoryImageOutcome::Error { status: 404, message: "Message image not found" };
    };
    if !mime_supported(&image.1) {
        return HistoryImageOutcome::Error { status: 415, message: "Unsupported image type" };
    }
    match decode_bounded_base64(&image.0) {
        Some(bytes) => HistoryImageOutcome::Image { mime: image.1, bytes },
        None => HistoryImageOutcome::Error { status: 413, message: "Invalid or oversized image data" },
    }
}

pub fn is_tool_result_image_mime(mime: &str) -> bool {
    TOOL_RESULT_IMAGE_MIMES.contains(&mime)
}

/// `isRecord(block)`: an object is the only record shape.
pub fn is_record(value: &SettingsValue) -> bool {
    matches!(value, SettingsValue::Object(_))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(data: Option<&str>, mime: Option<&str>) -> ImageBlock {
        ImageBlock {
            kind: "image".into(),
            data: data.map(str::to_string),
            mime_type: mime.map(str::to_string),
            source: None,
        }
    }

    #[test]
    fn constants_match_source() {
        assert_eq!(MAX_TOOL_RESULT_IMAGE_BYTES, 10_485_760);
        assert_eq!(TOOL_RESULT_IMAGE_MIMES.len(), 6);
        assert_eq!(HISTORY_IMAGE_CACHE_CONTROL, "private, max-age=31536000, immutable");
    }

    #[test]
    fn reads_inline_and_source_base64() {
        assert_eq!(read_base64_image(Some(&block(Some("abc"), Some("image/png")))), Some(("abc".into(), "image/png".into())));
        assert_eq!(read_base64_image(Some(&block(None, None))), None);
        let source = ImageBlock {
            kind: "image".into(),
            source: Some(ImageSource { kind: "base64".into(), data: "x".into(), media_type: "image/gif".into() }),
            ..Default::default()
        };
        assert_eq!(read_base64_image(Some(&source)), Some(("x".into(), "image/gif".into())));
        let url_source = ImageBlock {
            kind: "image".into(),
            source: Some(ImageSource { kind: "url".into(), ..Default::default() }),
            ..Default::default()
        };
        assert_eq!(read_base64_image(Some(&url_source)), None);
        assert_eq!(read_base64_image(None), None);
        assert_eq!(read_base64_image(Some(&ImageBlock { kind: "text".into(), ..Default::default() })), None);
    }

    #[test]
    fn block_index_must_be_a_non_negative_integer() {
        assert_eq!(parse_block_index(Some("0")), Ok(0));
        assert_eq!(parse_block_index(Some("12")), Ok(12));
        assert_eq!(parse_block_index(Some("-1")), Err((400, "Valid blockIndex is required")));
        assert_eq!(parse_block_index(Some("1.5")), Err((400, "Valid blockIndex is required")));
        assert_eq!(parse_block_index(None), Err((400, "Valid blockIndex is required")));
        assert_eq!(parse_block_index(Some("99999999999999999999")), Err((400, "Valid blockIndex is required")));
    }

    #[test]
    fn decodes_standard_base64() {
        assert_eq!(decode_bounded_base64("aGVsbG8=").as_deref(), Some(&b"hello"[..]));
        assert_eq!(decode_bounded_base64("YQ==").as_deref(), Some(&b"a"[..]));
        assert_eq!(decode_bounded_base64("YWI=").as_deref(), Some(&b"ab"[..]));
        assert_eq!(decode_bounded_base64("YWJj").as_deref(), Some(&b"abc"[..]));
    }

    #[test]
    fn rejects_malformed_or_empty_base64() {
        for data in ["", "a", "abc", "ab=c", "a===", "YQ===", "Y Q==", "YQ==\n"] {
            assert_eq!(decode_bounded_base64(data), None, "{data}");
        }
    }

    #[test]
    fn response_decisions_match_statuses() {
        let image = block(Some("aGVsbG8="), Some("image/png"));
        assert!(matches!(
            history_image_from_block(Some(&image), is_tool_result_image_mime),
            HistoryImageOutcome::Image { .. }
        ));
        assert_eq!(
            history_image_from_block(Some(&block(None, None)), is_tool_result_image_mime),
            HistoryImageOutcome::Error { status: 404, message: "Message image not found" }
        );
        assert_eq!(
            history_image_from_block(Some(&block(Some("aGVsbG8="), Some("text/plain"))), is_tool_result_image_mime),
            HistoryImageOutcome::Error { status: 415, message: "Unsupported image type" }
        );
        assert_eq!(
            history_image_from_block(Some(&block(Some("bad"), Some("image/png"))), is_tool_result_image_mime),
            HistoryImageOutcome::Error { status: 413, message: "Invalid or oversized image data" }
        );
    }
}

#[cfg(test)]
mod history_image_response_depth_tests {
    use super::*;

    fn block(data: Option<&str>, mime: Option<&str>) -> ImageBlock {
        ImageBlock {
            kind: "image".into(),
            data: data.map(str::to_string),
            mime_type: mime.map(str::to_string),
            source: None,
        }
    }

    #[test]
    fn the_cache_header_is_immutable() {
        assert_eq!(
            HISTORY_IMAGE_CACHE_CONTROL,
            "private, max-age=31536000, immutable"
        );
        assert_eq!(MAX_TOOL_RESULT_IMAGE_BYTES, 10 * 1024 * 1024);
        assert_eq!(TOOL_RESULT_IMAGE_MIMES.len(), 6);
    }

    #[test]
    fn the_block_index_is_a_safe_integer() {
        assert_eq!(parse_block_index(Some("0")), Ok(0));
        assert_eq!(parse_block_index(Some("12")), Ok(12));
        assert_eq!(parse_block_index(Some("-1")), Err((400, "Valid blockIndex is required")));
        assert_eq!(parse_block_index(Some("1.5")), Err((400, "Valid blockIndex is required")));
        assert_eq!(
            parse_block_index(Some("99999999999999999999")),
            Err((400, "Valid blockIndex is required"))
        );
        assert_eq!(
            parse_block_index(None),
            Err((400, "Valid blockIndex is required"))
        );
    }

    #[test]
    fn the_mime_must_be_supported() {
        for mime in TOOL_RESULT_IMAGE_MIMES {
            assert!(is_tool_result_image_mime(mime), "{mime}");
        }
        assert!(!is_tool_result_image_mime("image/svg+xml"));
    }

    #[test]
    fn the_decisions_answer_the_source_statuses() {
        let image = block(Some("aGVsbG8="), Some("image/png"));
        assert!(matches!(
            history_image_from_block(Some(&image), is_tool_result_image_mime),
            HistoryImageOutcome::Image { .. }
        ));
        assert_eq!(
            history_image_from_block(Some(&block(None, None)), is_tool_result_image_mime),
            HistoryImageOutcome::Error {
                status: 404,
                message: "Message image not found"
            }
        );
        assert_eq!(
            history_image_from_block(
                Some(&block(Some("aGVsbG8="), Some("text/plain"))),
                is_tool_result_image_mime
            ),
            HistoryImageOutcome::Error {
                status: 415,
                message: "Unsupported image type"
            }
        );
        assert_eq!(
            history_image_from_block(
                Some(&block(Some("bad"), Some("image/png"))),
                is_tool_result_image_mime
            ),
            HistoryImageOutcome::Error {
                status: 413,
                message: "Invalid or oversized image data"
            }
        );
    }

    #[test]
    fn the_base64_bound_rejects_oversized_payloads() {
        // Longer than `Math.ceil(max * 4 / 3) + 4`
        // is refused before decoding.
        let long = "A".repeat(MAX_TOOL_RESULT_IMAGE_BYTES.div_ceil(3) * 4 + 5);
        assert_eq!(decode_bounded_base64(&long), None);
        // A length that is not a multiple of 4 is
        // refused.
        assert_eq!(decode_bounded_base64("aGVsbG9"), None);
    }
}
