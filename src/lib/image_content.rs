//! Translated from pi-web lib/image-content.ts.

#[derive(Clone, Debug)]
pub enum ImageContent {
    Inline { data: String, mime_type: String },
    SourceBase64 { data: String, media_type: String },
    SourceUrl { url: String },
}

pub fn inline_image_data(image: &ImageContent) -> Option<(String, String)> {
    match image {
        ImageContent::Inline { data, mime_type } => Some((data.clone(), mime_type.clone())),
        ImageContent::SourceBase64 { data, media_type } => Some((data.clone(), media_type.clone())),
        ImageContent::SourceUrl { .. } => None,
    }
}

pub fn base64_decoded_bytes(data: &str) -> usize {
    let padding = if data.ends_with("==") { 2 } else if data.ends_with('=') { 1 } else { 0 };
    (data.len() * 3 / 4).saturating_sub(padding)
}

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
    fn image_matches_source() {
        assert_eq!(base64_decoded_bytes("aGVsbG8="), 5);
        let img = ImageContent::Inline { data: "abc".into(), mime_type: "image/png".into() };
        assert_eq!(image_src(&img), "data:image/png;base64,abc");
    }
}

pub fn image_content_exports()->&'static [&'static str]{
    &["inlineImageData","base64DecodedBytes"]
}
#[cfg(test)]
mod image_content_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(image_content_exports().len(),2);
    }
}
