//! Translated from pi-web components/MermaidBlock.tsx.
//!
//! A ```mermaid fence: its source as a highlighted code block, or the diagram
//! mermaid renders in the browser once the preview is turned on and the fence
//! has stopped streaming. Also the header, the toggle, the SVG download button
//! and the zoom viewer that every previewed fence shares.
//!
//! Done(interaction-depth): MermaidBlock/CodeBlock/PreviewFrame/DiagramZoomDialog
//! the React trees, `import("mermaid")` and its `initialize`/`parse`/`render`,
//! Prism (`react-syntax-highlighter`, `usePrismLanguage`, `waitForHighlight`,
//! `takeHighlightBudget`), the `<dialog>` element, `XMLSerializer` and the
//! download link. What is translated: the cache and its key, the render state
//! machine, the preview and toggle decisions, the zoom steps, the streaming
//! chunking, the copy state and every message.

use std::collections::HashMap;

use crate::lib::lib_i18n_messages_en::message;

/// The viewer's zoom: steps of a quarter, from half to triple size.
pub const ZOOM_STEP: f32 = 0.25;
pub const ZOOM_MIN: f32 = 0.5;
pub const ZOOM_MAX: f32 = 3.0;
/// How many rendered diagrams the cache keeps.
pub const MERMAID_SVG_CACHE_LIMIT: usize = 64;
/// Lines per piece of a streaming fence.
pub const STREAM_CHUNK_LINES: usize = 64;
/// The icons in the viewer's toolbar.
pub const MERMAID_ICON_SIZE: f32 = 13.0;
/// The code block's text.
pub const MERMAID_FONT_SIZE: f32 = 12.5;
pub const MERMAID_LINE_HEIGHT: f32 = 1.62;
pub const MERMAID_PADDING: &str = "11px 13px";
/// How long "Copied" stays.
pub const COPIED_MS: u64 = 1_500;
/// The downloaded file's name and type.
pub const MERMAID_FILE_NAME: &str = "mermaid-diagram.svg";
pub const SVG_MIME: &str = "image/svg+xml;charset=utf-8";

/// The messages.
pub const SHOW_SOURCE_KEY: &str = "i18n.showMermaidSource";
pub const PREVIEW_KEY: &str = "i18n.previewMermaid";
pub const OPEN_VIEWER_KEY: &str = "i18n.openMermaidViewer";
pub const DIAGRAM_KEY: &str = "i18n.mermaidDiagram";
pub const VIEWER_KEY: &str = "i18n.mermaidViewer";
pub const INVALID_KEY: &str = "i18n.invalidMermaid";
pub const RENDERING_KEY: &str = "i18n.renderingMermaid";
pub const PREVIEW_AFTER_STREAMING_KEY: &str = "i18n.previewAfterStreaming";
pub const SOURCE_KEY: &str = "i18n.source";
pub const PREVIEW_LABEL_KEY: &str = "i18n.preview";
pub const DOWNLOAD_KEY: &str = "i18n.downloadFile";
pub const ZOOM_OUT_KEY: &str = "i18n.zoomOut";
pub const ZOOM_IN_KEY: &str = "i18n.zoomIn";
pub const FIT_KEY: &str = "i18n.fitToWidth";
pub const CLOSE_KEY: &str = "i18n.close";
pub const COPIED_KEY: &str = "i18n.copied";
pub const COPY_KEY: &str = "i18n.copy";
/// The classes the blocks share.
pub const CODE_BLOCK_CLASS: &str = "markdown-code-block";
pub const CODE_HEADER_CLASS: &str = "markdown-code-header";
pub const CODE_LANG_CLASS: &str = "markdown-code-lang";
pub const CODE_ACTIONS_CLASS: &str = "markdown-code-actions";
pub const CODE_ACTION_CLASS: &str = "markdown-code-action";
pub const CODE_ACTION_ACTIVE_CLASS: &str = "markdown-code-action is-active";
pub const MERMAID_BLOCK_CLASS: &str = "mermaid-block";
pub const MERMAID_PREVIEW_BUTTON_CLASS: &str = "mermaid-block mermaid-preview-button";
pub const MERMAID_LOADING_CLASS: &str = "mermaid-block mermaid-block-loading";
pub const MERMAID_ERROR_CLASS: &str = "mermaid-block mermaid-block-error";
pub const ZOOM_DIALOG_CLASS: &str = "mermaid-zoom-dialog";
pub const ZOOM_CANVAS_CLASS: &str = "mermaid-zoom-canvas";
pub const ZOOM_VIEWPORT_CLASS: &str = "mermaid-zoom-viewport";
pub const STREAM_CHUNK_CLASS: &str = "markdown-code-stream-chunk";
pub const STREAM_FROZEN_CHUNK_CLASS: &str = "markdown-code-stream-chunk is-frozen";

