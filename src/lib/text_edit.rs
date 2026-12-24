//! Translated from pi-web lib/text-edit.ts, function by function: in-place
//! editing of one existing text file (ADR 0009) — the viewer edits a file only
//! when its bytes survive the round trip through a textarea's string exactly:
//! UTF-8 (a BOM is kept), and one kind of line break, which the save writes
//! back. `TextEditBlockReason` (`"size" | "encoding" | "lineEndings" |
//! "access"`), `TextEditInfo` (`{ editable: true, sha256 }` or `{ editable:
//! false, reason }`), `MAX_TEXT_EDIT_REQUEST_BYTES = 4 * 1024 * 1024` (a save's
//! body: the edited text, at most this many bytes of JSON), `UTF8_BOM = ef bb
//! bf`, `sha256Hex(bytes)`, `hasUtf8Bom`, `hasUtf16Bom` (`ff fe` or `fe ff`),
//! `countLineBreaks(bytes)` (`crlf`, `lf`, `cr` — a `\r` followed by `\n` is
//! one CRLF and skips the `\n`), `textEditBlock(bytes)` — a UTF-16 BOM →
//! `"encoding"`; the body after a UTF-8 BOM must decode as fatal UTF-8 (else
//! `"encoding"`); a `cr > 0` or both `crlf > 0` and `lf > 0` → `"lineEndings"`
//! (a lone CR counts as mixed); else null; `textEditInfo(bytes)` — the block
//! reason as `{ editable: false, reason }`, else `{ editable: true, sha256:
//! sha256Hex(bytes) }`; `TextEditError(status, message)`; `encodeEditedText(text,
//! current)` — a `\r` in the text → `TextEditError(400, "Text must use LF line
//! breaks")`; a current file that no longer passes `textEditBlock` →
//! `TextEditError(409, "The file can no longer be edited here")`; the current
//! file decides the BOM and CRLF (`countLineBreaks(body).crlf > 0`), the text's
//! `\n` becomes `\r\n` for CRLF, the body is UTF-8, and a UTF-8 BOM is put back
//! when the current file had one.
//!
//! The port carries its own SHA-256 so the hashes are real.

pub const MODULE: &str = "lib/text-edit.ts";

/// A save's body: the edited text, at most this many bytes of JSON.
pub const MAX_TEXT_EDIT_REQUEST_BYTES: usize = 4 * 1024 * 1024;
/// The UTF-8 byte order mark.
pub const UTF8_BOM: [u8; 3] = [0xef, 0xbb, 0xbf];

/// Why the viewer offers no editing for a whole text file it shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextEditBlockReason {
    Size,
    Encoding,
    LineEndings,
    Access,
}

impl TextEditBlockReason {
    pub fn as_str(self) -> &'static str {
        match self {
            TextEditBlockReason::Size => "size",
            TextEditBlockReason::Encoding => "encoding",
            TextEditBlockReason::LineEndings => "lineEndings",
            TextEditBlockReason::Access => "access",
        }
    }
}

/// `TextEditInfo`: the viewer's answer about editing a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextEditInfo {
    Editable { sha256: String },
    Blocked { reason: TextEditBlockReason },
}

/// `TextEditError(status, message)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextEditError {
    pub status: u16,
    pub message: String,
}

impl TextEditError {
    pub fn new(status: u16, message: &str) -> Self {
        TextEditError {
            status,
            message: message.to_string(),
        }
    }
}

