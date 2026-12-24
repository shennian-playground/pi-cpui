//! Translated from pi-web lib/web-auth.ts, function by function:
//! `PI_WEB_AUTH_USERNAME = "pi"`, `PI_WEB_SESSION_COOKIE = "pi_web_session"`,
//! `PI_WEB_SESSION_MAX_AGE = 60 * 60 * 24 * 30` (30 days);
//! `hashSecret(value)` = SHA-256 of the UTF-8 text; `secretsEqual(actual,
//! expected)` compares the two hashes in constant time (so a wrong password
//! leaks nothing through timing); `isWebPasswordEnabled(password)` — a string
//! with `length > 0` (default `process.env.PI_WEB_PASSWORD`);
//! `isValidWebPassword(supplied, password)` — enabled and equal;
//! `isValidBasicAuthorization(authorization, password)` — disabled or empty →
//! false; `/^Basic\s+(\S+)$/i`; the base64 must re-encode to exactly the
//! matched text, then decode as fatal UTF-8; the credentials need a `:`
//! separator; the username must equal `PI_WEB_AUTH_USERNAME` and the password
//! must pass `isValidWebPassword`; `sessionSignature(payload, password)` =
//! HMAC-SHA256 (key: the password) of `pi-web-session:${payload}`, hex;
//! `createWebSessionToken(password, now, nonce)` — payload
//! `v1.${floor(now / 1000) + MAX_AGE}.${nonce}` and
//! `${payload}.${signature}`; `isValidWebSessionToken(token, password, now)` —
//! no token or no password → false; the token must match
//! `^(v1\.(\d+)\.[a-f0-9]{32})\.([a-f0-9]{64})$`; the expiry must be a safe
//! integer and greater than `floor(now / 1000)`; and the signature must equal
//! `sessionSignature(payload, password)`.
//!
//! The port carries its own SHA-256 and HMAC-SHA256 so the tokens are real.

pub const MODULE: &str = "lib/web-auth.ts";

/// The one user name Basic auth accepts.
pub const PI_WEB_AUTH_USERNAME: &str = "pi";
/// The session cookie's name.
pub const PI_WEB_SESSION_COOKIE: &str = "pi_web_session";
/// The session's lifetime: 30 days in seconds.
pub const PI_WEB_SESSION_MAX_AGE: i64 = 60 * 60 * 24 * 30;
/// The HMAC message prefix the signature covers.
pub const SESSION_SIGNATURE_PREFIX: &str = "pi-web-session:";
/// The token's version prefix.
pub const SESSION_TOKEN_VERSION: &str = "v1";
/// `Number.MAX_SAFE_INTEGER`: the largest expiry considered a safe integer.
pub const MAX_SAFE_INTEGER: f64 = 9007199254740991.0;

fn sha256(bytes: &[u8]) -> [u8; 32] {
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
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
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

fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// `hashSecret(value)`: SHA-256 of the text.
pub fn hash_secret(value: &str) -> [u8; 32] {
    sha256(value.as_bytes())
}

/// `timingSafeEqual`: a constant-time byte comparison.
fn timing_safe_equal(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut diff: u8 = 0;
    for (a, b) in left.iter().zip(right.iter()) {
        diff |= a ^ b;
    }
    diff == 0
}

/// `secretsEqual(actual, expected)`: the two secrets' hashes compared in
/// constant time.
pub fn secrets_equal(actual: &str, expected: &str) -> bool {
    timing_safe_equal(&hash_secret(actual), &hash_secret(expected))
}

/// `isWebPasswordEnabled(password)`: a non-empty string.
pub fn is_web_password_enabled(password: Option<&str>) -> bool {
    password.map(|password| !password.is_empty()).unwrap_or(false)
}

/// `isValidWebPassword(supplied, password)`.
pub fn is_valid_web_password(supplied: &str, password: Option<&str>) -> bool {
    match password {
        Some(password) if is_web_password_enabled(Some(password)) => {
            secrets_equal(supplied, password)
        }
        _ => false,
    }
}

/// `Buffer.from(text, "base64")` strictness: decodes when the text is valid
/// standard base64 and re-encodes to exactly the same text.
pub fn decode_base64_exact(text: &str) -> Option<Vec<u8>> {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let bytes = text.as_bytes();
    if bytes.len() % 4 != 0 {
        return None;
    }
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len() / 4 * 3);
    for chunk in bytes.chunks(4) {
        let mut values = [0u8; 4];
        for (index, byte) in chunk.iter().enumerate() {
            if *byte == b'=' && index >= 2 {
                values[index] = 0;
                continue;
            }
            let value = ALPHABET.iter().position(|candidate| candidate == byte)?;
            values[index] = value as u8;
        }
        let padding = chunk.iter().filter(|byte| **byte == b'=').count();
        if padding > 2 {
            return None;
        }
        out.push((values[0] << 2) | (values[1] >> 4));
        if padding < 2 {
            out.push((values[1] << 4) | (values[2] >> 2));
        }
        if padding < 1 {
            out.push((values[2] << 6) | values[3]);
        }
    }
    // `decoded.toString("base64") !== match[1]` refuses non-canonical padding.
    if encode_base64(&out) != text {
        return None;
    }
    Some(out)
}

