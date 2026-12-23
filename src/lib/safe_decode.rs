//! Translated from pi-web lib/safe-decode.ts.

pub fn safe_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return value.to_string();
            }
            let hex = &value[i + 1..i + 3];
            match u8::from_str_radix(hex, 16) {
                Ok(byte) => {
                    out.push(byte);
                    i += 3;
                }
                Err(_) => return value.to_string(),
            }
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).unwrap_or_else(|_| value.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn decode_matches_source() {
        assert_eq!(safe_decode("a%20b"), "a b");
        assert_eq!(safe_decode("%zz"), "%zz");
    }
}

// full logic

pub fn safe_decode(value: &str) -> String {
    // percent-decode; invalid sequences leave text unchanged (source catch)
    let b = value.as_bytes(); let mut out = Vec::new(); let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            if i + 2 >= b.len() { return value.to_string(); }
            let h = std::str::from_utf8(&b[i+1..i+3]).unwrap_or("");
            match u8::from_str_radix(h, 16) { Ok(v) => { out.push(v); i += 3; } Err(_) => return value.to_string() }
        } else { out.push(b[i]); i += 1; }
    }
    String::from_utf8(out).unwrap_or_else(|_| value.to_string())
}