/// `mermaidSvgCacheKey`: theme plus source.
pub fn mermaid_svg_cache_key(is_dark: bool, code: &str) -> String {
    format!("{}\n{}", if is_dark { "dark" } else { "light" }, code)
}

/// `mermaidSvgCache`: keyed by theme and source, oldest evicted past the limit;
/// setting a key again makes it the newest.
#[derive(Debug, Default)]
pub struct MermaidSvgCache {
    entries: HashMap<String, String>,
    /// The keys in insertion order.
    order: Vec<String>,
}

impl MermaidSvgCache {
    pub fn new() -> Self {
        MermaidSvgCache { entries: HashMap::new(), order: Vec::new() }
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries.get(key).map(String::as_str)
    }

    /// `cacheMermaidSvg`.
    pub fn cache(&mut self, key: &str, svg: &str) {
        if self.entries.contains_key(key) {
            self.order.retain(|existing| existing != key);
        }
        self.entries.insert(key.to_string(), svg.to_string());
        self.order.push(key.to_string());
        if self.entries.len() > MERMAID_SVG_CACHE_LIMIT {
            if let Some(oldest) = self.order.first().cloned() {
                self.entries.remove(&oldest);
                self.order.remove(0);
            }
        }
    }

    /// `clearMermaidSvgCache`.
    pub fn clear(&mut self) {
        self.entries.clear();
        self.order.clear();
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// `RenderState`: what the block holds for one key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenderState {
    Loading { key: String },
    Error { key: String },
    Ready { key: String, svg: String },
}

impl RenderState {
    pub fn key(&self) -> &str {
        match self {
            RenderState::Loading { key } => key,
            RenderState::Error { key } => key,
            RenderState::Ready { key, .. } => key,
        }
    }

    /// The state's class when it is not ready.
    pub fn class(&self) -> Option<&'static str> {
        match self {
            RenderState::Error { .. } => Some(MERMAID_ERROR_CLASS),
            RenderState::Loading { .. } => Some(MERMAID_LOADING_CLASS),
            RenderState::Ready { .. } => None,
        }
    }
}

/// `MermaidBlock`'s state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MermaidBlockState {
    pub code: String,
    pub is_streaming: bool,
    pub is_dark: bool,
    /// `showPreview`, which starts from `defaultPreview`.
    pub show_preview: bool,
    pub render_state: Option<RenderState>,
    pub zoom_open: bool,
}

impl MermaidBlockState {
    /// Mount: the preview is on when the fence asked for it, and a cached
    /// diagram is shown at once.
    pub fn mount(code: &str, is_streaming: bool, is_dark: bool, default_preview: bool, cache: &MermaidSvgCache) -> Self {
        let key = mermaid_svg_cache_key(is_dark, code);
        let cached = cache.get(&key).map(str::to_string);
        MermaidBlockState {
            code: code.to_string(),
            is_streaming,
            is_dark,
            show_preview: default_preview,
            render_state: cached.map(|svg| RenderState::Ready { key, svg }),
            zoom_open: false,
        }
    }

    pub fn key(&self) -> String {
        mermaid_svg_cache_key(self.is_dark, &self.code)
    }

    /// `previewVisible = showPreview && !isStreaming`.
    pub fn preview_visible(&self) -> bool {
        self.show_preview && !self.is_streaming
    }

    /// `onToggle`: `setShowPreview(v => !v)`.
    pub fn toggle(&mut self) {
        self.show_preview = !self.show_preview;
    }

    /// The effect: a cached diagram is shown without rendering; otherwise the
    /// state becomes loading and a render is asked for.
    pub fn begin_render(&mut self, cache: &MermaidSvgCache) -> bool {
        if !self.preview_visible() {
            return false;
        }
        let key = self.key();
        if let Some(hit) = cache.get(&key) {
            let same = matches!(&self.render_state, Some(RenderState::Ready { key: held, svg }) if *held == key && svg == hit);
            if !same {
                self.render_state = Some(RenderState::Ready { key, svg: hit.to_string() });
            }
            return false;
        }
        self.render_state = Some(RenderState::Loading { key });
        true
    }

