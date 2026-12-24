//! Translated from pi-web components/MarkdownBody.tsx, function by function:
//! `isUnifiedPatch`, `markdownDirectionPlugin`'s tree walk, `isBareUrlLink`,
//! `renderFence`'s choice, the `code` component's block/inline decision, the
//! `ol` marker-digit count, the `div`/`a`/`img` decisions, and the component
//! body's block splitting and class list.
//!
//! TODO(untranslated): the React tree itself (`ReactMarkdown`, the
//! `MarkdownLinkContext` provider, `memo`/`useMemo`, `<audio>`/`<video>`/
//! `<img>`, `ImagePreview`, `PreviewFrame` and the `<ol>`/`<table>` elements),
//! and `copyText`'s clipboard write — those are a browser renderer's and the
//! clipboard API's; the decisions they take are below.
//!
//! lib helpers this body calls but that another line's files do not have yet
//! are injected or noted where they are used: `parseUnifiedPatch`
//! (lib/patch.rs), `normalizeDisplayMath`/`markdownUrlTransform`/
//! `isExternalMarkdownHref` (lib/markdown.ts), `resolveLocalFileHref`/
//! `resolveLocalFileLink` (lib/file-links.ts), `encodeFilePathForApi`
//! (lib/file-paths.ts), `isAudioPath`/`isVideoPath` (lib/file-types.ts).

pub const MODULE: &str = "components/MarkdownBody.tsx";
pub const MARKDOWN_BODY_COMPONENT: &str = "MarkdownBody";

/// The Copy button's "Copied" reset.
pub const MARKDOWN_COPY_RESET_MS: u64 = 1500;

/// `normalizeDisplayMath`: lib/markdown.ts's normalizer, injected until that
/// file's Rust translation lands.
pub type NormalizeDisplayMath<'a> = &'a dyn Fn(&str) -> String;

/// True when the fence really holds a unified patch, not prose tagged as diff.
/// The parser is lib/patch.ts's `parseUnifiedPatch`; `true` here is
/// `parseUnifiedPatch(text) !== null`.
pub fn is_unified_patch(text: &str, parses: &dyn Fn(&str) -> bool) -> bool {
    parses(text)
}

// ── The direction plugin (hast) ──

