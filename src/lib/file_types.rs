//! Translated from pi-web lib/file-types.ts.

pub const TEXT_PREVIEW_MAX_BYTES: usize = 256 * 1024;
pub const IMAGE_PREVIEW_MAX_BYTES: usize = 10 * 1024 * 1024;
pub const DOCX_PREVIEW_MAX_BYTES: usize = 10 * 1024 * 1024;
pub const HTML_PREVIEW_MAX_BYTES: usize = 10 * 1024 * 1024;

pub fn get_file_ext(file_path: &str) -> String {
    let name = file_path.replace('\\', "/");
    let base = name.rsplit('/').next().unwrap_or("").to_lowercase();
    match base.rfind('.') {
        Some(dot) if dot > 0 => base[dot + 1..].to_string(),
        _ => String::new(),
    }
}

pub fn get_image_mime(file_path: &str) -> Option<&'static str> {
    match get_file_ext(file_path).as_str() {
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "gif" => Some("image/gif"),
        "webp" => Some("image/webp"),
        "svg" => Some("image/svg+xml"),
        "bmp" => Some("image/bmp"),
        "ico" => Some("image/x-icon"),
        "avif" => Some("image/avif"),
        _ => None,
    }
}

pub fn is_image_path(file_path: &str) -> bool {
    get_image_mime(file_path).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_types_match_source() {
        assert_eq!(get_file_ext("a/B.PNG"), "png");
        assert!(is_image_path("x.svg"));
        assert!(!is_image_path("x.txt"));
    }
}