    /// The render's answer: an SVG, or a failure; a cancelled effect ignores it.
    pub fn apply_render(&mut self, cancelled: bool, answer: Result<String, ()>, cache: &mut MermaidSvgCache) {
        if cancelled {
            return;
        }
        let key = self.key();
        self.render_state = Some(match answer {
            Ok(svg) => {
                cache.cache(&key, &svg);
                RenderState::Ready { key, svg }
            }
            Err(()) => RenderState::Error { key },
        });
    }

    /// `readySvg`: the cached one, else this key's rendered one.
    pub fn ready_svg(&self, cache: &MermaidSvgCache) -> Option<String> {
        if !self.preview_visible() {
            return None;
        }
        let key = self.key();
        if let Some(hit) = cache.get(&key) {
            return Some(hit.to_string());
        }
        match &self.render_state {
            Some(RenderState::Ready { key: held, svg }) if *held == key => Some(svg.clone()),
            _ => None,
        }
    }

    /// What the preview area draws.
    pub fn body(&self, cache: &MermaidSvgCache) -> MermaidBody {
        if self.ready_svg(cache).is_some() {
            return if self.zoom_open { MermaidBody::Zoomed } else { MermaidBody::Preview };
        }
        match &self.render_state {
            Some(RenderState::Error { key }) if *key == self.key() => MermaidBody::Error,
            _ => MermaidBody::Loading,
        }
    }

    /// The toggle's title.
    pub fn toggle_title_key(&self) -> &'static str {
        if self.preview_visible() {
            SHOW_SOURCE_KEY
        } else {
            PREVIEW_KEY
        }
    }

    /// Whether the download button shows: only with a rendered diagram.
    pub fn shows_download(&self, cache: &MermaidSvgCache) -> bool {
        self.ready_svg(cache).is_some()
    }

    pub fn open_zoom(&mut self) {
        self.zoom_open = true;
    }

    pub fn close_zoom(&mut self) {
        self.zoom_open = false;
    }
}

/// What the preview area draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MermaidBody {
    /// The button holding the SVG, which opens the viewer.
    Preview,
    /// The viewer's copy of it.
    Zoomed,
    /// "Invalid Mermaid diagram".
    Error,
    /// An empty box named "Rendering Mermaid diagram".
    Loading,
}

/// The toggle button's props.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreviewToggle {
    pub label: String,
    pub title: String,
    pub disabled: bool,
    pub class: &'static str,
}

/// `PreviewToggleButton`.
pub fn preview_toggle(is_streaming: bool, preview_visible: bool, title: &str, preview_label: Option<&str>) -> PreviewToggle {
    let text = |key: &str| message(key).unwrap_or(key).to_string();
    PreviewToggle {
        label: if preview_visible { text(SOURCE_KEY) } else { preview_label.map(str::to_string).unwrap_or_else(|| text(PREVIEW_LABEL_KEY)) },
        title: if is_streaming { text(PREVIEW_AFTER_STREAMING_KEY) } else { title.to_string() },
        disabled: is_streaming,
        class: if preview_visible { CODE_ACTION_ACTIVE_CLASS } else { CODE_ACTION_CLASS },
    }
}

/// `SvgDownloadButton`: "SVG", named "Download file (SVG)".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SvgDownloadButton {
    pub text: &'static str,
    pub title: String,
    pub class: &'static str,
}

pub fn svg_download_button() -> SvgDownloadButton {
    let name = format!("{} (SVG)", message(DOWNLOAD_KEY).unwrap_or(DOWNLOAD_KEY));
    SvgDownloadButton { text: "SVG", title: name, class: CODE_ACTION_CLASS }
}

/// `PreviewFrame`'s markup: the language in the header, the actions beside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreviewFrame {
    pub class: &'static str,
    pub dir: &'static str,
    pub header_class: &'static str,
    pub lang: String,
    pub lang_class: &'static str,
    pub actions_class: &'static str,
}

pub fn preview_frame(lang: &str) -> PreviewFrame {
    PreviewFrame {
        class: CODE_BLOCK_CLASS,
        dir: "ltr",
        header_class: CODE_HEADER_CLASS,
        lang: lang.to_string(),
        lang_class: CODE_LANG_CLASS,
        actions_class: CODE_ACTIONS_CLASS,
    }
}

/// `DiagramZoomDialog`'s state: the zoom, and whether Escape closes it.
#[derive(Debug, Clone, PartialEq)]
pub struct ZoomDialogState {
    pub zoom: f32,
}

impl Default for ZoomDialogState {
    fn default() -> Self {
        ZoomDialogState { zoom: 1.0 }
    }
}