/// The part of hast this file walks: a root, an element, a text node.
#[derive(Clone, Debug, PartialEq)]
pub enum HastNode {
    Root {
        children: Vec<HastNode>,
    },
    Element {
        tag_name: String,
        properties: Vec<(String, HastValue)>,
        children: Vec<HastNode>,
    },
    Text(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum HastValue {
    Text(String),
    List(Vec<String>),
    /// A value the walk does not touch (`dir` it sets itself, or anything else).
    Other,
}

#[allow(dead_code)]
impl HastNode {
    fn element(tag_name: &str, children: Vec<HastNode>) -> Self {
        Self::Element {
            tag_name: tag_name.to_string(),
            properties: Vec::new(),
            children,
        }
    }

    fn text(text: &str) -> Self {
        Self::Text(text.to_string())
    }

    fn properties_mut(&mut self) -> Option<&mut Vec<(String, HastValue)>> {
        match self {
            Self::Element { properties, .. } => Some(properties),
            _ => None,
        }
    }

    fn get(&self, name: &str) -> Option<&HastValue> {
        match self {
            Self::Element { properties, .. } => properties
                .iter()
                .find(|(key, _)| key == name)
                .map(|(_, value)| value),
            _ => None,
        }
    }

    fn set(&mut self, name: &str, value: HastValue) {
        let Some(properties) = self.properties_mut() else {
            return;
        };
        match properties.iter_mut().find(|(key, _)| key == name) {
            Some((_, held)) => *held = value,
            None => properties.push((name.to_string(), value)),
        }
    }

    fn children(&self) -> &[HastNode] {
        match self {
            Self::Root { children } | Self::Element { children, .. } => children,
            Self::Text(_) => &[],
        }
    }
}

/// Each block keeps the browser's first-strong rule (`dir="auto"`, or the CSS
/// `unicode-bidi: plaintext` on prose): code, formulas and bare URLs stay LTR
/// and, as isolates, never decide the surrounding text's direction.
pub fn markdown_direction_plugin(tree: &mut HastNode) {
    match tree {
        HastNode::Root { children } | HastNode::Element { children, .. } => visit(children),
        HastNode::Text(_) => {}
    }
}

fn visit(children: &mut Vec<HastNode>) {
    for child in children.iter_mut() {
        // Read before the mutable split below: `isBareUrlLink(child)` looks at
        // the anchor's children, which the borrow checker cannot hand out while
        // `properties` is borrowed.
        let bare_url = is_bare_url_link(child);
        // `if (child.type !== "element") continue;`
        let HastNode::Element {
            tag_name,
            properties,
            children: grand_children,
        } = child
        else {
            continue;
        };
        if tag_name == "span"
            && matches!(
                properties.iter().find(|(key, _)| key == "className").map(|(_, value)| value),
                Some(HastValue::List(classes)) if classes.iter().any(|class| class == "katex")
            )
        {
            properties.retain(|(key, _)| key != "dir");
            properties.push(("dir".to_string(), HastValue::Text("ltr".to_string())));
            continue;
        }
        visit(grand_children);
        // `if (properties.dir != null) continue;`
        if properties.iter().any(|(key, _)| key == "dir") {
            continue;
        }
        let set_dir = if matches!(tag_name.as_str(), "ol" | "ul" | "blockquote" | "table") {
            Some("auto")
        } else if bare_url {
            Some("ltr")
        } else {
            None
        };
        if let Some(dir) = set_dir {
            properties.push(("dir".to_string(), HastValue::Text(dir.to_string())));
        }
    }
}

/// `isBareUrlLink`: an anchor whose only child is a URL (`scheme://…` or
/// `www.…`).
pub fn is_bare_url_link(node: &HastNode) -> bool {
    let HastNode::Element {
        tag_name, children, ..
    } = node
    else {
        return false;
    };
    if tag_name != "a" || children.len() != 1 {
        return false;
    }
    match &children[0] {
        HastNode::Text(value) => is_bare_url(value),
        _ => false,
    }
}

/// `/^(?:[a-z][a-z0-9+.-]*:\/\/|www\.)\S+$/i`
fn is_bare_url(value: &str) -> bool {
    let lower = value.to_lowercase();
    let rest = if let Some(rest) = lower.strip_prefix("www.") {
        rest
    } else {
        let Some(scheme_end) = lower.find("://") else {
            return false;
        };
        let scheme = &lower[..scheme_end];
        let mut chars = scheme.chars();
        let Some(first) = chars.next() else {
            return false;
        };
        if !first.is_ascii_alphabetic() {
            return false;
        }
        if !chars.all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '+' | '.' | '-')) {
            return false;
        }
        &lower[scheme_end + 3..]
    };
    !rest.is_empty() && !rest.chars().any(|ch| ch.is_whitespace())
}

// ── The fence ──

/// What `renderFence` draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FenceRender {
    Mermaid,
    Svg,
    PlantUml,
    Patch,
    Code,
}

/// A fenced block: a diagram's block for mermaid, svg and plantuml, a patch
/// view for a diff, else a code block. `fence_streaming`: the fence may still
/// grow (no closing line yet, or a streaming block that is not the fence alone).
pub fn render_fence(
    lang: &str,
    code: &str,
    is_streaming: Option<bool>,
    fence_streaming: Option<bool>,
    parses_patch: &dyn Fn(&str) -> bool,
) -> FenceRender {
    let fence_streaming = fence_streaming.unwrap_or(is_streaming.unwrap_or(false));
    if lang == "mermaid" {
        return FenceRender::Mermaid;
    }
    if lang == "svg" {
        return FenceRender::Svg;
    }
    if crate::lib::plantuml::is_plantuml_lang(lang) {
        return FenceRender::PlantUml;
    }
    // A unified patch in a reply gets the view an applied edit gets. A fence the
    // patch parser rejects (prose tagged as diff) stays a code block, and so does
    // one that may still grow: a half-written patch would jump between the two
    // views.
    if (lang == "diff" || lang == "patch")
        && !fence_streaming
        && is_unified_patch(code, parses_patch)
    {
        return FenceRender::Patch;
    }
    FenceRender::Code
}

/// The `code` component's decision: `lang` from the class, whether it is a
/// block, and the code a block draws (one trailing newline dropped).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodeFence {
    pub lang: String,
    pub is_block: bool,
    pub code: String,
}

