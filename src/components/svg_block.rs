//! Translated from pi-web components/SvgBlock.tsx (block core).
//!
//! A ```svg fence, shown like a mermaid one. The picture is only ever an
//! `<img>`: the browser runs no script or event handler of an SVG image and
//! loads nothing it links to, so the fence's text never enters the page's DOM.

/// The component's name.
pub const SVG_BLOCK_COMPONENT: &str = "SvgBlock";

/// `const SVG_NS = "http://www.w3.org/2000/svg"`.
pub const SVG_NS: &str = "http://www.w3.org/2000/svg";

/// The image's MIME prefix: `data:image/svg+xml;charset=utf-8,`.
pub const SVG_DATA_URL_PREFIX: &str = "data:image/svg+xml;charset=utf-8,";

/// The name the download button suggests.
pub const SVG_DOWNLOAD_NAME: &str = "image.svg";

/// The fence's language.
pub const SVG_FENCE_LANG: &str = "svg";

/// The i18n keys the block renders.
pub const SVG_KEY_SHOW_SOURCE: &str = "i18n.showSvgSource";
pub const SVG_KEY_PREVIEW: &str = "i18n.previewSvg";
pub const SVG_KEY_IMAGE: &str = "i18n.svgImage";
pub const SVG_KEY_INVALID: &str = "i18n.invalidSvg";
pub const SVG_KEY_OPEN_VIEWER: &str = "i18n.openSvgViewer";
pub const SVG_KEY_VIEWER: &str = "i18n.svgViewer";

/// The preview's classes.
pub const SVG_BLOCK_IMAGE_CLASS: &str = "svg-block-image";
pub const SVG_ZOOM_IMAGE_CLASS: &str = "svg-zoom-image";
pub const SVG_UNSIZED_CLASS: &str = "is-unsized";
pub const SVG_LOADING_CLASS: &str = "mermaid-block mermaid-block-loading";
pub const SVG_ERROR_CLASS: &str = "mermaid-block mermaid-block-error";
pub const SVG_PREVIEW_BUTTON_CLASS: &str = "mermaid-block mermaid-preview-button";

/// A parsed root element's name and namespace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RootTag {
    /// The tag's position in the source.
    pub start: usize,
    /// The local name, without any prefix.
    pub local_name: String,
    /// The namespace the tag resolves to, or `None` for "no namespace" as an XML
    /// document reports it.
    pub namespace: Option<String>,
    /// Whether the tag itself carries an `xmlns` declaration.
    pub has_xmlns: bool,
}

/// `doc.getElementsByTagName("parsererror").length > 0` — a syntax error comes
/// back as a `<parsererror>` element: the root in Firefox, inside the partial
/// document in Chrome and Safari.
pub fn svg_parse_failed(source: &str) -> bool {
    source.contains("<parsererror")
}

/// The document's root start tag, skipping the prolog (`<?xml …?>`), comments
/// and a doctype. `None` when there is no element at all.
pub fn svg_root_tag(source: &str) -> Option<RootTag> {
    let bytes = source.as_bytes();
    let mut index = 0usize;
    loop {
        while index < bytes.len() && (bytes[index] as char).is_whitespace() {
            index += 1;
        }
        if source[index..].starts_with("<?") {
            index += source[index..].find("?>")? + 2;
            continue;
        }
        if source[index..].starts_with("<!--") {
            index += source[index..].find("-->")? + 3;
            continue;
        }
        if source[index..].starts_with("<!") {
            index += source[index..].find('>')? + 1;
            continue;
        }
        break;
    }
    if !source[index..].starts_with('<') {
        return None;
    }
    let start = index;
    index += 1;
    let name_start = index;
    while index < bytes.len()
        && !matches!(bytes[index], b' ' | b'\t' | b'\n' | b'\r' | b'/' | b'>')
    {
        index += 1;
    }
    let name = &source[name_start..index];
    let (prefix, local_name) = match name.split_once(':') {
        Some((prefix, local)) => (Some(prefix), local.to_string()),
        None => (None, name.to_string()),
    };

    // Attributes, up to the tag's closing `>`.
    let mut default_xmlns: Option<String> = None;
    let mut prefixed_xmlns: Vec<(String, String)> = Vec::new();
    while index < bytes.len() && bytes[index] != b'>' {
        while index < bytes.len() && (bytes[index] as char).is_whitespace() {
            index += 1;
        }
        if index < bytes.len() && bytes[index] == b'/' {
            index += 1;
            continue;
        }
        if index >= bytes.len() || bytes[index] == b'>' {
            break;
        }
        let attr_start = index;
        while index < bytes.len()
            && !matches!(bytes[index], b' ' | b'\t' | b'\n' | b'\r' | b'=' | b'>' | b'/')
        {
            index += 1;
        }
        let attr_name = source[attr_start..index].to_string();
        while index < bytes.len() && (bytes[index] as char).is_whitespace() {
            index += 1;
        }
        if index < bytes.len() && bytes[index] == b'=' {
            index += 1;
            while index < bytes.len() && (bytes[index] as char).is_whitespace() {
                index += 1;
            }
            if index < bytes.len() && (bytes[index] == b'"' || bytes[index] == b'\'') {
                let quote = bytes[index];
                index += 1;
                let value_start = index;
                while index < bytes.len() && bytes[index] != quote {
                    index += 1;
                }
                let value = source[value_start..index].to_string();
                index += 1;
                if attr_name == "xmlns" {
                    default_xmlns = Some(value);
                } else if let Some(prefix) = attr_name.strip_prefix("xmlns:") {
                    prefixed_xmlns.push((prefix.to_string(), value));
                }
            }
        }
    }

    let namespace = match &prefix {
        Some(prefix) => prefixed_xmlns
            .iter()
            .find(|(declared, _)| declared == prefix)
            .map(|(_, value)| value.clone()),
        None => default_xmlns.clone(),
    };
    Some(RootTag {
        start,
        local_name,
        namespace,
        has_xmlns: default_xmlns.is_some(),
    })
}