impl ZoomDialogState {
    /// `Math.max(ZOOM_MIN, value - ZOOM_STEP)`.
    pub fn zoom_out(&mut self) {
        self.zoom = ZOOM_MIN.max(self.zoom - ZOOM_STEP);
    }

    /// `Math.min(ZOOM_MAX, value + ZOOM_STEP)`.
    pub fn zoom_in(&mut self) {
        self.zoom = ZOOM_MAX.min(self.zoom + ZOOM_STEP);
    }

    /// "Fit to width": back to 1.
    pub fn fit(&mut self) {
        self.zoom = 1.0;
    }

    pub fn zoom_out_disabled(&self) -> bool {
        self.zoom <= ZOOM_MIN
    }

    pub fn zoom_in_disabled(&self) -> bool {
        self.zoom >= ZOOM_MAX
    }

    /// `Math.round(zoom * 100)` with a per cent sign.
    pub fn percent_label(&self) -> String {
        format!("{}%", (self.zoom * 100.0).round() as i64)
    }

    /// The canvas' width: `zoom * 100` per cent.
    pub fn canvas_width(&self) -> String {
        format!("{}%", self.zoom * 100.0)
    }

    /// Escape and `cancel` both prevent the default and close.
    pub fn key(&self, key: &str) -> ZoomDialogKey {
        if key == "Escape" {
            ZoomDialogKey::Close
        } else {
            ZoomDialogKey::None
        }
    }

    /// A click on the viewport itself (not on the canvas) closes it.
    pub fn viewport_click(&self, target_is_viewport: bool) -> ZoomDialogKey {
        if target_is_viewport {
            ZoomDialogKey::Close
        } else {
            ZoomDialogKey::None
        }
    }

    /// The dialog's class and label.
    pub fn dialog_class() -> &'static str {
        ZOOM_DIALOG_CLASS
    }

    /// The body's overflow is set to `hidden` while the dialog is open, and
    /// restored on close.
    pub fn body_overflow(open: bool) -> &'static str {
        if open {
            "hidden"
        } else {
            ""
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZoomDialogKey {
    None,
    Close,
}

/// `CodeBlock`'s state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeBlockState {
    pub code: String,
    pub lang: String,
    pub is_streaming: bool,
    pub copied: bool,
    /// Highlighted rather than drawn as plain `text`: only once its language is
    /// loaded, its code fits the highlight budget, and it is not streaming.
    pub highlighted: bool,
    /// `usePrismLanguage(lang)`: the language's module has loaded.
    pub language_ready: bool,
}

impl CodeBlockState {
    /// Mount: `!isStreaming && prismLanguageReady(lang) && takeHighlightBudget(length)`.
    pub fn mount(code: &str, lang: &str, is_streaming: bool, language_ready: bool, budget_taken: bool) -> Self {
        CodeBlockState {
            code: code.to_string(),
            lang: lang.to_string(),
            is_streaming,
            copied: false,
            highlighted: !is_streaming && language_ready && budget_taken,
            language_ready,
        }
    }

    /// The header's language: `lang || "text"`.
    pub fn lang_label(&self) -> &str {
        if self.lang.is_empty() {
            "text"
        } else {
            self.lang.as_str()
        }
    }

    /// The language the highlighter is asked for.
    pub fn highlight_language(&self) -> &str {
        if self.highlighted {
            self.lang_label()
        } else {
            "text"
        }
    }

    /// The effect: a finished block that is not highlighted yet waits for an
    /// idle slice once its language is loaded.
    pub fn waits_for_highlight(&self) -> bool {
        !self.is_streaming && !self.highlighted && self.language_ready
    }

    pub fn set_highlighted(&mut self) {
        self.highlighted = true;
    }

    /// The copy button: a refused copy is silent — no "Copied".
    pub fn copy_succeeded(&mut self) {
        self.copied = true;
    }

    /// After `COPIED_MS`.
    pub fn copied_expired(&mut self) {
        self.copied = false;
    }

    pub fn copy_label(&self) -> String {
        let key = if self.copied { COPIED_KEY } else { COPY_KEY };
        message(key).unwrap_or(key).to_string()
    }
}

/// `StreamingCodeChunks`: the text in pieces of `STREAM_CHUNK_LINES` lines. The
/// newline between pieces is the block break itself, so it is left out of the
/// text: a copied selection would otherwise get a blank line at every piece.
pub fn streaming_code_chunks(code: &str) -> Vec<String> {
    let mut pieces = Vec::new();
    let mut start = 0usize;
    let mut lines = 0usize;
    let bytes = code.as_bytes();
    let mut index = 0usize;
    while index < bytes.len() {
        if bytes[index] == b'\n' {
            lines += 1;
            if lines == STREAM_CHUNK_LINES {
                pieces.push(code[start..index].to_string());
                start = index + 1;
                lines = 0;
            }
        }
        index += 1;
    }
    pieces.push(code[start..].to_string());
    pieces
}

