//! Translated from pi-web lib/plantuml.ts, function by function:
//! `PLANTUML_SVG_SERVER = "https://www.plantuml.com/plantuml/svg/"` (a
//! ```plantuml fence renders there, only on a click), `PLANTUML_MAX_URL_LENGTH
//! = 6000` (the server's Tomcat refuses a request whose request line and
//! headers pass 8 KB with a 400 page — with curl's few headers a 7,424-byte URL
//! rendered and a 7,522-byte one did not, 2026-11; a browser sends more
//! headers, so a longer URL is never sent and only the code would have left
//! the page), `isPlantUmlLang` (`"plantuml"` or `"puml"`, its name and its file
//! extension), the PlantUML base64 alphabet
//! `0123456789A-Za-z-_` and `encodePlantUmlBase64` (three bytes per group,
//! missing bytes zero-filled, **no padding**: four characters per group even
//! for a short last group), `encodePlantUmlHex` (`"~h"` then each byte as two
//! lowercase hex digits), `deflateRaw` (`CompressionStream("deflate-raw")`;
//! absent in older Safari and a TypeError before Chrome took that format — both
//! mean `null`), `encodePlantUml` (deflate where the browser can, else hex)
//! and `plantUmlSvgUrl` (the server plus the encoding, or `null` when the URL
//! is longer than `PLANTUML_MAX_URL_LENGTH`).
//!
//! TODO(untranslated): `CompressionStream`, `Blob`/`Response`, `TextEncoder`
//! — the browser's compression and text APIs; the encodings themselves, the
//! alphabet and every number are below, and deflate is a parameter
//! (`deflate: Option<Vec<u8>>`) so the choice is testable without it.

pub const MODULE: &str = "lib/plantuml.ts";

/// The public server every ```plantuml diagram is rendered by, on a click.
pub const PLANTUML_SVG_SERVER: &str = "https://www.plantuml.com/plantuml/svg/";
/// The longest URL pi-web sends: 6000 characters.
pub const PLANTUML_MAX_URL_LENGTH: usize = 6000;
/// The two fence languages taken as PlantUML.
pub const PLANTUML_LANGS: [&str; 2] = ["plantuml", "puml"];
/// PlantUML's own base64 alphabet (its 62nd and 63rd characters are `-` and
/// `_`, not `+` and `/`).
pub const PLANTUML_ALPHABET: &[u8; 64] =
    b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz-_";
/// The uncompressed form's prefix.
pub const PLANTUML_HEX_PREFIX: &str = "~h";
/// The compression format's name.
pub const PLANTUML_DEFLATE_FORMAT: &str = "deflate-raw";

/// `isPlantUmlLang(lang)`: the name or its file extension.
pub fn is_plant_uml_lang(lang: &str) -> bool {
    PLANTUML_LANGS.contains(&lang)
}

/// Compatibility spelling used by components.
pub fn is_plantuml_lang(lang: &str) -> bool {
    is_plant_uml_lang(lang)
}

/// `encodePlantUmlBase64(bytes)`: three bytes per group, a missing byte read
/// as 0, four alphabet characters per group with no padding.
pub fn encode_plant_uml_base64(bytes: &[u8]) -> String {
    let mut out = String::new();
    let mut index = 0;
    while index < bytes.len() {
        let b1 = bytes[index];
        let b2 = bytes.get(index + 1).copied().unwrap_or(0);
        let b3 = bytes.get(index + 2).copied().unwrap_or(0);
        let first = if index + 1 >= bytes.len() { 0 } else { (b1 >> 2) as usize };
        out.push(PLANTUML_ALPHABET[first] as char);
        out.push(PLANTUML_ALPHABET[(((b1 & 0x3) << 4) | (b2 >> 4)) as usize] as char);
        out.push(PLANTUML_ALPHABET[(((b2 & 0xf) << 2) | (b3 >> 6)) as usize] as char);
        out.push(PLANTUML_ALPHABET[(b3 & 0x3f) as usize] as char);
        index += 3;
    }
    out
}

