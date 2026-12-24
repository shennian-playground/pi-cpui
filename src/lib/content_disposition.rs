//! Translated from pi-web lib/content-disposition.ts.

/// RFC 5987 percent-encoding: `encodeURIComponent` plus the characters it
/// leaves alone that the header may not carry. `encodeURIComponent` escapes
/// everything except `A-Z a-z 0-9 - _ . ! ~ * ' ( )`; those last characters
/// are then escaped too, as uppercase `%XX`.
pub fn encode_header_value(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        let unescaped = byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~');
        if unescaped {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// `contentDisposition(disposition, fileName, fallback)`: an ASCII `filename`
/// with every non-printable/header-unsafe character replaced by `_` (or the
/// fallback when nothing is left), plus the exact UTF-8 name in `filename*`.
pub fn content_disposition(disposition: &str, file_name: &str, fallback: &str) -> String {
    let mut ascii_name = String::new();
    for character in file_name.chars() {
        let code = character as u32;
        let unsafe_char = !(0x20..=0x7e).contains(&code) || matches!(character, '"' | '\\' | ';' | '\r' | '\n');
        ascii_name.push(if unsafe_char { '_' } else { character });
    }
    if ascii_name.is_empty() {
        ascii_name = fallback.to_string();
    }
    format!(
        "{disposition}; filename=\"{ascii_name}\"; filename*=UTF-8''{}",
        encode_header_value(file_name)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_encoding_matches_encode_uri_component_plus_extra() {
        assert_eq!(encode_header_value("abc-_.~"), "abc-_.~");
        assert_eq!(encode_header_value("a b"), "a%20b");
        assert_eq!(encode_header_value("!*'()"), "%21%2A%27%28%29");
        assert_eq!(encode_header_value("a/b"), "a%2Fb");
        assert_eq!(encode_header_value("é"), "%C3%A9");
        assert_eq!(encode_header_value("\n"), "%0A");
    }

    #[test]
    fn ascii_name_replaces_header_unsafe_and_non_ascii() {
        assert_eq!(
            content_disposition("attachment", "a b;\"c\\.txt", "file"),
            "attachment; filename=\"a b__c_.txt\"; filename*=UTF-8''a%20b%3B%22c%5C.txt"
        );
        assert_eq!(
            content_disposition("inline", "报告.pdf", "file"),
            "inline; filename=\"___.pdf\"; filename*=UTF-8''%E6%8A%A5%E5%91%8A.pdf"
        );
    }

    #[test]
    fn fallback_is_used_when_nothing_printable_is_left() {
        assert_eq!(
            content_disposition("attachment", "\u{7f}\u{1}", "download"),
            "attachment; filename=\"download\"; filename*=UTF-8''%7F%01"
        );
    }

    #[test]
    fn ascii_name_keeps_printable_ascii() {
        assert_eq!(
            content_disposition("attachment", "report 2024.csv", "f"),
            "attachment; filename=\"report 2024.csv\"; filename*=UTF-8''report%202024.csv"
        );
    }
}