/// `downloadSvgFile`: the file's name and type.
pub fn svg_download(xml: &str) -> (String, &'static str) {
    (xml.to_string(), SVG_MIME)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mermaid_block_matches_source() {
        assert_eq!(ZOOM_STEP, 0.25);
        assert_eq!(ZOOM_MIN, 0.5);
        assert_eq!(ZOOM_MAX, 3.0);
        assert_eq!(MERMAID_SVG_CACHE_LIMIT, 64);
        assert_eq!(STREAM_CHUNK_LINES, 64);
        assert_eq!(MERMAID_ICON_SIZE, 13.0);
        assert_eq!(MERMAID_FONT_SIZE, 12.5);
        assert_eq!(COPIED_MS, 1_500);
        assert_eq!(MERMAID_FILE_NAME, "mermaid-diagram.svg");
        assert_eq!(SVG_MIME, "image/svg+xml;charset=utf-8");
    }

    #[test]
    fn the_cache_key_is_theme_and_source() {
        assert_eq!(mermaid_svg_cache_key(true, "graph TD"), "dark\ngraph TD");
        assert_eq!(mermaid_svg_cache_key(false, "graph TD"), "light\ngraph TD");
    }

    #[test]
    fn the_cache_evicts_the_oldest_and_refreshes_a_hit() {
        let mut cache = MermaidSvgCache::new();
        cache.cache("a", "<svg>a</svg>");
        cache.cache("b", "<svg>b</svg>");
        assert_eq!(cache.get("a"), Some("<svg>a</svg>"));
        assert_eq!(cache.get("z"), None);
        // Setting a key again makes it the newest.
        cache.cache("a", "<svg>a2</svg>");
        assert_eq!(cache.get("a"), Some("<svg>a2</svg>"));
        assert_eq!(cache.len(), 2);
        // Past the limit the oldest goes.
        let mut cache = MermaidSvgCache::new();
        for index in 0..(MERMAID_SVG_CACHE_LIMIT + 1) {
            cache.cache(&format!("k{index}"), "<svg/>");
        }
        assert_eq!(cache.len(), MERMAID_SVG_CACHE_LIMIT);
        assert_eq!(cache.get("k0"), None);
        assert_eq!(cache.get("k1"), Some("<svg/>"));
        cache.clear();
        assert!(cache.is_empty());
    }

    #[test]
    fn a_preview_waits_for_the_stream_to_end() {
        let cache = MermaidSvgCache::new();
        let mut state = MermaidBlockState::mount("graph TD;A-->B", true, true, true, &cache);
        assert!(state.show_preview);
        assert!(!state.preview_visible());
        assert_eq!(state.toggle_title_key(), PREVIEW_KEY);
        // The source is drawn while it streams.
        assert_eq!(state.body(&cache), MermaidBody::Loading);
        assert!(!state.shows_download(&cache));
        state.is_streaming = false;
        assert!(state.preview_visible());
        assert_eq!(state.toggle_title_key(), SHOW_SOURCE_KEY);
        // A second click shows the source again.
        state.toggle();
        assert!(!state.show_preview);
        assert_eq!(state.toggle_title_key(), PREVIEW_KEY);
    }

    #[test]
    fn the_render_state_machine() {
        let mut cache = MermaidSvgCache::new();
        let mut state = MermaidBlockState::mount("graph TD", false, false, true, &cache);
        assert!(state.render_state.is_none());
        assert!(state.begin_render(&cache));
        assert_eq!(state.render_state, Some(RenderState::Loading { key: "light\ngraph TD".into() }));
        assert_eq!(state.body(&cache), MermaidBody::Loading);

        state.apply_render(false, Err(()), &mut cache);
        assert_eq!(state.body(&cache), MermaidBody::Error);
        assert_eq!(state.render_state.as_ref().unwrap().class(), Some(MERMAID_ERROR_CLASS));

        // A render that lands after the effect was cancelled is ignored.
        let mut state = MermaidBlockState::mount("graph TD", false, false, true, &cache);
        state.begin_render(&cache);
        state.apply_render(true, Ok("<svg/>".into()), &mut cache);
        assert_eq!(state.body(&cache), MermaidBody::Loading);
        assert_eq!(cache.get("light\ngraph TD"), None);

        state.apply_render(false, Ok("<svg>1</svg>".into()), &mut cache);
        assert_eq!(state.body(&cache), MermaidBody::Preview);
        assert!(state.shows_download(&cache));
        assert_eq!(cache.get("light\ngraph TD"), Some("<svg>1</svg>"));
        // Opening the viewer shows the same diagram there.
        state.open_zoom();
        assert_eq!(state.body(&cache), MermaidBody::Zoomed);
        state.close_zoom();
        assert_eq!(state.body(&cache), MermaidBody::Preview);

        // A cached diagram needs no render, and a mount starts from the cache.
        assert!(!state.begin_render(&cache));
        let mut remount = MermaidBlockState::mount("graph TD", false, false, true, &cache);
        assert_eq!(remount.body(&cache), MermaidBody::Preview);
        // A dark theme is another key, so it renders again.
        remount.is_dark = true;
        assert!(remount.begin_render(&cache));
    }

    #[test]
    fn the_toggle_and_the_download_button() {
        let toggle = preview_toggle(false, false, "Preview Mermaid diagram", None);
        assert_eq!(toggle.label, "Preview");
        assert_eq!(toggle.title, "Preview Mermaid diagram");
        assert!(!toggle.disabled);
        assert_eq!(toggle.class, "markdown-code-action");
        let toggle = preview_toggle(true, false, "Preview Mermaid diagram", Some("Render on plantuml.com"));
        assert_eq!(toggle.title, "Preview available after streaming");
        assert!(toggle.disabled);
        let toggle = preview_toggle(false, true, "Show Mermaid source", None);
        assert_eq!(toggle.label, "Source");
        assert_eq!(toggle.class, "markdown-code-action is-active");

        let button = svg_download_button();
        assert_eq!(button.text, "SVG");
        assert_eq!(button.title, "Download file (SVG)");
        let frame = preview_frame("mermaid");
        assert_eq!(frame.class, "markdown-code-block");
        assert_eq!(frame.dir, "ltr");
        assert_eq!(frame.lang, "mermaid");
    }

    #[test]
    fn the_zoom_steps() {
        let mut state = ZoomDialogState::default();
        assert_eq!(state.percent_label(), "100%");
        assert!(!state.zoom_out_disabled());
        state.zoom_in();
        assert_eq!(state.zoom, 1.25);
        assert_eq!(state.percent_label(), "125%");
        assert_eq!(state.canvas_width(), "125%");
        state.zoom_out();
        assert_eq!(state.zoom, 1.0);
        // Clamped at the ends.
        for _ in 0..10 {
            state.zoom_out();
        }
        assert_eq!(state.zoom, 0.5);
        assert!(state.zoom_out_disabled());
        for _ in 0..20 {
            state.zoom_in();
        }
        assert_eq!(state.zoom, 3.0);
        assert!(state.zoom_in_disabled());
        state.fit();
        assert_eq!(state.zoom, 1.0);
        assert_eq!(state.key("Escape"), ZoomDialogKey::Close);
        assert_eq!(state.key("Enter"), ZoomDialogKey::None);
        assert_eq!(state.viewport_click(true), ZoomDialogKey::Close);
        assert_eq!(state.viewport_click(false), ZoomDialogKey::None);
        assert_eq!(ZoomDialogState::dialog_class(), "mermaid-zoom-dialog");
        assert_eq!(ZoomDialogState::body_overflow(true), "hidden");
        assert_eq!(ZoomDialogState::body_overflow(false), "");
    }

    #[test]
    fn the_code_block() {
        let mut state = CodeBlockState::mount("let x = 1;", "rust", false, true, true);
        assert!(state.highlighted);
        assert_eq!(state.highlight_language(), "rust");
        assert_eq!(state.lang_label(), "rust");
        assert_eq!(state.copy_label(), "Copy");
        state.copy_succeeded();
        assert_eq!(state.copy_label(), "Copied");
        state.copied_expired();
        assert_eq!(state.copy_label(), "Copy");

        // Streaming: plain monospace, no highlighting.
        let state = CodeBlockState::mount("let x = 1;", "rust", true, true, true);
        assert!(!state.highlighted);
        assert_eq!(state.highlight_language(), "text");
        assert!(state.waits_for_highlight() == false);

        // Over the highlight budget: `text` until the budget allows it.
        let mut state = CodeBlockState::mount("code", "rust", false, true, false);
        assert!(!state.highlighted);
        assert_eq!(state.highlight_language(), "text");
        assert!(state.waits_for_highlight());
        state.set_highlighted();
        assert_eq!(state.highlight_language(), "rust");

        // Its language not loaded yet: it waits, and draws as `text`.
        let mut state = CodeBlockState::mount("code", "rust", false, false, true);
        assert!(!state.highlighted);
        assert!(!state.waits_for_highlight());
        state.language_ready = true;
        assert!(state.waits_for_highlight());

        // An empty language is "text".
        let state = CodeBlockState::mount("x", "", false, false, false);
        assert_eq!(state.lang_label(), "text");
    }

    #[test]
    fn a_streaming_fence_is_chunked_by_lines() {
        assert_eq!(streaming_code_chunks(""), vec![""]);
        assert_eq!(streaming_code_chunks("a\nb"), vec!["a\nb"]);
        let mut code = String::new();
        for index in 0..STREAM_CHUNK_LINES {
            code.push_str(&format!("line {}\n", index));
        }
        let pieces = streaming_code_chunks(&code);
        // 64 newlines: one frozen piece without its last newline, and the tail.
        assert_eq!(pieces.len(), 2);
        assert!(!pieces[0].ends_with('\n'));
        assert!(pieces[0].starts_with("line 0\n"));
        assert_eq!(pieces[1], "");
        assert_eq!(pieces[0].lines().count(), STREAM_CHUNK_LINES);

        let mut code = String::new();
        for index in 0..(STREAM_CHUNK_LINES * 2) {
            code.push_str(&format!("{}\n", index));
        }
        code.push_str("tail");
        let pieces = streaming_code_chunks(&code);
        assert_eq!(pieces.len(), 3);
        assert_eq!(pieces[2], "tail");
        let (xml, mime) = svg_download("<svg/>");
        assert_eq!(xml, "<svg/>");
        assert_eq!(mime, "image/svg+xml;charset=utf-8");
    }
}

