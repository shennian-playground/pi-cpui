//! Translated from pi-web lib/text-preview.ts, function by function:
//! `BINARY_SNIFF_BYTES = 8000` — Git's own test (`buffer_is_binary`): a NUL
//! byte among the first 8000 bytes (invalid UTF-8 alone stays text, so a
//! Latin-1 file still shows as before); `utf8SequenceLength(byte)` — `0xc0`
//! prefix → 2, `0xe0` → 3, `0xf0` → 4, else 1; `looksBinary(buffer, length)` —
//! a UTF-16 byte order mark (`ff fe` or `fe ff` in the first two bytes) answers
//! false (UTF-16 text is full of NULs; the mark keeps it the text view it
//! had), else a NUL in the first `min(length, 8000)` bytes; `readTextPreviewChunk` —
//! `length = min(TEXT_PREVIEW_MAX_BYTES + 1, fileSize - offset)`; the file's
//! first two bytes decide the encoding: `ff fe` → `utf-16le`, `fe ff` →
//! `utf-16be`, else UTF-8; an `offset === 0` chunk that looks binary answers
//! `{ content: "", nextOffset: 0, truncated: false, binary: true }` (only the
//! start of a file decides; Load more continues a file shown as text); `end =
//! min(bytesRead, TEXT_PREVIEW_MAX_BYTES)`; for UTF-16 with more file left,
//! `end -= end % 2` and a trailing high surrogate (`0xd800..=0xdbff` of the
//! last unit) drops 2 more units; for UTF-8 with more file left, back up to
//! the start of a trailing sequence (`(buffer[sequenceStart] & 0xc0) === 0x80`
//! while `sequenceStart > end - 3`) and cut there when the sequence length is
//! longer than what is left; `nextOffset = offset + end`; `truncated =
//! nextOffset < fileSize`; `edit` only on a first chunk: truncated →
//! `{ editable: false, reason: "size" }`, else `textEditInfo(buffer[0..end])`;
//! the content decodes UTF-16 (skipping the mark when `offset === 0`) or UTF-8.
//!
//! TODO(untranslated): `fs.openSync`/`readSync`/`closeSync` and `TextDecoder`
//! — the filesystem and the decoder; the byte decisions are implemented here
//! over a `&[u8]` buffer, and the UTF-16LE/BE and UTF-8 decoding is done in
//! the port with the same mark rules.

pub const MODULE: &str = "lib/text-preview.ts";

/// `TEXT_PREVIEW_MAX_BYTES` (lib/file-types.ts): the bytes one preview chunk
/// carries.
pub const TEXT_PREVIEW_MAX_BYTES: usize = 256 * 1024;
/// Git's binary sniff window: the first 8000 bytes.
pub const BINARY_SNIFF_BYTES: usize = 8000;
/// The byte order marks the reader recognises.
pub const UTF16LE_BOM: [u8; 2] = [0xff, 0xfe];
pub const UTF16BE_BOM: [u8; 2] = [0xfe, 0xff];
/// The edit refusal reason for a truncated first chunk.
pub const EDIT_REASON_SIZE: &str = "size";

/// `TextEditInfo` (lib/text-edit.ts): whether the viewer may edit the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextEditInfo {
    pub editable: bool,
    pub reason: Option<String>,
}

/// One preview chunk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextPreviewChunk {
    pub content: String,
    pub next_offset: u64,
    pub truncated: bool,
    /// No text preview: the viewer offers the download instead of decoded
    /// bytes.
    pub binary: bool,
    /// Only on a first chunk shown as text: whether the viewer may edit the
    /// file (ADR 0009), which needs it whole.
    pub edit: Option<TextEditInfo>,
}

/// `utf8SequenceLength(byte)`.
pub fn utf8_sequence_length(byte: u8) -> usize {
    if byte & 0xe0 == 0xc0 {
        2
    } else if byte & 0xf0 == 0xe0 {
        3
    } else if byte & 0xf8 == 0xf0 {
        4
    } else {
        1
    }
}