/// `sha256Hex(bytes)`: lowercase hex SHA-256.
pub fn sha256_hex(bytes: &[u8]) -> String {
    sha256(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// SHA-256 (FIPS 180-4) over `bytes`.
pub fn sha256(bytes: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut message = bytes.to_vec();
    let bit_length = (bytes.len() as u64).wrapping_mul(8);
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bit_length.to_be_bytes());
    for chunk in message.chunks_exact(64) {
        let mut w = [0u32; 64];
        for (index, word) in w.iter_mut().take(16).enumerate() {
            *word = u32::from_be_bytes([
                chunk[index * 4],
                chunk[index * 4 + 1],
                chunk[index * 4 + 2],
                chunk[index * 4 + 3],
            ]);
        }
        for index in 16..64 {
            let s0 = w[index - 15].rotate_right(7)
                ^ w[index - 15].rotate_right(18)
                ^ (w[index - 15] >> 3);
            let s1 = w[index - 2].rotate_right(17)
                ^ w[index - 2].rotate_right(19)
                ^ (w[index - 2] >> 10);
            w[index] = w[index - 16]
                .wrapping_add(s0)
                .wrapping_add(w[index - 7])
                .wrapping_add(s1);
        }
        let mut a = h[0];
        let mut b = h[1];
        let mut c = h[2];
        let mut d = h[3];
        let mut e = h[4];
        let mut f = h[5];
        let mut g = h[6];
        let mut hh = h[7];
        for index in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[index])
                .wrapping_add(w[index]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
    let mut out = [0u8; 32];
    for (index, word) in h.iter().enumerate() {
        out[index * 4..index * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

/// `hasUtf8Bom(bytes)`.
pub fn has_utf8_bom(bytes: &[u8]) -> bool {
    bytes.len() >= 3 && bytes[0] == UTF8_BOM[0] && bytes[1] == UTF8_BOM[1] && bytes[2] == UTF8_BOM[2]
}

/// `hasUtf16Bom(bytes)`: `ff fe` or `fe ff`.
pub fn has_utf16_bom(bytes: &[u8]) -> bool {
    bytes.len() >= 2
        && ((bytes[0] == 0xff && bytes[1] == 0xfe) || (bytes[0] == 0xfe && bytes[1] == 0xff))
}

/// The line-break counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LineBreaks {
    pub crlf: usize,
    pub lf: usize,
    pub cr: usize,
}

/// `countLineBreaks(bytes)`: a `\r` followed by `\n` is one CRLF and skips the
/// `\n`; another `\r` is a lone CR; a `\n` alone is LF.
pub fn count_line_breaks(bytes: &[u8]) -> LineBreaks {
    let mut counts = LineBreaks::default();
    let mut index = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        if byte == 0x0d {
            if bytes.get(index + 1) == Some(&0x0a) {
                counts.crlf += 1;
                index += 1;
            } else {
                counts.cr += 1;
            }
        } else if byte == 0x0a {
            counts.lf += 1;
        }
        index += 1;
    }
    counts
}

/// `textEditBlock(bytes)`: `"encoding"`, `"lineEndings"` or null when the
/// file round-trips through the editor.
pub fn text_edit_block(bytes: &[u8]) -> Option<TextEditBlockReason> {
    if has_utf16_bom(bytes) {
        return Some(TextEditBlockReason::Encoding);
    }
    let body = if has_utf8_bom(bytes) {
        &bytes[3..]
    } else {
        bytes
    };
    if std::str::from_utf8(body).is_err() {
        return Some(TextEditBlockReason::Encoding);
    }
    let breaks = count_line_breaks(body);
    if breaks.cr > 0 || (breaks.crlf > 0 && breaks.lf > 0) {
        return Some(TextEditBlockReason::LineEndings);
    }
    None
}

/// `textEditInfo(bytes)`: what a whole-file read tells the viewer about
/// editing it.
pub fn text_edit_info(bytes: &[u8]) -> TextEditInfo {
    match text_edit_block(bytes) {
        Some(reason) => TextEditInfo::Blocked { reason },
        None => TextEditInfo::Editable {
            sha256: sha256_hex(bytes),
        },
    }
}

/// `encodeEditedText(text, current)`: the bytes to write, with the current
/// file's BOM and line breaks.
pub fn encode_edited_text(text: &str, current: &[u8]) -> Result<Vec<u8>, TextEditError> {
    if text.contains('\r') {
        return Err(TextEditError::new(400, "Text must use LF line breaks"));
    }
    if text_edit_block(current).is_some() {
        return Err(TextEditError::new(
            409,
            "The file can no longer be edited here",
        ));
    }
    let body = if has_utf8_bom(current) {
        &current[3..]
    } else {
        current
    };
    let crlf = count_line_breaks(body).crlf > 0;
    let encoded = if crlf {
        text.replace('\n', "\r\n")
    } else {
        text.to_string()
    };
    let encoded = encoded.into_bytes();
    if has_utf8_bom(current) {
        let mut out = UTF8_BOM.to_vec();
        out.extend_from_slice(&encoded);
        Ok(out)
    } else {
        Ok(encoded)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_constants_match_source() {
        assert_eq!(MAX_TEXT_EDIT_REQUEST_BYTES, 4 * 1024 * 1024);
        assert_eq!(UTF8_BOM, [0xef, 0xbb, 0xbf]);
        assert_eq!(TextEditBlockReason::Size.as_str(), "size");
        assert_eq!(TextEditBlockReason::Encoding.as_str(), "encoding");
        assert_eq!(TextEditBlockReason::LineEndings.as_str(), "lineEndings");
        assert_eq!(TextEditBlockReason::Access.as_str(), "access");
    }

    #[test]
    fn the_sha256_matches_the_standard_vectors() {
        // SHA-256("") and SHA-256("abc"), the FIPS test vectors.
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn the_bom_checks_match_source() {
        assert!(has_utf8_bom(&[0xef, 0xbb, 0xbf, b'a']));
        assert!(!has_utf8_bom(&[0xef, 0xbb]));
        assert!(has_utf16_bom(&[0xff, 0xfe, 0, 0]));
        assert!(has_utf16_bom(&[0xfe, 0xff, 0, 0]));
        assert!(!has_utf16_bom(&[0xef, 0xbb, 0xbf]));
        assert!(!has_utf16_bom(&[0xff]));
    }

    #[test]
    fn the_line_break_counts_match_source() {
        let counts = count_line_breaks(b"a\r\nb\nc\rd\r\n");
        assert_eq!(counts, LineBreaks { crlf: 2, lf: 1, cr: 1 });
        // A CRLF is one break, not a CR and an LF.
        assert_eq!(
            count_line_breaks(b"\r\n"),
            LineBreaks { crlf: 1, lf: 0, cr: 0 }
        );
        assert_eq!(
            count_line_breaks(b"plain"),
            LineBreaks::default()
        );
    }

    #[test]
    fn the_block_reasons_match_source() {
        // A UTF-16 BOM is an encoding block.
        assert_eq!(
            text_edit_block(&[0xff, 0xfe, b'a', 0]),
            Some(TextEditBlockReason::Encoding)
        );
        // Invalid UTF-8 is an encoding block.
        assert_eq!(
            text_edit_block(&[b'a', 0xff]),
            Some(TextEditBlockReason::Encoding)
        );
        // Mixed LF and CRLF is a line-ending block.
        assert_eq!(
            text_edit_block(b"a\nb\r\nc"),
            Some(TextEditBlockReason::LineEndings)
        );
        // A lone CR counts as mixed.
        assert_eq!(
            text_edit_block(b"a\rb"),
            Some(TextEditBlockReason::LineEndings)
        );
        // All LF, all CRLF, or no breaks at all are fine.
        assert_eq!(text_edit_block(b"a\nb"), None);
        assert_eq!(text_edit_block(b"a\r\nb\r\n"), None);
        assert_eq!(text_edit_block(b"plain"), None);
        // A UTF-8 BOM is skipped before the checks.
        assert_eq!(
            text_edit_block(&[0xef, 0xbb, 0xbf, b'a', b'\n', b'b']),
            None
        );
        // Invalid UTF-8 after the BOM is still an encoding block.
        assert_eq!(
            text_edit_block(&[0xef, 0xbb, 0xbf, 0xff]),
            Some(TextEditBlockReason::Encoding)
        );
    }

    #[test]
    fn the_edit_info_matches_source() {
        assert_eq!(
            text_edit_info(b"hi"),
            TextEditInfo::Editable {
                sha256: sha256_hex(b"hi")
            }
        );
        assert_eq!(
            text_edit_info(b"a\r\nb\nc"),
            TextEditInfo::Blocked {
                reason: TextEditBlockReason::LineEndings
            }
        );
    }

    #[test]
    fn encoding_adds_crlf_and_keeps_the_bom() {
        // An LF file stays LF.
        let bytes = encode_edited_text("one\ntwo", b"old\nold").unwrap();
        assert_eq!(bytes, b"one\ntwo");
        // A CRLF file gets the text's lines as CRLF.
        let bytes = encode_edited_text("one\ntwo", b"old\r\nold").unwrap();
        assert_eq!(bytes, b"one\r\ntwo");
        // A BOM is kept.
        let current = [0xef, 0xbb, 0xbf, b'o', b'l', b'd'];
        let bytes = encode_edited_text("new", &current).unwrap();
        assert_eq!(bytes, [0xef, 0xbb, 0xbf, b'n', b'e', b'w']);
        // A BOM and CRLF together.
        let mut current = vec![0xef, 0xbb, 0xbf];
        current.extend_from_slice(b"old\r\nold");
        let bytes = encode_edited_text("a\nb", &current).unwrap();
        let mut expected = vec![0xef, 0xbb, 0xbf];
        expected.extend_from_slice(b"a\r\nb");
        assert_eq!(bytes, expected);
    }

    #[test]
    fn the_encode_refusals_match_source() {
        // A CR in the text is refused with 400.
        let error = encode_edited_text("a\rb", b"old").unwrap_err();
        assert_eq!(error.status, 400);
        assert_eq!(error.message, "Text must use LF line breaks");
        // A current file that cannot be edited is refused with 409.
        let error = encode_edited_text("new", b"a\r\nb\nc").unwrap_err();
        assert_eq!(error.status, 409);
        assert_eq!(error.message, "The file can no longer be edited here");
    }
}