#[cfg(test)]
mod mermaid_block_depth_tests {
    use super::*;

    #[test]
    fn messages_and_classes_are_the_source_constants() {
        assert_eq!(message(SHOW_SOURCE_KEY), Some("Show Mermaid source"));
        assert_eq!(message(PREVIEW_KEY), Some("Preview Mermaid diagram"));
        assert_eq!(message(INVALID_KEY), Some("Invalid Mermaid diagram"));
        assert_eq!(message(RENDERING_KEY), Some("Rendering Mermaid diagram"));
        assert_eq!(message(PREVIEW_AFTER_STREAMING_KEY), Some("Preview available after streaming"));
        assert_eq!(message(COPIED_KEY), Some("Copied"));
        assert_eq!(message(COPY_KEY), Some("Copy"));
        assert_eq!(MERMAID_PADDING, "11px 13px");
        assert_eq!(MERMAID_LINE_HEIGHT, 1.62);
        assert_eq!(CODE_BLOCK_CLASS, "markdown-code-block");
        assert_eq!(ZOOM_DIALOG_CLASS, "mermaid-zoom-dialog");
    }

    #[test]
    fn cache_refresh_and_clear_keep_insertion_order() {
        let mut cache = MermaidSvgCache::new();
        cache.cache("a", "1");
        cache.cache("b", "2");
        cache.cache("a", "3");
        for index in 0..(MERMAID_SVG_CACHE_LIMIT - 2) {
            cache.cache(&format!("x{index}"), "x");
        }
        assert_eq!(cache.len(), MERMAID_SVG_CACHE_LIMIT);
        assert_eq!(cache.get("a"), Some("3"));
        assert_eq!(cache.get("b"), Some("2"));
        cache.cache("overflow", "o");
        assert_eq!(cache.get("b"), None);
        assert!(cache.get("overflow").is_some());
        cache.clear();
        assert_eq!(cache.len(), 0);
    }