/// `encodePlantUmlHex(bytes)`: `"~h"` then each byte as two hex digits.
pub fn encode_plant_uml_hex(bytes: &[u8]) -> String {
    let mut out = String::from(PLANTUML_HEX_PREFIX);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

/// Compatibility spelling used by components.
pub fn encode_plantuml_hex(bytes: &[u8]) -> String {
    encode_plant_uml_hex(bytes)
}

/// `encodePlantUml(code)`: deflated bytes become PlantUML base64, and without
/// deflate (the browser has none, or the call threw) the raw bytes become hex.
pub fn encode_plant_uml(bytes: &[u8], deflated: Option<&[u8]>) -> String {
    match deflated {
        Some(deflated) => encode_plant_uml_base64(deflated),
        None => encode_plant_uml_hex(bytes),
    }
}

/// `plantUmlSvgUrl(code)`: the server plus the encoding, or `null` when the
/// URL is longer than 6000 characters.
pub fn plant_uml_svg_url(encoding: &str) -> Option<String> {
    let url = format!("{PLANTUML_SVG_SERVER}{encoding}");
    if url.len() <= PLANTUML_MAX_URL_LENGTH {
        Some(url)
    } else {
        None
    }
}

/// The URL length rule alone, on a URL's character count.
pub fn plant_uml_url_fits(url_len: usize) -> bool {
    url_len <= PLANTUML_MAX_URL_LENGTH
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_server_and_limits_match_source() {
        assert_eq!(
            PLANTUML_SVG_SERVER,
            "https://www.plantuml.com/plantuml/svg/"
        );
        assert_eq!(PLANTUML_MAX_URL_LENGTH, 6000);
        assert_eq!(PLANTUML_LANGS, ["plantuml", "puml"]);
        assert_eq!(PLANTUML_HEX_PREFIX, "~h");
        assert_eq!(PLANTUML_DEFLATE_FORMAT, "deflate-raw");
        assert!(is_plant_uml_lang("plantuml"));
        assert!(is_plant_uml_lang("puml"));
        assert!(!is_plant_uml_lang("puml2"));
        assert!(!is_plant_uml_lang("uml"));
    }

    #[test]
    fn the_base64_alphabet_and_packing_match_source() {
        assert_eq!(PLANTUML_ALPHABET.len(), 64);
        assert_eq!(PLANTUML_ALPHABET[62], b'-');
        assert_eq!(PLANTUML_ALPHABET[63], b'_');
        assert_eq!(PLANTUML_ALPHABET[0], b'0');
        assert_eq!(PLANTUML_ALPHABET[1], b'1');
        assert_eq!(PLANTUML_ALPHABET[10], b'A');
        assert_eq!(PLANTUML_ALPHABET[36], b'a');
        // One byte: `00000000` splits into four 6-bit groups, the last three zero.
        assert_eq!(encode_plant_uml_base64(&[0]), "0000");
        assert_eq!(encode_plant_uml_base64(&[255]), "0m00");
        // Three bytes: four characters, no padding.
        assert_eq!(encode_plant_uml_base64(&[0, 0, 0]), "0000");
        assert_eq!(encode_plant_uml_base64(&[1, 2, 3]), "0G83");
        // Two bytes still give a full group of four.
        assert_eq!(encode_plant_uml_base64(&[1, 2]).len(), 4);
        assert_eq!(encode_plant_uml_base64(&[1, 2]), "0G80");
        assert_eq!(encode_plant_uml_base64(&[]), "");
    }

    #[test]
    fn the_hex_form_matches_source() {
        assert_eq!(encode_plant_uml_hex(&[]), "~h");
        assert_eq!(encode_plant_uml_hex(&[0x0a, 0xff]), "~h0aff");
        assert_eq!(encode_plant_uml_hex(&[0]), "~h00");
    }

    #[test]
    fn the_encoding_choice_matches_source() {
        // With deflate available: the base64 of the deflated bytes.
        assert_eq!(encode_plant_uml(&[1, 2, 3], Some(&[0])), "0000");
        // Without: the hex of the raw bytes.
        assert_eq!(encode_plant_uml(&[1, 2, 3], None), "~h010203");
    }

    #[test]
    fn the_url_is_sent_only_when_it_fits() {
        let url = plant_uml_svg_url("abc").unwrap();
        assert_eq!(url, "https://www.plantuml.com/plantuml/svg/abc");
        // Exactly 6000 characters fits.
        let prefix = PLANTUML_SVG_SERVER.len();
        let exact = "a".repeat(PLANTUML_MAX_URL_LENGTH - prefix);
        assert!(plant_uml_svg_url(&exact).is_some());
        // One more does not.
        let too_long = "a".repeat(PLANTUML_MAX_URL_LENGTH - prefix + 1);
        assert!(plant_uml_svg_url(&too_long).is_none());
        assert!(plant_uml_url_fits(PLANTUML_MAX_URL_LENGTH));
        assert!(!plant_uml_url_fits(PLANTUML_MAX_URL_LENGTH + 1));
    }
}

#[cfg(test)]
mod plantuml_depth_tests {
    use super::*;

    #[test]
    fn the_server_and_limits_match_source() {
        assert_eq!(PLANTUML_SVG_SERVER, "https://www.plantuml.com/plantuml/svg/");
        assert_eq!(PLANTUML_MAX_URL_LENGTH, 6000);
        assert_eq!(PLANTUML_LANGS, ["plantuml", "puml"]);
        assert_eq!(PLANTUML_HEX_PREFIX, "~h");
        assert_eq!(PLANTUML_DEFLATE_FORMAT, "deflate-raw");
    }

    #[test]
    fn the_base64_alphabet_is_plantuml_s_own() {
        assert_eq!(PLANTUML_ALPHABET.len(), 64);
        assert_eq!(PLANTUML_ALPHABET[62], b'-');
        assert_eq!(PLANTUML_ALPHABET[63], b'_');
        // One byte: `00000000` splits into four
        // 6-bit groups, the last three zero.
        assert_eq!(encode_plant_uml_base64(&[0]), "0000");
        assert_eq!(encode_plant_uml_base64(&[255]), "0m00");
        // Three bytes: four characters, no padding.
        assert_eq!(encode_plant_uml_base64(&[1, 2, 3]), "0G83");
        // Two bytes still give a full group of four.
        assert_eq!(encode_plant_uml_base64(&[1, 2]), "0G80");
        assert_eq!(encode_plant_uml_base64(&[]), "");
    }

    #[test]
    fn the_hex_form_matches_source() {
        assert_eq!(encode_plant_uml_hex(&[]), "~h");
        assert_eq!(encode_plant_uml_hex(&[0x0a, 0xff]), "~h0aff");
        assert_eq!(encode_plant_uml_hex(&[0]), "~h00");
    }

    #[test]
    fn the_encoding_choice_matches_source() {
        // With deflate available: the base64 of the
        // deflated bytes.
        assert_eq!(encode_plant_uml(&[1, 2, 3], Some(&[0])), "0000");
        // Without: the hex of the raw bytes.
        assert_eq!(encode_plant_uml(&[1, 2, 3], None), "~h010203");
    }

    #[test]
    fn the_url_is_sent_only_when_it_fits() {
        let url = plant_uml_svg_url("abc").unwrap();
        assert_eq!(url, "https://www.plantuml.com/plantuml/svg/abc");
        // Exactly 6000 characters fits.
        let prefix = PLANTUML_SVG_SERVER.len();
        let exact = "a".repeat(PLANTUML_MAX_URL_LENGTH - prefix);
        assert!(plant_uml_svg_url(&exact).is_some());
        // One more does not.
        let too_long = "a".repeat(PLANTUML_MAX_URL_LENGTH - prefix + 1);
        assert!(plant_uml_svg_url(&too_long).is_none());
        assert!(plant_uml_url_fits(PLANTUML_MAX_URL_LENGTH));
        assert!(!plant_uml_url_fits(PLANTUML_MAX_URL_LENGTH + 1));
    }

    #[test]
    fn the_language_names_match_source() {
        assert!(is_plant_uml_lang("plantuml"));
        assert!(is_plant_uml_lang("puml"));
        assert!(!is_plant_uml_lang("puml2"));
        assert!(!is_plant_uml_lang("uml"));
        assert!(is_plantuml_lang("plantuml"));
    }
}
