//! Translated from pi-web lib/image-content.ts.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImageContent {
    /// The inline shape: `{data, mimeType}`.
    Inline { data: String, mime_type: String },
    /// The source shape: `{source: {type: "base64", data, media_type}}`.
    SourceBase64 { data: String, media_type: String },
    /// The source shape: `{source: {type: "url", url}}`.
    SourceUrl { url: String },
}

/// `inlineImageData`: base64 data and MIME when carried inline, in either shape.
pub fn inline_image_data(image: &ImageContent) -> Option<(String, String)> {
    match image {
        ImageContent::Inline { data, mime_type } => Some((data.clone(), mime_type.clone())),
        ImageContent::SourceBase64 { data, media_type } => Some((data.clone(), media_type.clone())),
        ImageContent::SourceUrl { .. } => None,
    }
}

/// `base64DecodedBytes`: `floor(length * 3 / 4) - padding`, never negative.
pub fn base64_decoded_bytes(data: &str) -> usize {
    let padding = if data.ends_with("==") { 2 } else if data.ends_with('=') { 1 } else { 0 };
    (data.len() * 3 / 4).saturating_sub(padding)
}

/// `imageSrc`: the inline data as a data URL, or a source URL; empty otherwise.
pub fn image_src(image: &ImageContent) -> String {
    if let ImageContent::SourceUrl { url } = image {
        return url.clone();
    }
    match inline_image_data(image) {
        Some((data, mime)) => format!("data:{mime};base64,{data}"),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inline_data_accepts_both_shapes() {
        let inline = ImageContent::Inline { data: "abc".into(), mime_type: "image/png".into() };
        assert_eq!(inline_image_data(&inline), Some(("abc".into(), "image/png".into())));
        let source = ImageContent::SourceBase64 { data: "xyz".into(), media_type: "image/gif".into() };
        assert_eq!(inline_image_data(&source), Some(("xyz".into(), "image/gif".into())));
        assert_eq!(inline_image_data(&ImageContent::SourceUrl { url: "/x".into() }), None);
    }

    #[test]
    fn decoded_bytes_match_source() {
        assert_eq!(base64_decoded_bytes("aGVsbG8="), 5);
        assert_eq!(base64_decoded_bytes("YQ=="), 1);
        assert_eq!(base64_decoded_bytes("YWJj"), 3);
        assert_eq!(base64_decoded_bytes(""), 0);
        assert_eq!(base64_decoded_bytes("="), 0);
    }

    #[test]
    fn sources_render_data_or_plain_urls() {
        let inline = ImageContent::Inline { data: "abc".into(), mime_type: "image/png".into() };
        assert_eq!(image_src(&inline), "data:image/png;base64,abc");
        let source = ImageContent::SourceBase64 { data: "abc".into(), media_type: "image/jpeg".into() };
        assert_eq!(image_src(&source), "data:image/jpeg;base64,abc");
        assert_eq!(image_src(&ImageContent::SourceUrl { url: "https://x/y.png".into() }), "https://x/y.png");
    }
}