    #[test]
    fn render_state_class_and_key_accessors_cover_all_variants() {
        let loading = RenderState::Loading { key: "k".into() };
        assert_eq!(loading.key(), "k");
        assert_eq!(loading.class(), Some("mermaid-block mermaid-block-loading"));
        let error = RenderState::Error { key: "k".into() };
        assert_eq!(error.class(), Some("mermaid-block mermaid-block-error"));
        let ready = RenderState::Ready { key: "k".into(), svg: "<svg/>".into() };
        assert_eq!(ready.class(), None);
        let mut cache = MermaidSvgCache::new();
        let mut state = MermaidBlockState::mount("graph", false, true, true, &cache);
        assert!(state.begin_render(&cache));
        state.apply_render(false, Err(()), &mut cache);
        assert_eq!(state.body(&cache), MermaidBody::Error);
        assert!(!state.shows_download(&cache));
        state.open_zoom();
        assert_eq!(state.body(&cache), MermaidBody::Error);
    }

    #[test]
    fn streaming_chunks_keep_tails_and_exact_multiples() {
        let mut code = String::new();
        for index in 0..(STREAM_CHUNK_LINES * 2) {
            code.push_str(&format!("{}\n", index));
        }
        let chunks = streaming_code_chunks(&code);
        assert_eq!(chunks.len(), 3);
        assert_eq!(chunks[2], "");
        assert_eq!(chunks[0].lines().count(), STREAM_CHUNK_LINES);
        assert_eq!(chunks[1].lines().count(), STREAM_CHUNK_LINES);
        assert_eq!(streaming_code_chunks("a\nb"), vec!["a\nb"]);
    }

