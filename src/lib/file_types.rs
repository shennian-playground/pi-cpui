//! Translated from pi-web lib/file-types.ts.

use std::collections::HashMap;

pub const TEXT_PREVIEW_MAX_BYTES: u64 = 256 * 1024;
pub const IMAGE_PREVIEW_MAX_BYTES: u64 = 10 * 1024 * 1024;
pub const DOCX_PREVIEW_MAX_BYTES: u64 = 10 * 1024 * 1024;
pub const HTML_PREVIEW_MAX_BYTES: u64 = 10 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocumentPreviewKind {
    Pdf,
    Docx,
}

impl DocumentPreviewKind {
    pub fn id(self) -> &'static str {
        match self {
            Self::Pdf => "pdf",
            Self::Docx => "docx",
        }
    }
}

fn table(entries: &[(&'static str, &'static str)]) -> HashMap<&'static str, &'static str> {
    entries.iter().map(|(key, value)| (*key, *value)).collect()
}

pub fn image_ext_to_mime() -> HashMap<&'static str, &'static str> {
    table(&[
        ("png", "image/png"), ("jpg", "image/jpeg"), ("jpeg", "image/jpeg"),
        ("gif", "image/gif"), ("webp", "image/webp"), ("svg", "image/svg+xml"),
        ("bmp", "image/bmp"), ("ico", "image/x-icon"), ("avif", "image/avif"),
    ])
}

pub fn audio_ext_to_mime() -> HashMap<&'static str, &'static str> {
    table(&[
        ("mp3", "audio/mpeg"), ("wav", "audio/wav"), ("ogg", "audio/ogg"),
        ("oga", "audio/ogg"), ("opus", "audio/ogg"), ("m4a", "audio/mp4"),
        ("aac", "audio/aac"), ("flac", "audio/flac"), ("weba", "audio/webm"),
    ])
}

pub fn video_ext_to_mime() -> HashMap<&'static str, &'static str> {
    table(&[
        ("mp4", "video/mp4"), ("m4v", "video/mp4"), ("webm", "video/webm"),
        ("mov", "video/quicktime"), ("ogv", "video/ogg"),
    ])
}

pub fn document_ext_to_mime() -> HashMap<&'static str, &'static str> {
    table(&[
        ("pdf", "application/pdf"),
        ("docx", "application/vnd.openxmlformats-officedocument.wordprocessingml.document"),
    ])
}

fn web_asset_ext_to_mime() -> HashMap<&'static str, &'static str> {
    table(&[
        ("html", "text/html"), ("htm", "text/html"), ("xhtml", "application/xhtml+xml"),
        ("css", "text/css"), ("js", "text/javascript"), ("mjs", "text/javascript"),
        ("cjs", "text/javascript"), ("json", "application/json"), ("map", "application/json"),
        ("webmanifest", "application/manifest+json"), ("wasm", "application/wasm"),
        ("txt", "text/plain"), ("md", "text/markdown"), ("csv", "text/csv"),
        ("tsv", "text/tab-separated-values"), ("xml", "application/xml"), ("vtt", "text/vtt"),
        ("woff", "font/woff"), ("woff2", "font/woff2"), ("ttf", "font/ttf"),
        ("otf", "font/otf"), ("eot", "application/vnd.ms-fontobject"),
        ("glb", "model/gltf-binary"), ("gltf", "model/gltf+json"),
    ])
}

/// `getFileExt`: the lower-cased extension after the last dot, when the dot is
/// not the first character.
pub fn get_file_ext(file_path: &str) -> String {
    let normalized = file_path.replace('\\', "/");
    let name = normalized.rsplit('/').next().unwrap_or("").to_lowercase();
    match name.rfind('.') {
        Some(dot) if dot > 0 => name[dot + 1..].to_string(),
        _ => String::new(),
    }
}

fn mime_for(table: &HashMap<&'static str, &'static str>, file_path: &str) -> Option<String> {
    table.get(get_file_ext(file_path).as_str()).map(|value| (*value).to_string())
}

pub fn get_image_mime(file_path: &str) -> Option<String> {
    mime_for(&image_ext_to_mime(), file_path)
}

pub fn get_audio_mime(file_path: &str) -> Option<String> {
    mime_for(&audio_ext_to_mime(), file_path)
}