/// The encoding a byte order mark selects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextEncoding {
    Utf8,
    Utf16Le,
    Utf16Be,
}

/// The encoding `header` (the file's first two bytes) selects.
pub fn encoding_from_header(header: &[u8]) -> TextEncoding {
    if header.len() >= 2 && header[0..2] == UTF16LE_BOM {
        TextEncoding::Utf16Le
    } else if header.len() >= 2 && header[0..2] == UTF16BE_BOM {
        TextEncoding::Utf16Be
    } else {
        TextEncoding::Utf8
    }
}

/// `looksBinary(buffer, length)`: a UTF-16 byte order mark answers false, else
/// a NUL byte among the first `min(length, 8000)` bytes.
pub fn looks_binary(buffer: &[u8], length: usize) -> bool {
    if length >= 2
        && ((buffer[0] == UTF16LE_BOM[0] && buffer[1] == UTF16LE_BOM[1])
            || (buffer[0] == UTF16BE_BOM[0] && buffer[1] == UTF16BE_BOM[1]))
    {
        return false;
    }
    let sniff = length.min(BINARY_SNIFF_BYTES).min(buffer.len());
    buffer[..sniff].contains(&0)
}

/// The end offset for a UTF-16 chunk with more file left: round down to a
/// whole unit, and drop a trailing high surrogate's unit.
pub fn trim_utf16_end(buffer: &[u8], end: usize, encoding: TextEncoding) -> usize {
    let mut end = end - end % 2;
    if end < 2 {
        return end;
    }
    let last = match encoding {
        TextEncoding::Utf16Le => u16::from_le_bytes([buffer[end - 2], buffer[end - 1]]),
        TextEncoding::Utf16Be => u16::from_be_bytes([buffer[end - 2], buffer[end - 1]]),
        TextEncoding::Utf8 => 0,
    };
    if (0xd800..=0xdbff).contains(&last) {
        end -= 2;
    }
    end
}

/// The end offset for a UTF-8 chunk with more file left: back up over
/// continuation bytes within three bytes, then cut at the sequence start when
/// the sequence would be longer than what is left.
pub fn trim_utf8_end(buffer: &[u8], end: usize) -> usize {
    let mut sequence_start = end;
    while sequence_start > end.saturating_sub(3)
        && sequence_start > 0
        && sequence_start < buffer.len()
        && (buffer[sequence_start] & 0xc0) == 0x80
    {
        sequence_start -= 1;
    }
    if sequence_start >= buffer.len() {
        return end;
    }
    if utf8_sequence_length(buffer[sequence_start]) > end - sequence_start {
        sequence_start
    } else {
        end
    }
}

/// Decode the chunk's bytes: UTF-16 (skipping the mark when `offset === 0`)
/// or UTF-8.
pub fn decode_chunk(buffer: &[u8], end: usize, encoding: TextEncoding, offset: u64) -> String {
    let start = if offset == 0 { 2 } else { 0 };
    if end <= start {
        return String::new();
    }
    match encoding {
        TextEncoding::Utf16Le => {
            let units: Vec<u16> = buffer[start..end]
                .chunks_exact(2)
                .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
                .collect();
            String::from_utf16_lossy(&units)
        }
        TextEncoding::Utf16Be => {
            let units: Vec<u16> = buffer[start..end]
                .chunks_exact(2)
                .map(|pair| u16::from_be_bytes([pair[0], pair[1]]))
                .collect();
            String::from_utf16_lossy(&units)
        }
        TextEncoding::Utf8 => String::from_utf8_lossy(&buffer[start..end]).to_string(),
    }
}