    #[test]
    fn zoom_percent_and_limits_match_the_dialog() {
        let mut state = ZoomDialogState::default();
        assert_eq!(state.canvas_width(), "100%");
        state.zoom_in();
        state.zoom_in();
        assert_eq!(state.zoom, 1.5);
        assert_eq!(state.percent_label(), "150%");
        state.zoom_out();
        assert_eq!(state.zoom, 1.25);
        assert_eq!(state.canvas_width(), "125%");
        state.zoom = 2.9;
        state.zoom_in();
        assert_eq!(state.zoom, 3.0);
        assert!(state.zoom_in_disabled());
        assert_eq!(state.viewport_click(true), ZoomDialogKey::Close);
        assert_eq!(state.key("Escape"), ZoomDialogKey::Close);
    }
}

/// `getCachedMermaidSvg`.
pub fn get_cached_mermaid_svg<'a>(cache: &'a MermaidSvgCache, key: &str) -> Option<&'a str> {
    cache.get(key)
}

/// `downloadMermaidSvg`: the serialized SVG and the file it downloads as.
pub fn download_mermaid_svg(serialized_svg: &str) -> (String, &'static str) {
    (serialized_svg.to_string(), MERMAID_FILE_NAME)
}

/// What `renderMermaidSvg` does for a code/theme pair.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MermaidRenderDecision {
    /// Cached: answer it, touching the cache entry.
    Cached(String),
    /// An in-flight render for the same key: join it.
    JoinInFlight,
    /// Queue a fresh render (serialized: initialize mutates shared theme).
    Queue,
}

/// `renderMermaidSvg`'s decision over the cache and in-flight keys.
pub fn render_mermaid_svg(
    cache: &mut MermaidSvgCache,
    in_flight: &[String],
    code: &str,
    is_dark: bool,
) -> MermaidRenderDecision {
    let key = mermaid_svg_cache_key(is_dark, code);
    if let Some(svg) = cache.get(&key).map(|svg| svg.to_string()) {
        cache.cache(&key, &svg);
        return MermaidRenderDecision::Cached(svg);
    }
    if in_flight.contains(&key) {
        return MermaidRenderDecision::JoinInFlight;
    }
    MermaidRenderDecision::Queue
}

/// `mermaid.initialize` options for a render.
pub fn mermaid_initialize_options(is_dark: bool) -> [(&'static str, &'static str); 4] {
    [
        ("startOnLoad", "false"),
        ("securityLevel", "strict"),
        ("suppressErrorRendering", "true"),
        ("theme", if is_dark { "dark" } else { "default" }),
    ]
}

#[cfg(test)]
mod mermaid_block_depth2_tests {
    use super::*;

    #[test]
    fn render_decision_cache_join_queue() {
        let mut cache = MermaidSvgCache::new();
        assert_eq!(render_mermaid_svg(&mut cache, &[], "graph TD", true), MermaidRenderDecision::Queue);
        let key = mermaid_svg_cache_key(true, "graph TD");
        assert_eq!(
            render_mermaid_svg(&mut cache, &[key.clone()], "graph TD", true),
            MermaidRenderDecision::JoinInFlight
        );
        cache.cache(&key, "<svg/>");
        assert_eq!(get_cached_mermaid_svg(&cache, &key), Some("<svg/>"));
        assert_eq!(
            render_mermaid_svg(&mut cache, &[], "graph TD", true),
            MermaidRenderDecision::Cached("<svg/>".into())
        );
        assert_eq!(download_mermaid_svg("<svg/>").1, "mermaid-diagram.svg");
        assert_eq!(mermaid_initialize_options(false)[3].1, "default");
    }
}