pub fn get_video_mime(file_path: &str) -> Option<String> {
    mime_for(&video_ext_to_mime(), file_path)
}

pub fn get_document_mime(file_path: &str) -> Option<String> {
    mime_for(&document_ext_to_mime(), file_path)
}

pub fn document_preview_kind(file_path: &str) -> Option<DocumentPreviewKind> {
    match get_file_ext(file_path).as_str() {
        "pdf" => Some(DocumentPreviewKind::Pdf),
        "docx" => Some(DocumentPreviewKind::Docx),
        _ => None,
    }
}

pub fn is_image_path(file_path: &str) -> bool {
    get_image_mime(file_path).is_some()
}

pub fn is_audio_path(file_path: &str) -> bool {
    get_audio_mime(file_path).is_some()
}

pub fn is_video_path(file_path: &str) -> bool {
    get_video_mime(file_path).is_some()
}

pub fn is_document_preview_path(file_path: &str) -> bool {
    document_preview_kind(file_path).is_some()
}

/// `getWebAssetMime`: the web-asset table first, then image/audio/video/
/// document tables, else `application/octet-stream`.
pub fn get_web_asset_mime(file_path: &str) -> String {
    let ext = get_file_ext(file_path);
    for table in [
        web_asset_ext_to_mime(),
        image_ext_to_mime(),
        audio_ext_to_mime(),
        video_ext_to_mime(),
        document_ext_to_mime(),
    ] {
        if let Some(value) = table.get(ext.as_str()) {
            return (*value).to_string();
        }
    }
    "application/octet-stream".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limits_match_source() {
        assert_eq!(TEXT_PREVIEW_MAX_BYTES, 262_144);
        assert_eq!(IMAGE_PREVIEW_MAX_BYTES, 10_485_760);
        assert_eq!(DOCX_PREVIEW_MAX_BYTES, 10_485_760);
        assert_eq!(HTML_PREVIEW_MAX_BYTES, 10_485_760);
    }

    #[test]
    fn extensions_require_a_dot_after_the_first_character() {
        assert_eq!(get_file_ext("a.TS"), "ts");
        assert_eq!(get_file_ext("/x/y/file.tar.gz"), "gz");
        assert_eq!(get_file_ext("C:\\x\\README"), "");
        assert_eq!(get_file_ext(".env"), "");
        assert_eq!(get_file_ext("file."), "");
    }

    #[test]
    fn image_audio_video_mimes_lookup_by_extension() {
        assert_eq!(get_image_mime("a.PNG").as_deref(), Some("image/png"));
        assert_eq!(get_image_mime("a.svg").as_deref(), Some("image/svg+xml"));
        assert_eq!(get_image_mime("a.txt"), None);
        assert_eq!(get_audio_mime("a.ogg").as_deref(), Some("audio/ogg"));
        assert_eq!(get_video_mime("a.mov").as_deref(), Some("video/quicktime"));
    }

    #[test]
    fn document_mime_and_kind_agree() {
        assert_eq!(document_preview_kind("a.pdf"), Some(DocumentPreviewKind::Pdf));
        assert_eq!(document_preview_kind("a.docx"), Some(DocumentPreviewKind::Docx));
        assert_eq!(document_preview_kind("a.txt"), None);
        assert_eq!(get_document_mime("a.docx").as_deref(), Some("application/vnd.openxmlformats-officedocument.wordprocessingml.document"));
        assert!(is_document_preview_path("a.pdf"));
        assert!(!is_document_preview_path("a.png"));
    }

    #[test]
    fn media_predicates_use_the_tables() {
        assert!(is_image_path("x.png"));
        assert!(!is_image_path("x.mp3"));
        assert!(is_audio_path("x.mp3"));
        assert!(is_video_path("x.webm"));
    }

    #[test]
    fn web_assets_cover_all_nested_tables_and_fall_back() {
        assert_eq!(get_web_asset_mime("a.html"), "text/html");
        assert_eq!(get_web_asset_mime("a.png"), "image/png");
        assert_eq!(get_web_asset_mime("a.mp3"), "audio/mpeg");
        assert_eq!(get_web_asset_mime("a.pdf"), "application/pdf");
        assert_eq!(get_web_asset_mime("a.unknown"), "application/octet-stream");
    }
}