/// The decisions `readTextPreviewChunk` makes, given the file's bytes
/// (`buffer` holds the requested slice, and `header` the first two bytes) and
/// the `textEditInfo` callback for a whole non-truncated file.
pub fn read_text_preview_chunk(
    file_size: u64,
    offset: u64,
    buffer: &[u8],
    header: &[u8],
    text_edit_info: impl Fn(&[u8]) -> TextEditInfo,
) -> TextPreviewChunk {
    let bytes_read = buffer.len();
    // Only the start of a file decides; Load more continues a file shown as
    // text.
    if offset == 0 && looks_binary(buffer, bytes_read) {
        return TextPreviewChunk {
            content: String::new(),
            next_offset: 0,
            truncated: false,
            binary: true,
            edit: None,
        };
    }
    let encoding = encoding_from_header(header);
    let mut end = bytes_read.min(TEXT_PREVIEW_MAX_BYTES);
    let utf16 = matches!(encoding, TextEncoding::Utf16Le | TextEncoding::Utf16Be);
    if utf16 && (offset + end as u64) < file_size {
        end = trim_utf16_end(buffer, end, encoding);
    } else if !utf16 && (offset + end as u64) < file_size {
        end = trim_utf8_end(buffer, end);
    }
    let next_offset = offset + end as u64;
    let truncated = next_offset < file_size;
    let edit = if offset != 0 {
        None
    } else if truncated {
        Some(TextEditInfo {
            editable: false,
            reason: Some(EDIT_REASON_SIZE.to_string()),
        })
    } else {
        Some(text_edit_info(&buffer[..end]))
    };
    TextPreviewChunk {
        content: decode_chunk(buffer, end, encoding, offset),
        next_offset,
        truncated,
        binary: false,
        edit,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn always_editable() -> TextEditInfo {
        TextEditInfo {
            editable: true,
            reason: None,
        }
    }

    #[test]
    fn the_constants_match_source() {
        assert_eq!(BINARY_SNIFF_BYTES, 8000);
        assert_eq!(UTF16LE_BOM, [0xff, 0xfe]);
        assert_eq!(UTF16BE_BOM, [0xfe, 0xff]);
        assert_eq!(EDIT_REASON_SIZE, "size");
    }

    #[test]
    fn the_utf8_sequence_lengths_match_source() {
        assert_eq!(utf8_sequence_length(0xc0), 2);
        assert_eq!(utf8_sequence_length(0xdf), 2);
        assert_eq!(utf8_sequence_length(0xe0), 3);
        assert_eq!(utf8_sequence_length(0xef), 3);
        assert_eq!(utf8_sequence_length(0xf0), 4);
        assert_eq!(utf8_sequence_length(0xf7), 4);
        assert_eq!(utf8_sequence_length(0x41), 1);
        assert_eq!(utf8_sequence_length(0x80), 1);
    }

    #[test]
    fn the_binary_sniff_matches_source() {
        // A NUL among the first bytes is binary.
        assert!(looks_binary(b"abc\0def", 7));
        // Plain text is not.
        assert!(!looks_binary(b"hello", 5));
        // A NUL after the 8000-byte window is not sniffed.
        let mut late = vec![b'a'; 9000];
        late[8500] = 0;
        assert!(!looks_binary(&late, late.len()));
        // A NUL inside the window is.
        let mut early = vec![b'a'; 9000];
        early[7999] = 0;
        assert!(looks_binary(&early, early.len()));
        // A UTF-16 mark keeps text even with NULs.
        let mut utf16 = vec![0xff, 0xfe, b'a', 0x00];
        assert!(!looks_binary(&utf16, utf16.len()));
        utf16[0] = 0xfe;
        utf16[1] = 0xff;
        assert!(!looks_binary(&utf16, utf16.len()));
    }

    #[test]
    fn a_binary_first_chunk_answers_the_binary_shape() {
        let chunk = read_text_preview_chunk(10, 0, b"ab\0cd", b"ab", |_| always_editable());
        assert_eq!(chunk.content, "");
        assert_eq!(chunk.next_offset, 0);
        assert!(!chunk.truncated);
        assert!(chunk.binary);
        assert_eq!(chunk.edit, None);
    }

    #[test]
    fn a_whole_small_file_is_one_chunk_with_an_edit_info() {
        let body = "hello";
        let chunk = read_text_preview_chunk(5, 0, body.as_bytes(), b"he", |bytes| {
            assert_eq!(bytes, b"hello");
            always_editable()
        });
        assert_eq!(chunk.content, "hello");
        assert_eq!(chunk.next_offset, 5);
        assert!(!chunk.truncated);
        assert!(!chunk.binary);
        assert_eq!(chunk.edit, Some(always_editable()));
    }

    #[test]
    fn a_truncated_file_refuses_editing_for_size() {
        let size = (TEXT_PREVIEW_MAX_BYTES + 10) as u64;
        let buffer = vec![b'a'; TEXT_PREVIEW_MAX_BYTES + 1];
        let chunk = read_text_preview_chunk(size, 0, &buffer, b"aa", |_| {
            panic!("textEditInfo is not called for a truncated chunk")
        });
        assert!(chunk.truncated);
        assert_eq!(chunk.next_offset as usize, TEXT_PREVIEW_MAX_BYTES);
        assert_eq!(
            chunk.edit,
            Some(TextEditInfo {
                editable: false,
                reason: Some("size".to_string())
            })
        );
    }

    #[test]
    fn a_later_chunk_has_no_edit_info() {
        let body = "world";
        let chunk = read_text_preview_chunk(10, 5, body.as_bytes(), b"he", |_| {
            panic!("no edit info after the first chunk")
        });
        assert_eq!(chunk.edit, None);
        assert_eq!(chunk.next_offset, 10);
        assert!(!chunk.truncated);
    }

    #[test]
    fn the_utf8_end_never_splits_a_sequence() {
        // "é" is 0xC3 0xA9; the buffer cuts after 0xC3 (end = 3, one byte left
        // in the file so the trim runs).
        let buffer = [b'a', b'b', 0xc3];
        let end = trim_utf8_end(&buffer, 3);
        // The sequence starts at 2 and needs 2 bytes but only 1 is left.
        assert_eq!(end, 2);
        // A complete sequence stays.
        let buffer = [b'a', 0xc3, 0xa9];
        assert_eq!(trim_utf8_end(&buffer, 3), 3);
        // A four-byte emoji cut after three bytes backs up to its start.
        let buffer = [b'x', 0xf0, 0x9f, 0x98];
        assert_eq!(trim_utf8_end(&buffer, 4), 1);
    }

    #[test]
    fn the_utf16_end_rounds_and_drops_a_high_surrogate() {
        // A high surrogate D83D in LE at the cut.
        let buffer = [0xff, 0xfe, 0x3d, 0xd8];
        assert_eq!(trim_utf16_end(&buffer, 4, TextEncoding::Utf16Le), 2);
        // A plain character stays.
        let buffer = [0xff, 0xfe, b'a', 0x00];
        assert_eq!(trim_utf16_end(&buffer, 4, TextEncoding::Utf16Le), 4);
        // An odd end rounds down to the whole unit.
        let buffer = [0xff, 0xfe, b'a', 0x00, b'b'];
        assert_eq!(trim_utf16_end(&buffer, 5, TextEncoding::Utf16Le), 4);
        // Big-endian reads the unit the other way.
        let buffer = [0xfe, 0xff, 0xd8, 0x3d];
        assert_eq!(trim_utf16_end(&buffer, 4, TextEncoding::Utf16Be), 2);
    }

    #[test]
    fn utf16_text_decodes_skipping_the_mark() {
        // "hi" in UTF-16LE with a mark.
        let mut buffer = vec![0xff, 0xfe];
        for unit in "hi".encode_utf16() {
            buffer.extend_from_slice(&unit.to_le_bytes());
        }
        let chunk = read_text_preview_chunk(
            buffer.len() as u64,
            0,
            &buffer,
            &buffer[..2],
            |_| always_editable(),
        );
        assert_eq!(chunk.content, "hi");
        assert!(!chunk.binary);
    }
}