fn encode_base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(ALPHABET[((triple >> 18) & 0x3f) as usize] as char);
        out.push(ALPHABET[((triple >> 12) & 0x3f) as usize] as char);
        if chunk.len() > 1 {
            out.push(ALPHABET[((triple >> 6) & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(ALPHABET[(triple & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

/// `/^Basic\s+(\S+)$/i`: the credentials token of an Authorization header.
pub fn basic_credentials_token(authorization: &str) -> Option<&str> {
    let (scheme, rest) = authorization.split_once(char::is_whitespace)?;
    if !scheme.eq_ignore_ascii_case("Basic") {
        return None;
    }
    let token = rest.trim_start();
    if token.is_empty() || token.chars().any(|ch| ch.is_whitespace()) {
        return None;
    }
    Some(token)
}

/// `isValidBasicAuthorization(authorization, password)`.
pub fn is_valid_basic_authorization(
    authorization: Option<&str>,
    password: Option<&str>,
) -> bool {
    if !is_web_password_enabled(password) {
        return false;
    }
    let Some(authorization) = authorization else {
        return false;
    };
    let Some(token) = basic_credentials_token(authorization) else {
        return false;
    };
    let Some(decoded) = decode_base64_exact(token) else {
        return false;
    };
    let Ok(credentials) = String::from_utf8(decoded) else {
        return false;
    };
    let Some((username, supplied_password)) = credentials.split_once(':') else {
        return false;
    };
    let username_matches = secrets_equal(username, PI_WEB_AUTH_USERNAME);
    let password_matches = is_valid_web_password(supplied_password, password);
    username_matches && password_matches
}

/// HMAC-SHA256 (RFC 2104).
fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; 32] {
    let mut block = [0u8; 64];
    if key.len() > 64 {
        let hashed = sha256(key);
        block[..32].copy_from_slice(&hashed);
    } else {
        block[..key.len()].copy_from_slice(key);
    }
    let mut inner = Vec::with_capacity(64 + message.len());
    let mut outer = Vec::with_capacity(64 + 32);
    for byte in block {
        inner.push(byte ^ 0x36);
        outer.push(byte ^ 0x5c);
    }
    inner.extend_from_slice(message);
    let inner_hash = sha256(&inner);
    outer.extend_from_slice(&inner_hash);
    sha256(&outer)
}

/// `sessionSignature(payload, password)`: HMAC-SHA256 of
/// `pi-web-session:${payload}` keyed by the password, hex.
pub fn session_signature(payload: &str, password: &str) -> String {
    let message = format!("{SESSION_SIGNATURE_PREFIX}{payload}");
    to_hex(&hmac_sha256(password.as_bytes(), message.as_bytes()))
}

/// `createWebSessionToken(password, now, nonce)`: `v1.<expiry>.<nonce>.<sig>`.
pub fn create_web_session_token(password: &str, now_ms: i64, nonce: &str) -> String {
    let expires_at = now_ms.div_euclid(1000) + PI_WEB_SESSION_MAX_AGE;
    let payload = format!("{SESSION_TOKEN_VERSION}.{expires_at}.{nonce}");
    let signature = session_signature(&payload, password);
    format!("{payload}.{signature}")
}

fn is_lower_hex(text: &str, length: usize) -> bool {
    text.len() == length
        && text
            .chars()
            .all(|ch| ch.is_ascii_digit() || ('a'..='f').contains(&ch))
}

/// `isValidWebSessionToken(token, password, now)`: a well-formed, unexpired
/// token with the right signature.
pub fn is_valid_web_session_token(
    token: Option<&str>,
    password: Option<&str>,
    now_ms: i64,
) -> bool {
    let Some(token) = token else {
        return false;
    };
    if token.is_empty() || !is_web_password_enabled(password) {
        return false;
    }
    let Some(password) = password else {
        return false;
    };
    // `^(v1\.(\d+)\.[a-f0-9]{32})\.([a-f0-9]{64})$`
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 4 || parts[0] != SESSION_TOKEN_VERSION {
        return false;
    }
    if parts[1].is_empty() || !parts[1].chars().all(|ch| ch.is_ascii_digit()) {
        return false;
    }
    if !is_lower_hex(parts[2], 32) || !is_lower_hex(parts[3], 64) {
        return false;
    }
    let Ok(expires_at) = parts[1].parse::<f64>() else {
        return false;
    };
    // A safe integer, and later than now.
    if !expires_at.is_finite()
        || expires_at.fract() != 0.0
        || expires_at.abs() > MAX_SAFE_INTEGER
        || expires_at <= now_ms.div_euclid(1000) as f64
    {
        return false;
    }
    let payload = format!("{}.{}.{}", parts[0], parts[1], parts[2]);
    secrets_equal(parts[3], &session_signature(&payload, password))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_constants_match_source() {
        assert_eq!(PI_WEB_AUTH_USERNAME, "pi");
        assert_eq!(PI_WEB_SESSION_COOKIE, "pi_web_session");
        assert_eq!(PI_WEB_SESSION_MAX_AGE, 2_592_000);
        assert_eq!(SESSION_SIGNATURE_PREFIX, "pi-web-session:");
        assert_eq!(SESSION_TOKEN_VERSION, "v1");
    }

    #[test]
    fn the_secret_hash_is_sha256() {
        assert_eq!(
            to_hex(&hash_secret("abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert!(secrets_equal("same", "same"));
        assert!(!secrets_equal("a", "b"));
    }

    #[test]
    fn the_password_checks_match_source() {
        assert!(!is_web_password_enabled(None));
        assert!(!is_web_password_enabled(Some("")));
        assert!(is_web_password_enabled(Some("secret")));
        assert!(is_valid_web_password("secret", Some("secret")));
        assert!(!is_valid_web_password("wrong", Some("secret")));
        // A disabled password never validates.
        assert!(!is_valid_web_password("", Some("")));
        assert!(!is_valid_web_password("secret", None));
    }

    #[test]
    fn the_base64_decoder_matches_buffer_semantics() {
        assert_eq!(decode_base64_exact("cGk6c2VjcmV0").as_deref(), Some(&b"pi:secret"[..]));
        assert_eq!(decode_base64_exact("YQ==").as_deref(), Some(&b"a"[..]));
        assert_eq!(decode_base64_exact("YWI=").as_deref(), Some(&b"ab"[..]));
        // Non-canonical padding, bad length or bad characters are refused.
        assert_eq!(decode_base64_exact("YQ"), None);
        assert_eq!(decode_base64_exact("YQ="), None);
        assert_eq!(decode_base64_exact("!!!!"), None);
    }

    #[test]
    fn the_basic_authorization_matches_source() {
        // pi:secret in base64.
        assert!(is_valid_basic_authorization(
            Some("Basic cGk6c2VjcmV0"),
            Some("secret")
        ));
        // The scheme is case-insensitive.
        assert!(is_valid_basic_authorization(
            Some("basic cGk6c2VjcmV0"),
            Some("secret")
        ));
        // Another user name or password fails.
        assert!(!is_valid_basic_authorization(
            Some("Basic dXNlcjpzZWNyZXQ="),
            Some("secret")
        ));
        assert!(!is_valid_basic_authorization(
            Some("Basic cGk6d3Jvbmc="),
            Some("secret")
        ));
        // Missing colons, missing headers, disabled password.
        assert!(!is_valid_basic_authorization(
            Some("Basic cGlzZWNyZXQ="),
            Some("secret")
        ));
        assert!(!is_valid_basic_authorization(None, Some("secret")));
        assert!(!is_valid_basic_authorization(
            Some("Basic cGk6c2VjcmV0"),
            Some("")
        ));
        // A malformed scheme.
        assert!(!is_valid_basic_authorization(
            Some("Bearer cGk6c2VjcmV0"),
            Some("secret")
        ));
    }

    #[test]
    fn a_created_token_validates_and_expires() {
        let password = "secret";
        let now = 1_000_000_i64;
        let nonce = "0123456789abcdef0123456789abcdef";
        let token = create_web_session_token(password, now, nonce);
        // v1.<expiry>.<nonce>.<64-hex signature>
        assert!(token.starts_with("v1.2593000.0123456789abcdef0123456789abcdef."));
        assert_eq!(token.len(), 3 + 7 + 1 + 32 + 1 + 64);
        assert!(is_valid_web_session_token(
            Some(&token),
            Some(password),
            now
        ));
        // A second later is still valid (30 days out).
        assert!(is_valid_web_session_token(
            Some(&token),
            Some(password),
            now + 1000
        ));
        // The wrong password, a missing token, a disabled password.
        assert!(!is_valid_web_session_token(
            Some(&token),
            Some("other"),
            now
        ));
        assert!(!is_valid_web_session_token(None, Some(password), now));
        assert!(!is_valid_web_session_token(Some(&token), Some(""), now));
        // Tampering with the expiry breaks the signature.
        let tampered = token.replace("v1.2593000.", "v1.2593001.");
        assert!(!is_valid_web_session_token(
            Some(&tampered),
            Some(password),
            now
        ));
        // A malformed token fails the pattern.
        assert!(!is_valid_web_session_token(
            Some("v1.2593000.uppercase.abc"),
            Some(password),
            now
        ));
    }

    #[test]
    fn an_expired_token_is_refused() {
        let password = "secret";
        let nonce = "0123456789abcdef0123456789abcdef";
        // Create at 0: expiry 2592000.
        let token = create_web_session_token(password, 0, nonce);
        // Exactly at the expiry second: `expiresAt <= floor(now / 1000)`.
        assert!(!is_valid_web_session_token(
            Some(&token),
            Some(password),
            2_592_000_000
        ));
        // One second earlier: valid.
        assert!(is_valid_web_session_token(
            Some(&token),
            Some(password),
            2_591_999_999
        ));
    }
}
