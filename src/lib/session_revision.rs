//! Translated from pi-web lib/session-revision.ts, function by function.
//!
//! Opaque freshness revision for a session read, used by the client-side session
//! view cache to decide whether a cached window is still current.
//!
//! The revision mixes a disk fingerprint of the session file (size + mtime +
//! ctime), the identity of the read source (a live runtime wrapper vs a disk
//! open), and the entry count, newest entry id and active leaf of the read
//! snapshot. It is a validity token, NOT a permission check and NOT a content
//! hash: the JSONL body is never read here, and a `null`/mismatched revision
//! simply tells the client to fall back to a fresh server window.
//!
//! `createHash("sha1")` and `digest("base64url")` are implemented here (SHA-1 and
//! base64url below), so the token is byte-for-byte the source's.

/// `interface SessionRevisionParts`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SessionRevisionParts {
    pub file_path: String,
    /// Identity of the read source, e.g. "runtime:<sessionId>" or "disk".
    pub source_id: String,
    pub entry_count: u64,
    pub latest_entry_id: Option<String>,
    pub leaf_id: Option<String>,
}

/// What `statSync(filePath)` answered: `${size}:${mtimeMs}:${ctimeMs}`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FileFingerprint {
    /// `{ size, mtimeMs, ctimeMs }`, in milliseconds since the epoch.
    Present {
        size: u64,
        mtime_ms: f64,
        ctime_ms: f64,
    },
    /// The `statSync()` threw.
    Missing,
}

/// `fileFingerprint()`: the fingerprint as text, `"missing"` when it could not be
/// read.
// TODO(untranslated): fileFingerprint — `statSync()` supplies size, mtime and
// ctime. Rust's `std::fs::Metadata` has no ctime, so the host reads the three
// numbers and passes a `FileFingerprint`.
pub fn file_fingerprint(fingerprint: FileFingerprint) -> String {
    match fingerprint {
        FileFingerprint::Missing => "missing".to_string(),
        FileFingerprint::Present {
            size,
            mtime_ms,
            ctime_ms,
        } => format!(
            "{}:{}:{}",
            size,
            format_js_number(mtime_ms),
            format_js_number(ctime_ms)
        ),
    }
}

/// `JSON.stringify()`'s number text for a millisecond timestamp: an integer
/// prints without a fraction (`Number.prototype.toString`).
fn format_js_number(value: f64) -> String {
    if !value.is_finite() {
        return "null".to_string();
    }
    if value.fract() == 0.0 && value.abs() < 1e21 {
        return format!("{}", value as i64);
    }
    format!("{}", value)
}

/// `JSON.stringify({ fp, source, entries, latest, leaf })`, keys in that order.
pub fn revision_json(parts: &SessionRevisionParts, fingerprint: FileFingerprint) -> String {
    let latest = match &parts.latest_entry_id {
        Some(id) => format!("\"{}\"", json_escape(id)),
        None => "null".to_string(),
    };
    let leaf = match &parts.leaf_id {
        Some(id) => format!("\"{}\"", json_escape(id)),
        None => "null".to_string(),
    };
    format!(
        "{{\"fp\":\"{}\",\"source\":\"{}\",\"entries\":{},\"latest\":{},\"leaf\":{}}}",
        json_escape(&file_fingerprint(fingerprint)),
        json_escape(&parts.source_id),
        parts.entry_count,
        latest,
        leaf
    )
}

/// `JSON.stringify()`'s string escaping for the characters these values can hold.
pub fn json_escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            ch if (ch as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", ch as u32)),
            ch => out.push(ch),
        }
    }
    out
}

/// `computeSessionRevision()`: `createHash("sha1").update(json).digest("base64url").slice(0, 22)`.
///
/// The source's `try { … } catch { return null }` guards the hashing; nothing here
/// can throw, so this always returns a token — a snapshot that cannot be
/// fingerprinted carries `FileFingerprint::Missing` instead.
pub fn compute_session_revision(
    parts: &SessionRevisionParts,
    fingerprint: FileFingerprint,
) -> String {
    let json = revision_json(parts, fingerprint);
    let digest = sha1(json.as_bytes());
    base64url(&digest).chars().take(22).collect()
}