/// `parsedRoot(source)`: `None` for a syntax error.
pub fn parsed_root(source: &str) -> Option<RootTag> {
    if svg_parse_failed(source) {
        return None;
    }
    svg_root_tag(source)
}

/// The fence's text as an SVG file, or `None` when it is not one: well-formed XML
/// with an `<svg>` root in the SVG namespace. An `<svg>` written into HTML needs
/// no `xmlns`, an SVG image does, so a root without one gets it.
pub fn svg_image_source(code: &str) -> Option<String> {
    let mut source = code.to_string();
    let mut root = parsed_root(&source);
    if root.as_ref().is_some_and(|root| {
        root.local_name == "svg" && root.namespace.is_none() && !root.has_xmlns
    }) {
        source = inject_svg_xmlns(code)?;
        root = parsed_root(&source);
    }
    match root {
        Some(root) if root.local_name == "svg" && root.namespace.as_deref() == Some(SVG_NS) => {
            Some(source)
        }
        _ => None,
    }
}

/// `code.replace(/<svg(?=[\s/>])/, `<svg xmlns="${SVG_NS}"`)` — the first `<svg`
/// that is a tag name, not a longer name such as `<svgz`.
pub fn inject_svg_xmlns(code: &str) -> Option<String> {
    let bytes = code.as_bytes();
    let mut from = 0usize;
    while let Some(found) = code[from..].find("<svg") {
        let at = from + found;
        let next = bytes.get(at + 4).copied();
        if matches!(next, Some(b' ') | Some(b'\t') | Some(b'\n') | Some(b'\r') | Some(b'/') | Some(b'>')) {
            let mut source = String::with_capacity(code.len() + SVG_NS.len() + 8);
            source.push_str(&code[..at]);
            source.push_str("<svg xmlns=\"");
            source.push_str(SVG_NS);
            source.push('"');
            source.push_str(&code[at + 4..]);
            return Some(source);
        }
        from = at + 4;
    }
    None
}

/// `encodeURIComponent` for the data URL: alphanumerics and `-_.!~*'()` stay.
pub fn encode_uri_component(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric()
            || matches!(byte, b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')')
        {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

/// `svgDataUrl(source)`.
pub fn svg_data_url(source: &str) -> String {
    format!("{}{}", SVG_DATA_URL_PREFIX, encode_uri_component(source))
}

/// `previewVisible = showPreview && !isStreaming`.
pub fn svg_preview_visible(show_preview: bool, is_streaming: bool) -> bool {
    show_preview && !is_streaming
}

/// Whether a picture is shown: `ready = url !== null && failedUrl !== url`.
pub fn svg_preview_ready(has_url: bool, failed_url_matches: bool) -> bool {
    has_url && !failed_url_matches
}

/// The image's classes: `[className, unsizedUrl === url ? "is-unsized" : ""]`
/// filtered and joined.
pub fn svg_image_class(class_name: &str, is_unsized: bool) -> String {
    let mut parts = vec![class_name.to_string()];
    if is_unsized {
        parts.push(SVG_UNSIZED_CLASS.to_string());
    }
    parts.retain(|part| !part.is_empty());
    parts.join(" ")
}

/// An image with neither a viewBox nor a width and height has no size of its
/// own, so the block says so (`is-unsized`).
pub fn svg_image_unsized(natural_width: f64, natural_height: f64) -> bool {
    natural_width == 0.0 || natural_height == 0.0
}

/// The preview button's title: `previewVisible ? showSvgSource : previewSvg`.
pub fn svg_preview_button_key(preview_visible: bool) -> &'static str {
    if preview_visible {
        SVG_KEY_SHOW_SOURCE
    } else {
        SVG_KEY_PREVIEW
    }
}

/// What the preview area shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SvgPreviewState {
    /// No DOMParser yet (a server render): a blank block.
    Loading,
    /// The fence is not a usable SVG file.
    Invalid,
    /// The picture, or its zoom dialog.
    Image,
}

pub fn svg_preview_state(parsed: bool, has_source: bool, ready: bool) -> SvgPreviewState {
    if !parsed {
        return SvgPreviewState::Loading;
    }
    if !ready || !has_source {
        return SvgPreviewState::Invalid;
    }
    SvgPreviewState::Image
}

