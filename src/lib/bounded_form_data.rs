//! Translated from pi-web lib/bounded-form-data.ts.
//!
//! The complete wire body is refused once it passes `maxBytes`, which also
//! bounds chunked requests where Content-Length is unavailable or false.
//! `Request`/`FormData` are web-platform bodies that Rust has no equivalent
//! for here; the size decisions and the chunk accumulation are translated and
//! the multipart parser itself is left to the HTTP integration.

use std::fmt;

/// `RequestBodyTooLargeError`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RequestBodyTooLargeError;

pub const REQUEST_BODY_TOO_LARGE_MESSAGE: &str = "Request body exceeds the allowed size";
/// `Number.MAX_SAFE_INTEGER`, the largest integer JS accepts from `Number()`.
pub const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;

impl fmt::Display for RequestBodyTooLargeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(REQUEST_BODY_TOO_LARGE_MESSAGE)
    }
}

impl std::error::Error for RequestBodyTooLargeError {}

/// `declaredContentLength(request)` for an already-read header value:
/// `None` for absent/empty, any non-digit, or an unsafe integer.
pub fn declared_content_length(value: Option<&str>) -> Option<u64> {
    let value = value?;
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let length: u64 = value.parse().ok()?;
    if length <= MAX_SAFE_INTEGER {
        Some(length)
    } else {
        None
    }
}

/// `readBodyWithinLimit` over already-decoded chunks. A declared length above
/// the limit fails immediately; otherwise chunks are accumulated and the limit
/// is checked before each chunk is appended, matching the reader loop.
pub fn read_body_within_limit(
    declared: Option<u64>,
    chunks: impl IntoIterator<Item = Vec<u8>>,
    max_bytes: u64,
) -> Result<Vec<u8>, RequestBodyTooLargeError> {
    if let Some(declared) = declared {
        if declared > max_bytes {
            return Err(RequestBodyTooLargeError);
        }
    }
    let mut body = Vec::new();
    for chunk in chunks {
        let size = body.len() as u64;
        // `size + value.byteLength > maxBytes`, the reader
        // loop's own check, whether or not a length was
        // declared.
        if size + chunk.len() as u64 > max_bytes {
            return Err(RequestBodyTooLargeError);
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

/// `content-type` header passed to the `Response` used for `formData()`.
pub fn form_data_content_type(content_type: Option<&str>) -> Option<(&'static str, &str)> {
    content_type.map(|value| ("content-type", value))
}

/// TODO(untranslated): parseFormDataWithinLimit — the actual multipart parser
/// belongs to `Response(FormData)` in the web platform. The size bound is
/// translated above; the HTTP integration must run the multipart parser after
/// `read_body_within_limit` succeeds.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declared_length_accepts_plain_digits() {
        assert_eq!(declared_content_length(Some("0")), Some(0));
        assert_eq!(declared_content_length(Some("42")), Some(42));
        assert_eq!(declared_content_length(Some("00042")), Some(42));
        assert_eq!(declared_content_length(Some("9007199254740991")), Some(MAX_SAFE_INTEGER));
    }

    #[test]
    fn declared_length_rejects_non_digits_and_overflow() {
        assert_eq!(declared_content_length(None), None);
        assert_eq!(declared_content_length(Some("")), None);
        assert_eq!(declared_content_length(Some("4.2")), None);
        assert_eq!(declared_content_length(Some("-1")), None);
        assert_eq!(declared_content_length(Some(" 4")), None);
        assert_eq!(declared_content_length(Some("4 ")), None);
        assert_eq!(declared_content_length(Some("9007199254740992")), None);
        assert_eq!(declared_content_length(Some("99999999999999999999")), None);
    }

    #[test]
    fn declared_length_over_limit_fails_before_reading() {
        assert_eq!(
            read_body_within_limit(Some(11), Vec::<Vec<u8>>::new(), 10),
            Err(RequestBodyTooLargeError)
        );
        // Equal to the limit is allowed.
        assert_eq!(read_body_within_limit(Some(10), vec![b"0123456789".to_vec()], 10).unwrap().len(), 10);
    }

    #[test]
    fn chunks_are_bounded_and_concatenated() {
        let body = read_body_within_limit(None, vec![b"hi".to_vec(), b"!".to_vec()], 5).unwrap();
        assert_eq!(body, b"hi!");
        // The reader loop's own check is `>`, so a body of
        // exactly the limit is allowed.
        let body = read_body_within_limit(None, vec![b"hi".to_vec(), b"!!!".to_vec()], 5).unwrap();
        assert_eq!(body, b"hi!!!");
        assert_eq!(
            read_body_within_limit(None, vec![b"hi".to_vec(), b"!!!!".to_vec()], 5),
            Err(RequestBodyTooLargeError)
        );
    }

    #[test]
    fn empty_chunks_do_not_advance_size() {
        let body = read_body_within_limit(None, vec![vec![], vec![]], 0).unwrap();
        assert!(body.is_empty());
    }

    #[test]
    fn content_type_header_is_optional() {
        assert_eq!(form_data_content_type(None), None);
        assert_eq!(
            form_data_content_type(Some("multipart/form-data; boundary=x")),
            Some(("content-type", "multipart/form-data; boundary=x"))
        );
    }

    #[test]
    fn error_message_matches_source() {
        assert_eq!(RequestBodyTooLargeError.to_string(), "Request body exceeds the allowed size");
    }
}

#[cfg(test)]
mod bounded_form_data_depth_tests {
    use super::*;

    #[test]
    fn the_declared_length_bounds_before_any_read() {
        // A declared length above the limit fails at once.
        assert_eq!(
            read_body_within_limit(Some(11), Vec::<Vec<u8>>::new(), 10),
            Err(RequestBodyTooLargeError)
        );
        // Exactly the limit passes.
        assert!(read_body_within_limit(Some(10), vec![b"0123456789".to_vec()], 10).is_ok());
        // A declared length is not re-checked per chunk.
        assert!(read_body_within_limit(
            Some(10),
            vec![b"0123456789".to_vec(), b"".to_vec()],
            10
        )
        .is_ok());
    }

    #[test]
    fn the_reader_loop_check_is_strictly_greater() {
        // `size + value.byteLength > maxBytes`, for a
        // chunked body as for a declared one.
        assert!(read_body_within_limit(None, vec![b"12345".to_vec()], 5).is_ok());
        assert_eq!(
            read_body_within_limit(None, vec![b"123456".to_vec()], 5),
            Err(RequestBodyTooLargeError)
        );
        assert!(read_body_within_limit(Some(5), vec![b"12345".to_vec()], 5).is_ok());
    }

    #[test]
    fn a_body_of_no_chunks_is_empty() {
        assert_eq!(read_body_within_limit(None, Vec::<Vec<u8>>::new(), 0).unwrap(), Vec::<u8>::new());
    }

    #[test]
    fn the_content_type_header_reaches_the_form_data_response() {
        // `headers = contentType ? { "content-type": contentType } : undefined`.
        assert_eq!(form_data_content_type(None), None);
        assert_eq!(
            form_data_content_type(Some("multipart/form-data; boundary=--x")),
            Some(("content-type", "multipart/form-data; boundary=--x"))
        );
    }
}