pub fn code_fence(class_name: Option<&str>, children: &str) -> CodeFence {
    let lang = class_name
        .map(|class_name| class_name.replace("language-", "").to_lowercase())
        .unwrap_or_default();
    let raw = children.to_string();
    let is_block =
        class_name.is_some_and(|class_name| class_name.contains("language-")) || raw.contains('\n');
    let code = if is_block {
        raw.strip_suffix('\n').unwrap_or(&raw).to_string()
    } else {
        raw.clone()
    };
    CodeFence {
        lang,
        is_block,
        code,
    }
}

// ── Links and images ──

/// What the `a` component does with a link.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkRender {
    /// The document reader's own link: no `href`, a click and Enter navigate.
    ReaderNavigate,
    /// An in-page link: `#…` with the fragment jump.
    Fragment,
    /// A local file the viewer opens.
    LocalFile,
    /// Everything else: a new tab.
    External,
}

pub fn link_render(
    href: Option<&str>,
    has_navigate_handler: bool,
    has_open_file: bool,
    is_external: &dyn Fn(&str) -> bool,
    resolves_local_file: &dyn Fn(Option<&str>) -> bool,
) -> LinkRender {
    let Some(href) = href else {
        // No href: a plain anchor (the `#` branch needs one too).
        return LinkRender::External;
    };
    if has_navigate_handler && !is_external(href) {
        // No href: a middle-click or "Open in new tab" would load the path on
        // the app's own URL.
        return LinkRender::ReaderNavigate;
    }
    if href.starts_with('#') {
        // An in-page link: never a second tab of Pi Web.
        return LinkRender::Fragment;
    }
    if has_open_file && resolves_local_file(Some(href)) {
        return LinkRender::LocalFile;
    }
    LinkRender::External
}

/// `handleClick` on a local file link: only the plain left click the user did
/// not modify, and never a target other than `_self`.
pub fn local_file_click_opens(
    default_prevented: bool,
    button: i32,
    shift_key: bool,
    alt_key: bool,
    target: Option<&str>,
) -> bool {
    if !crate::lib::file_links::should_open_local_file_in_app(
        &crate::lib::file_links::LocalFileClickEvent {
            default_prevented,
            button,
            meta_key: false,
            ctrl_key: false,
            shift_key,
            alt_key,
        },
    ) {
        return false;
    }
    match target {
        Some(target) if target != "_self" => false,
        _ => true,
    }
}

/// What `MarkdownImage` draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageRender {
    Audio,
    Video,
    /// An `<img>`, wrapped in the preview unless it sits inside a link.
    Image,
}

pub fn image_render(
    media_path: &str,
    inside_link: bool,
    has_source: bool,
    is_audio: &dyn Fn(&str) -> bool,
    is_video: &dyn Fn(&str) -> bool,
) -> ImageRender {
    if is_audio(media_path) {
        return ImageRender::Audio;
    }
    if is_video(media_path) {
        return ImageRender::Video;
    }
    let _ = (inside_link, has_source);
    ImageRender::Image
}

/// An image's preview wraps it unless it is inside a link or has no source.
pub fn image_uses_preview(inside_link: bool, has_source: bool) -> bool {
    has_source && !inside_link
}

/// The path an image's media plays or shows: the resolved file, else the href
/// without its query or fragment.
pub fn image_media_path(file_path: Option<&str>, href: Option<&str>) -> String {
    if let Some(file_path) = file_path {
        return file_path.to_string();
    }
    match href {
        Some(href) => href.split(['?', '#']).next().unwrap_or("").to_string(),
        None => String::new(),
    }
}

/// The audio/video element's attributes.
pub const MEDIA_CONTROLS: bool = true;
pub const MEDIA_PRELOAD: &str = "metadata";
pub const IMAGE_LOADING: &str = "lazy";

// ── Ordered lists ──

/// `String(Math.abs((start ?? 1) + Math.max(items, 1) - 1)).length`: how many
/// digits the last marker can take.
pub fn ol_marker_digits(start: Option<i64>, items: usize) -> usize {
    let last = (start.unwrap_or(1) + items.max(1) as i64 - 1).unsigned_abs();
    last.to_string().len()
}

