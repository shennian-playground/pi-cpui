//! Translated from pi-web lib/safe-decode.ts: `safeDecode(value)` is
//! `decodeURIComponent(value)`, or the text unchanged when it is not valid
//! percent-encoding.
//!
//! The port implements the same rule: a valid `%XX` sequence is decoded to
//! its byte, a run of percent bytes is read as UTF-8 (a run that is not valid
//! UTF-8 leaves the whole input unchanged, as `decodeURIComponent` throws),
//! and any `%` not followed by two hex digits leaves the input unchanged.

pub const MODULE: &str = "lib/safe-decode.ts";

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// `safeDecode(value)`: `decodeURIComponent`'s result when the input is valid
/// percent-encoding, else the input unchanged.
pub fn safe_decode(value: &str) -> String {
    match try_decode(value) {
        Some(decoded) => decoded,
        None => value.to_string(),
    }
}

fn try_decode(value: &str) -> Option<String> {
    let bytes = value.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] != b'%' {
            out.push(bytes[index]);
            index += 1;
            continue;
        }
        // A run of percent bytes decodes together as UTF-8, like
        // decodeURIComponent's handling of multi-byte sequences.
        let mut run: Vec<u8> = Vec::new();
        while index < bytes.len() && bytes[index] == b'%' {
            // Not enough characters left for the two hex digits.
            if index + 2 >= bytes.len() {
                return None;
            }
            let high = hex_value(bytes[index + 1])?;
            let low = hex_value(bytes[index + 2])?;
            run.push((high << 4) | low);
            index += 3;
        }
        let decoded = String::from_utf8(run).ok()?;
        out.extend_from_slice(decoded.as_bytes());
    }
    String::from_utf8(out).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_text_is_unchanged() {
        assert_eq!(safe_decode("hello"), "hello");
        assert_eq!(safe_decode(""), "");
    }

    #[test]
    fn percent_encoding_decodes() {
        assert_eq!(safe_decode("a%20b"), "a b");
        assert_eq!(safe_decode("%2Fpath%2Fto"), "/path/to");
        // Lowercase and uppercase hex agree.
        assert_eq!(safe_decode("%2f"), "/");
    }

    #[test]
    fn utf8_bytes_in_a_run_decode() {
        // %E4 %BD %A0 is 你.
        assert_eq!(safe_decode("%E4%BD%A0"), "你");
    }

    #[test]
    fn invalid_encoding_is_left_unchanged() {
        assert_eq!(safe_decode("%"), "%");
        assert_eq!(safe_decode("%2"), "%2");
        assert_eq!(safe_decode("%ZZ"), "%ZZ");
        // A percent run that is not valid UTF-8 leaves the whole input alone.
        assert_eq!(safe_decode("%E4%BD"), "%E4%BD");
    }
}