/// The download button is offered only for a ready picture with a source.
pub fn svg_download_shown(ready: bool, has_source: bool) -> bool {
    ready && has_source
}

// TODO(untranslated): the JSX tree, `DOMParser` (modelled here by
// `svg_root_tag`), `useMemo`/`useState`, `CodeBlock`, `PreviewFrame`,
// `DiagramZoomDialog`, `downloadSvgFile` and `URL` — React rendering and file
// download are not translated here.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn svg_block_matches_source() {
        assert_eq!(SVG_BLOCK_COMPONENT, "SvgBlock");
        assert_eq!(SVG_NS, "http://www.w3.org/2000/svg");
        assert_eq!(SVG_DOWNLOAD_NAME, "image.svg");
        assert_eq!(SVG_FENCE_LANG, "svg");
    }
    #[test]
    fn root_without_xmlns_gets_one() {
        let source = svg_image_source("<svg viewBox=\"0 0 1 1\"><rect/></svg>").unwrap();
        assert!(source.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox="));
        assert!(source.ends_with("</svg>"));
        // A prolog and comments are skipped when finding the root.
        let source = svg_image_source("<?xml version=\"1.0\"?>\n<!-- c -->\n<svg/>").unwrap();
        assert!(source.contains("xmlns="));
        // `<svgz` is a different tag name and is not rewritten.
        assert_eq!(inject_svg_xmlns("<svgz/>"), None);
        assert_eq!(
            inject_svg_xmlns("<svg/>").unwrap(),
            "<svg xmlns=\"http://www.w3.org/2000/svg\"/>"
        );
    }
    #[test]
    fn already_namespaced_sources_pass_through() {
        let code = "<svg xmlns=\"http://www.w3.org/2000/svg\"><rect/></svg>";
        assert_eq!(svg_image_source(code).unwrap(), code);
        // A foreign namespace is not an SVG image.
        assert_eq!(
            svg_image_source("<svg xmlns=\"http://example.com/ns\"/>"),
            None
        );
    }
    #[test]
    fn rejects_non_svg_and_broken_xml() {
        assert_eq!(svg_image_source("<div/>"), None);
        // A bare `<svg/>` is exactly the case that gets its xmlns.
        assert_eq!(
            svg_image_source("<svg/>").as_deref(),
            Some("<svg xmlns=\"http://www.w3.org/2000/svg\"/>")
        );
        assert_eq!(svg_image_source("<svg><parsererror/></svg>"), None);
        assert_eq!(svg_image_source("not xml"), None);
        assert_eq!(svg_image_source(""), None);
        assert!(svg_parse_failed("<parsererror>x</parsererror>"));
        assert!(!svg_parse_failed("<svg/>"));
        assert_eq!(parsed_root("<svg><parsererror/></svg>"), None);
    }
    #[test]
    fn prefixed_roots_use_their_prefix() {
        let root = svg_root_tag("<s:svg xmlns:s=\"http://www.w3.org/2000/svg\"/>").unwrap();
        assert_eq!(root.local_name, "svg");
        assert_eq!(root.namespace.as_deref(), Some("http://www.w3.org/2000/svg"));
        assert!(!root.has_xmlns);
        let root = svg_root_tag("<svg xmlns='http://www.w3.org/2000/svg' width='1'/>").unwrap();
        assert!(root.has_xmlns);
        assert_eq!(root.namespace.as_deref(), Some("http://www.w3.org/2000/svg"));
    }
    #[test]
    fn data_urls_and_encoding() {
        assert_eq!(svg_data_url("a b"), "data:image/svg+xml;charset=utf-8,a%20b");
        assert_eq!(encode_uri_component("<svg/>"), "%3Csvg%2F%3E");
        assert_eq!(encode_uri_component("a!b*c'd(e)"), "a!b*c'd(e)");
        assert_eq!(encode_uri_component("ü"), "%C3%BC");
    }
    #[test]
    fn preview_states() {
        assert!(svg_preview_visible(true, false));
        assert!(!svg_preview_visible(true, true));
        assert!(!svg_preview_visible(false, false));
        assert!(svg_preview_ready(true, false));
        assert!(!svg_preview_ready(true, true));
        assert!(!svg_preview_ready(false, false));
        assert_eq!(svg_image_class("a", true), "a is-unsized");
        assert_eq!(svg_image_class("a", false), "a");
        assert!(svg_image_unsized(0.0, 10.0));
        assert!(svg_image_unsized(10.0, 0.0));
        assert!(!svg_image_unsized(10.0, 10.0));
        assert_eq!(svg_preview_button_key(true), "i18n.showSvgSource");
        assert_eq!(svg_preview_button_key(false), "i18n.previewSvg");
        assert_eq!(svg_preview_state(false, false, false), SvgPreviewState::Loading);
        assert_eq!(svg_preview_state(true, true, false), SvgPreviewState::Invalid);
        assert_eq!(svg_preview_state(true, false, true), SvgPreviewState::Invalid);
        assert_eq!(svg_preview_state(true, true, true), SvgPreviewState::Image);
        assert!(svg_download_shown(true, true));
        assert!(!svg_download_shown(true, false));
    }
}