/// `Math.max(digits, 2)`: the custom property the list is padded by.
pub fn ol_marker_digits_property(start: Option<i64>, items: usize) -> usize {
    ol_marker_digits(start, items).max(2)
}

/// The `ol` component's item count: the element children that are `li`.
pub fn ol_items(node: &HastNode) -> usize {
    node.children()
        .iter()
        .filter(|child| matches!(child, HastNode::Element { tag_name, .. } if tag_name == "li"))
        .count()
}

// ── The component body ──

/// The remark plugin set a block parses with: a custom message's text layout,
/// the user's line breaks, or the plain set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemarkSet {
    TextLayout,
    User,
    Markdown,
}

pub fn remark_set(keep_text_layout: bool, keep_line_breaks: bool) -> RemarkSet {
    if keep_text_layout {
        RemarkSet::TextLayout
    } else if keep_line_breaks {
        RemarkSet::User
    } else {
        RemarkSet::Markdown
    }
}

/// Which `urlTransform` a block uses: the app's own when files are not opened,
/// else the markdown one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UrlTransform {
    Markdown,
    App,
}

pub fn url_transform(has_open_file: bool) -> UrlTransform {
    if has_open_file {
        UrlTransform::Markdown
    } else {
        UrlTransform::App
    }
}

/// Which rehype plugin list a block uses: the document reader's, or the chat's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RehypeSet {
    Document,
    Chat,
}

pub fn rehype_set(has_navigate_handler: bool) -> RehypeSet {
    if has_navigate_handler {
        RehypeSet::Document
    } else {
        RehypeSet::Chat
    }
}

/// The block list to render: a streaming reply is split at its block
/// boundaries, so its finished blocks keep their parse; a finished message is
/// one block.
pub fn markdown_blocks(markdown: &str, is_streaming: bool) -> Vec<String> {
    if is_streaming {
        crate::lib::markdown_blocks::split_markdown_blocks(markdown)
    } else {
        vec![markdown.to_string()]
    }
}

/// What a block is: a fence (parsed on its own while streaming) or markdown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlockRender {
    Fence {
        lang: String,
        code: String,
        /// The fence may still grow: no closing line yet.
        open: bool,
    },
    Markdown,
}

/// While streaming, a block that is only a code fence skips the markdown parser:
/// a long fence grows every chunk, and parsing all of it again each time was
/// most of a streamed reply's work.
pub fn block_render(block: &str, is_streaming: bool) -> BlockRender {
    if !is_streaming {
        return BlockRender::Markdown;
    }
    match crate::lib::markdown_blocks::parse_fence_block(block) {
        Some(fence) => BlockRender::Fence {
            lang: fence.lang,
            code: fence.code,
            open: !fence.closed,
        },
        None => BlockRender::Markdown,
    }
}