/// SHA-1 (FIPS 180-1), as `createHash("sha1")` computes it.
pub fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h: [u32; 5] = [0x6745_2301, 0xEFCD_AB89, 0x98BA_DCFE, 0x1032_5476, 0xC3D2_E1F0];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut message = data.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in message.chunks(64) {
        let mut w = [0u32; 80];
        for index in 0..16 {
            w[index] = u32::from_be_bytes([
                chunk[index * 4],
                chunk[index * 4 + 1],
                chunk[index * 4 + 2],
                chunk[index * 4 + 3],
            ]);
        }
        for index in 16..80 {
            w[index] = (w[index - 3] ^ w[index - 8] ^ w[index - 14] ^ w[index - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for (index, word) in w.iter().enumerate() {
            let (f, k) = match index {
                0..=19 => ((b & c) | ((!b) & d), 0x5A82_7999u32),
                20..=39 => (b ^ c ^ d, 0x6ED9_EBA1u32),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1B_BCDCu32),
                _ => (b ^ c ^ d, 0xCA62_C1D6u32),
            };
            let temp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(*word);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }

    let mut out = [0u8; 20];
    for (index, word) in h.iter().enumerate() {
        out[index * 4..index * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

/// `digest("base64url")`: the URL-safe alphabet, no padding.
pub fn base64url(data: &[u8]) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(ALPHABET[(triple >> 18) as usize & 0x3f] as char);
        out.push(ALPHABET[(triple >> 12) as usize & 0x3f] as char);
        if chunk.len() > 1 {
            out.push(ALPHABET[(triple >> 6) as usize & 0x3f] as char);
        }
        if chunk.len() > 2 {
            out.push(ALPHABET[triple as usize & 0x3f] as char);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) const PRESENT: FileFingerprint = FileFingerprint::Present {
        size: 12,
        mtime_ms: 1_700_000_000_000.0,
        ctime_ms: 1_700_000_000_000.0,
    };

    pub(super) fn parts() -> SessionRevisionParts {
        SessionRevisionParts {
            file_path: "/tmp/s.jsonl".into(),
            source_id: "runtime:x".into(),
            entry_count: 3,
            latest_entry_id: Some("e3".into()),
            leaf_id: None,
        }
    }

    #[test]
    fn sha1_matches_the_reference_vectors() {
        let hex: String = sha1(b"abc").iter().map(|byte| format!("{:02x}", byte)).collect();
        assert_eq!(hex, "a9993e364706816aba3e25717850c26c9cd0d89d");
        let hex: String = sha1(b"").iter().map(|byte| format!("{:02x}", byte)).collect();
        assert_eq!(hex, "da39a3ee5e6b4b0d3255bfef95601890afd80709");
        let hex: String = sha1(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq")
            .iter()
            .map(|byte| format!("{:02x}", byte))
            .collect();
        assert_eq!(hex, "84983e441c3bd26ebaae4aa1f95129e5e54670f1");
    }

    #[test]
    fn base64url_matches_the_source_digest() {
        assert_eq!(
            base64url(&sha1(b"abc")),
            "qZk-NkcGgWq6PiVxeFDCbJzQ2J0"
        );
        assert_eq!(base64url(b"a"), "YQ");
        assert_eq!(base64url(b"ab"), "YWI");
        assert_eq!(base64url(b"abc"), "YWJj");
        assert_eq!(base64url(b"\xfb\xff"), "-_8");
    }

    #[test]
    fn the_revision_json_is_keyed_like_json_stringify() {
        assert_eq!(
            revision_json(&parts(), PRESENT),
            "{\"fp\":\"12:1700000000000:1700000000000\",\"source\":\"runtime:x\",\"entries\":3,\"latest\":\"e3\",\"leaf\":null}"
        );
        assert_eq!(file_fingerprint(FileFingerprint::Missing), "missing");
        assert_eq!(
            revision_json(&parts(), FileFingerprint::Missing),
            "{\"fp\":\"missing\",\"source\":\"runtime:x\",\"entries\":3,\"latest\":\"e3\",\"leaf\":null}"
        );
    }

    #[test]
    fn the_revision_is_the_first_22_chars_of_the_digest() {
        let revision = compute_session_revision(&parts(), PRESENT);
        assert_eq!(revision.len(), 22);
        assert_eq!(
            revision,
            base64url(&sha1(revision_json(&parts(), PRESENT).as_bytes()))
                .chars()
                .take(22)
                .collect::<String>()
        );
    }

    #[test]
    fn the_revision_changes_with_the_snapshot() {
        let base = compute_session_revision(&parts(), PRESENT);
        let mut newer = parts();
        newer.entry_count = 4;
        assert_ne!(compute_session_revision(&newer, PRESENT), base);
        let mut leaf = parts();
        leaf.leaf_id = Some("e3".into());
        assert_ne!(compute_session_revision(&leaf, PRESENT), base);
        assert_ne!(
            compute_session_revision(
                &parts(),
                FileFingerprint::Present {
                    size: 13,
                    mtime_ms: 1_700_000_000_000.0,
                    ctime_ms: 1_700_000_000_000.0
                }
            ),
            base
        );
        // The same snapshot always yields the same token.
        assert_eq!(compute_session_revision(&parts(), PRESENT), base);
    }

    #[test]
    fn json_escapes_the_values_it_carries() {
        assert_eq!(json_escape("a\"b\\c\nd"), "a\\\"b\\\\c\\nd");
        assert_eq!(json_escape("\u{1}"), "\\u0001");
    }
}

#[cfg(test)]
mod session_revision_depth_tests {
    use super::*;
    use super::tests::*;

    #[test]
    fn the_fingerprint_is_size_colon_mtime_colon_ctime() {
        // `${stats.size}:${stats.mtimeMs}:${stats.ctimeMs}`.
        assert_eq!(
            file_fingerprint(FileFingerprint::Present {
                size: 0,
                mtime_ms: 0.0,
                ctime_ms: 1_700_000_000_000.5,
            }),
            "0:0:1700000000000.5"
        );
        assert_eq!(
            file_fingerprint(FileFingerprint::Present {
                size: u64::MAX,
                mtime_ms: 1_700_000_000_001.0,
                ctime_ms: 1_700_000_000_002.0,
            }),
            format!("{}:1700000000001:1700000000002", u64::MAX)
        );
    }

    #[test]
    fn a_null_latest_or_leaf_is_json_null_and_escaped_strings_stay_quoted() {
        let mut parts = parts();
        parts.latest_entry_id = None;
        parts.leaf_id = Some("a\"b".into());
        assert_eq!(
            revision_json(&parts, PRESENT),
            "{\"fp\":\"12:1700000000000:1700000000000\",\"source\":\"runtime:x\",\"entries\":3,\"latest\":null,\"leaf\":\"a\\\"b\"}"
        );
    }

    #[test]
    fn a_one_char_source_still_hashes_and_slices_to_twenty_two() {
        let mut parts = parts();
        parts.source_id = String::new();
        parts.entry_count = 0;
        parts.latest_entry_id = None;
        let revision = compute_session_revision(&parts, FileFingerprint::Missing);
        assert_eq!(revision.len(), 22);
        assert!(revision
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_'));
    }

    #[test]
    fn sha1_of_the_million_a_vector_is_known() {
        // FIPS 180-1's long vector, exercising multiple 64-byte blocks.
        let data = vec![b'a'; 1_000_000];
        let hex: String = sha1(&data).iter().map(|byte| format!("{:02x}", byte)).collect();
        assert_eq!(hex, "34aa973cd4c4daa4f61eeb2bdbad27316534016f");
    }
}