/// The container's class list: `markdown-body markdown-bidi` plus the caller's
/// own, empty names dropped.
pub fn markdown_body_class(class_name: Option<&str>) -> String {
    ["markdown-body", "markdown-bidi"]
        .into_iter()
        .chain(std::iter::once(class_name.unwrap_or("")))
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// The wrappers and classes the previews draw their frames with.
pub const MARKDOWN_IMAGE_CLASS: &str = "markdown-image";
pub const MARKDOWN_CODE_ACTION_CLASS: &str = "markdown-code-action";
pub const MARKDOWN_MATH_COPY_CLASS: &str = "markdown-code-action markdown-math-copy";
pub const MARKDOWN_MATH_DISPLAY_CLASS: &str = "markdown-math-display";
pub const MARKDOWN_TABLE_FRAME_CLASS: &str = "markdown-table-frame";
pub const MARKDOWN_TABLE_WRAP_CLASS: &str = "markdown-table-wrap";
pub const MARKDOWN_INLINE_CODE_CLASS: &str = "markdown-inline-code";

/// The `div` component: a display formula's wrapper (a `dataMathSource`
/// property) or a plain div.
pub fn div_math_source(node: Option<&HastNode>) -> Option<String> {
    let node = node?;
    match node.get("dataMathSource") {
        Some(HastValue::Text(source)) => Some(source.clone()),
        _ => None,
    }
}

/// The Copy button's two labels: `i18n.copied` once copied, else `i18n.copy`.
pub fn copy_label(copied: bool) -> &'static str {
    if copied {
        "i18n.copied"
    } else {
        "i18n.copy"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn element(tag_name: &str, children: Vec<HastNode>) -> HastNode {
        HastNode::element(tag_name, children)
    }

    fn with_class(tag_name: &str, class: &str, children: Vec<HastNode>) -> HastNode {
        HastNode::Element {
            tag_name: tag_name.to_string(),
            properties: vec![(
                "className".to_string(),
                HastValue::List(vec![class.to_string()]),
            )],
            children,
        }
    }

    #[test]
    fn module_and_reset_match_source() {
        assert_eq!(MARKDOWN_BODY_COMPONENT, "MarkdownBody");
        assert_eq!(MARKDOWN_COPY_RESET_MS, 1500);
        assert_eq!(MEDIA_PRELOAD, "metadata");
        assert_eq!(IMAGE_LOADING, "lazy");
    }

    #[test]
    fn a_bare_url_link_is_an_anchor_around_a_url() {
        assert!(is_bare_url_link(&element(
            "a",
            vec![HastNode::text("https://example.com/x")]
        )));
        assert!(is_bare_url_link(&element(
            "a",
            vec![HastNode::text("www.example.com")]
        )));
        // Two children, another tag, or prose: no.
        assert!(!is_bare_url_link(&element(
            "a",
            vec![HastNode::text("www.example.com"), HastNode::text("!")]
        )));
        assert!(!is_bare_url_link(&element(
            "em",
            vec![HastNode::text("www.example.com")]
        )));
        assert!(!is_bare_url_link(&element(
            "a",
            vec![HastNode::text("see www.example.com")]
        )));
        assert!(!is_bare_url_link(&element(
            "a",
            vec![HastNode::text("1nvalid://x")]
        )));
    }

    #[test]
    fn the_direction_plugin_sets_dirs_like_the_source() {
        let mut tree = HastNode::Root {
            children: vec![
                with_class("span", "katex", vec![]),
                element("ul", vec![element("li", vec![])]),
                element("blockquote", vec![]),
                element("table", vec![]),
                element("a", vec![HastNode::text("https://example.com")]),
                element("p", vec![]),
            ],
        };
        markdown_direction_plugin(&mut tree);
        let children = tree.children();
        assert_eq!(children[0].get("dir"), Some(&HastValue::Text("ltr".into())));
        assert_eq!(
            children[1].get("dir"),
            Some(&HastValue::Text("auto".into()))
        );
        assert_eq!(
            children[2].get("dir"),
            Some(&HastValue::Text("auto".into()))
        );
        assert_eq!(
            children[3].get("dir"),
            Some(&HastValue::Text("auto".into()))
        );
        assert_eq!(children[4].get("dir"), Some(&HastValue::Text("ltr".into())));
        // Prose keeps the browser's rule.
        assert_eq!(children[5].get("dir"), None);
    }

    #[test]
    fn a_dir_the_node_already_has_is_kept() {
        let mut link = element("a", vec![HastNode::text("https://example.com")]);
        link.set("dir", HastValue::Text("rtl".into()));
        let mut tree = HastNode::Root {
            children: vec![link],
        };
        markdown_direction_plugin(&mut tree);
        assert_eq!(
            tree.children()[0].get("dir"),
            Some(&HastValue::Text("rtl".into()))
        );
    }

    #[test]
    fn the_direction_plugin_walks_into_children() {
        let mut tree = HastNode::Root {
            children: vec![element("div", vec![element("ul", vec![])])],
        };
        markdown_direction_plugin(&mut tree);
        let HastNode::Element { children, .. } = &tree.children()[0] else {
            panic!()
        };
        assert_eq!(
            children[0].get("dir"),
            Some(&HastValue::Text("auto".into()))
        );
    }

    #[test]
    fn fences_choose_their_block() {
        let no_patch = |_: &str| false;
        assert_eq!(
            render_fence("mermaid", "x", None, None, &no_patch),
            FenceRender::Mermaid
        );
        assert_eq!(
            render_fence("svg", "x", None, None, &no_patch),
            FenceRender::Svg
        );
        assert_eq!(
            render_fence("plantuml", "x", None, None, &no_patch),
            FenceRender::PlantUml
        );
        assert_eq!(
            render_fence("puml", "x", None, None, &no_patch),
            FenceRender::PlantUml
        );
        assert_eq!(
            render_fence("rust", "x", None, None, &no_patch),
            FenceRender::Code
        );
        let yes_patch = |_: &str| true;
        assert_eq!(
            render_fence("diff", "x", None, None, &yes_patch),
            FenceRender::Patch
        );
        assert_eq!(
            render_fence("patch", "x", Some(false), None, &yes_patch),
            FenceRender::Patch
        );
        // A growing fence stays a code block.
        assert_eq!(
            render_fence("diff", "x", None, Some(true), &yes_patch),
            FenceRender::Code
        );
        assert_eq!(
            render_fence("diff", "x", Some(true), None, &yes_patch),
            FenceRender::Code
        );
        // A fence the parser rejects stays a code block.
        assert_eq!(
            render_fence("diff", "x", None, None, &no_patch),
            FenceRender::Code
        );
    }

    #[test]
    fn the_code_component_decides_block_or_inline() {
        let block = code_fence(Some("language-Rust"), "fn main() {}\n");
        assert!(block.is_block);
        assert_eq!(block.lang, "rust");
        assert_eq!(block.code, "fn main() {}");
        // A newline without a class is still a block.
        let block = code_fence(None, "a\nb");
        assert!(block.is_block);
        assert_eq!(block.code, "a\nb");
        // Inline: no class, no newline.
        let inline = code_fence(None, "x");
        assert!(!inline.is_block);
        assert_eq!(inline.lang, "");
        assert_eq!(inline.code, "x");
    }

    #[test]
    fn links_choose_their_render() {
        let not_external = |_: &str| false;
        let external = |href: &str| href.starts_with("https://");
        let no_file = |_: Option<&str>| false;
        let some_file = |_: Option<&str>| true;
        assert_eq!(
            link_render(Some("./a.md"), true, false, &not_external, &no_file),
            LinkRender::ReaderNavigate
        );
        assert_eq!(
            link_render(Some("https://x"), true, false, &external, &no_file),
            LinkRender::External
        );
        assert_eq!(
            link_render(Some("#heading"), false, false, &not_external, &no_file),
            LinkRender::Fragment
        );
        assert_eq!(
            link_render(Some("./a.rs"), false, true, &not_external, &some_file),
            LinkRender::LocalFile
        );
        assert_eq!(
            link_render(Some("./a.rs"), false, false, &not_external, &some_file),
            LinkRender::External
        );
        assert_eq!(
            link_render(None, true, true, &not_external, &some_file),
            LinkRender::External
        );
    }

    #[test]
    fn a_local_file_click_opens_only_the_plain_left_click() {
        assert!(local_file_click_opens(false, 0, false, false, None));
        assert!(local_file_click_opens(
            false,
            0,
            false,
            false,
            Some("_self")
        ));
        assert!(!local_file_click_opens(
            false,
            0,
            false,
            false,
            Some("_blank")
        ));
        assert!(!local_file_click_opens(false, 1, false, false, None));
        assert!(!local_file_click_opens(true, 0, false, false, None));
        assert!(!local_file_click_opens(false, 0, true, false, None));
        assert!(!local_file_click_opens(false, 0, false, true, None));
    }

    #[test]
    fn images_choose_audio_video_or_image() {
        let no = |_: &str| false;
        let audio = |path: &str| path.ends_with(".wav");
        let video = |path: &str| path.ends_with(".mp4");
        assert_eq!(
            image_render("take.wav", false, true, &audio, &video),
            ImageRender::Audio
        );
        assert_eq!(
            image_render("clip.mp4", false, true, &audio, &video),
            ImageRender::Video
        );
        assert_eq!(
            image_render("a.png", false, true, &audio, &video),
            ImageRender::Image
        );
        assert_eq!(
            image_render("a.png", true, true, &no, &no),
            ImageRender::Image
        );
    }

    #[test]
    fn an_image_in_a_link_or_without_a_source_gets_no_preview() {
        assert!(image_uses_preview(false, true));
        assert!(!image_uses_preview(true, true));
        assert!(!image_uses_preview(false, false));
    }

    #[test]
    fn the_media_path_is_the_file_or_the_bare_href() {
        assert_eq!(
            image_media_path(Some("/w/take.wav"), Some("take.wav")),
            "/w/take.wav"
        );
        assert_eq!(image_media_path(None, Some("take.wav?v=1#t=2")), "take.wav");
        assert_eq!(image_media_path(None, Some("a.png#frag")), "a.png");
        assert_eq!(image_media_path(None, None), "");
    }

    #[test]
    fn ordered_list_digits_match_source() {
        assert_eq!(ol_marker_digits(None, 0), 1);
        assert_eq!(ol_marker_digits(Some(1), 1), 1);
        // The last number decides: `9 + max(items, 1) - 1`.
        assert_eq!(ol_marker_digits(Some(9), 2), 2);
        assert_eq!(ol_marker_digits(Some(9), 3), 2);
        assert_eq!(ol_marker_digits(Some(1), 10), 2);
        assert_eq!(ol_marker_digits(Some(1), 100), 3);
        // The property never goes below two.
        assert_eq!(ol_marker_digits_property(Some(1), 1), 2);
        assert_eq!(ol_marker_digits_property(Some(1), 100), 3);
    }

    #[test]
    fn ordered_list_items_count_the_li_children() {
        let list = element(
            "ol",
            vec![
                element("li", vec![]),
                element("p", vec![]),
                element("li", vec![]),
            ],
        );
        assert_eq!(ol_items(&list), 2);
        assert_eq!(ol_items(&HastNode::Root { children: vec![] }), 0);
    }

    #[test]
    fn the_plugin_and_transform_sets_follow_the_props() {
        assert_eq!(remark_set(true, true), RemarkSet::TextLayout);
        assert_eq!(remark_set(false, true), RemarkSet::User);
        assert_eq!(remark_set(false, false), RemarkSet::Markdown);
        assert_eq!(url_transform(true), UrlTransform::Markdown);
        assert_eq!(url_transform(false), UrlTransform::App);
        assert_eq!(rehype_set(true), RehypeSet::Document);
        assert_eq!(rehype_set(false), RehypeSet::Chat);
    }

    #[test]
    fn a_finished_message_is_one_block() {
        let markdown = "# A\n\npara\n\n```rust\ncode\n```\n";
        assert_eq!(markdown_blocks(markdown, false), vec![markdown.to_string()]);
        let streaming = markdown_blocks(markdown, true);
        assert!(streaming.len() > 1);
    }

    #[test]
    fn a_streaming_fence_block_skips_the_parser() {
        let block = block_render("```rust\nfn main() {}\n```", true);
        match block {
            BlockRender::Fence { lang, code, open } => {
                assert_eq!(lang, "rust");
                assert!(code.contains("fn main"));
                assert!(!open);
            }
            other => panic!("expected a fence, got {other:?}"),
        }
        // A fence with no closing line may still grow.
        match block_render("```rust\nfn main() {}", true) {
            BlockRender::Fence { open, .. } => assert!(open),
            other => panic!("expected a fence, got {other:?}"),
        }
        assert_eq!(
            block_render("```rust\nx\n```", false),
            BlockRender::Markdown
        );
        assert_eq!(block_render("plain prose", true), BlockRender::Markdown);
    }

    #[test]
    fn the_class_list_drops_empty_names() {
        assert_eq!(markdown_body_class(None), "markdown-body markdown-bidi");
        assert_eq!(
            markdown_body_class(Some("my-message")),
            "markdown-body markdown-bidi my-message"
        );
        assert_eq!(markdown_body_class(Some("")), "markdown-body markdown-bidi");
    }

    #[test]
    fn a_math_div_is_recognized_by_its_source() {
        let mut node = element("div", vec![]);
        node.set("dataMathSource", HastValue::Text("x^2".into()));
        assert_eq!(div_math_source(Some(&node)).as_deref(), Some("x^2"));
        assert_eq!(div_math_source(Some(&element("div", vec![]))), None);
        assert_eq!(div_math_source(None), None);
    }

    #[test]
    fn the_copy_label_flips() {
        assert_eq!(copy_label(false), "i18n.copy");
        assert_eq!(copy_label(true), "i18n.copied");
        assert!(crate::lib::lib_i18n_messages_en::message(copy_label(true)).is_some());
    }

    #[test]
    fn a_patch_fence_asks_the_parser() {
        assert!(is_unified_patch("--- a\n+++ b\n", &|text| text.starts_with("---")));
        assert!(!is_unified_patch("prose", &|_| false));
    }
}
