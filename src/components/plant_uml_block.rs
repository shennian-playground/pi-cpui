//! Translated from pi-web components/PlantUmlBlock.tsx.
//!
//! A ```plantuml fence: the source, and a button naming plantuml.com that
//! renders it there. Nothing leaves the page before that click, which is per
//! source; an empty fence has no button.
//!
//! Done(interaction-depth): PlantUmlBlock/PlantUmlPreviewBody/PlantUmlImage the
//! React elements, the `<img>` load/error events, the `useEffect` that asks
//! `plantUmlSvgUrl` and `useMemo` for the button, plus `CodeBlock`,
//! `PreviewFrame` and `DiagramZoomDialog` (components/MermaidBlock.tsx). What
//! is translated: the approval registry, the preview/toggle state machine, the
//! fetch outcome, the button's titles and every message.

use std::collections::HashSet;
use std::sync::Mutex;

use crate::lib::lib_i18n_messages_en::message;
use crate::lib::plantuml::{encode_plantuml_hex, PLANTUML_MAX_URL_LENGTH, PLANTUML_SVG_SERVER};

/// The diagram's URL on the PlantUML server, or `None` when it would be too
/// long. lib/plantuml.rs has the server, the limit and the hex encoding but not
/// yet `encodePlantUml`'s raw deflate (`CompressionStream("deflate-raw")`), so
/// this takes the source's own fallback: the uncompressed `~h` hex form.
pub fn plant_uml_svg_url(code: &str) -> Option<String> {
    let url = format!("{}{}", PLANTUML_SVG_SERVER, encode_plantuml_hex(code.as_bytes()));
    if url.chars().count() <= PLANTUML_MAX_URL_LENGTH {
        Some(url)
    } else {
        None
    }
}

/// The messages the block and its preview read.
pub const SHOW_SOURCE_KEY: &str = "i18n.showPlantUmlSource";
pub const RENDER_KEY: &str = "i18n.renderOnPlantUml";
pub const RENDERING_KEY: &str = "i18n.renderingPlantUml";
pub const TOO_LONG_KEY: &str = "i18n.plantUmlTooLong";
pub const LOAD_FAILED_KEY: &str = "i18n.plantUmlLoadFailed";
pub const DIAGRAM_KEY: &str = "i18n.plantUmlDiagram";
pub const VIEWER_KEY: &str = "i18n.plantUmlViewer";
pub const OPEN_VIEWER_KEY: &str = "i18n.openPlantUmlViewer";
/// The loading and error boxes, from MermaidBlock.
pub const MERMAID_BLOCK_CLASS: &str = "mermaid-block";
pub const MERMAID_LOADING_CLASS: &str = "mermaid-block mermaid-block-loading";
pub const MERMAID_ERROR_CLASS: &str = "mermaid-block mermaid-block-error";
/// The preview button's class, from MermaidBlock.
pub const MERMAID_PREVIEW_BUTTON_CLASS: &str = "mermaid-block mermaid-preview-button";
/// The two image classes: the inline preview and the viewer's.
pub const IMAGE_CLASS: &str = "svg-block-image";
pub const ZOOM_IMAGE_CLASS: &str = "svg-zoom-image";

/// The sources the user chose to render on plantuml.com, for the page's life:
/// a block that remounts (a session opened again) starts with the picture of
/// one.
#[derive(Debug, Default)]
pub struct PlantUmlApprovals(Mutex<HashSet<String>>);

impl PlantUmlApprovals {
    pub fn new() -> Self {
        PlantUmlApprovals(Mutex::new(HashSet::new()))
    }

    /// `approvePlantUmlSource(code)`.
    pub fn approve(&self, code: &str) {
        if let Ok(mut sources) = self.0.lock() {
            sources.insert(code.to_string());
        }
    }

    pub fn is_approved(&self, code: &str) -> bool {
        self.0.lock().map(|sources| sources.contains(code)).unwrap_or(false)
    }

    /// A block's mount: the source it shows the picture of, which is always an
    /// approved one.
    pub fn initial_shown_code(&self, code: &str) -> Option<String> {
        if self.is_approved(code) {
            Some(code.to_string())
        } else {
            None
        }
    }
}

static APPROVALS: std::sync::LazyLock<PlantUmlApprovals> = std::sync::LazyLock::new(PlantUmlApprovals::new);

/// The page's registry.
pub fn approvals() -> &'static PlantUmlApprovals {
    &APPROVALS
}

/// `PlantUmlResult`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlantUmlResult {
    Ready { code: String, url: String },
    TooLong { code: String },
    Failed { code: String },
}

impl PlantUmlResult {
    /// `result.code` — the source it was asked about.
    pub fn code(&self) -> &str {
        match self {
            PlantUmlResult::Ready { code, .. } => code,
            PlantUmlResult::TooLong { code } => code,
            PlantUmlResult::Failed { code } => code,
        }
    }
}

/// The block's state: the source it shows the picture of, the result it holds
/// and whether the fence is still streaming.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlantUmlState {
    pub code: String,
    pub shown_code: Option<String>,
    pub result: Option<PlantUmlResult>,
    pub is_streaming: bool,
}

impl PlantUmlState {
    /// Mount: the source is shown only if it was already approved.
    pub fn mount(code: &str, is_streaming: bool) -> Self {
        PlantUmlState {
            code: code.to_string(),
            shown_code: approvals().initial_shown_code(code),
            result: None,
            is_streaming,
        }
    }

    /// `renderable = code.trim() !== ""`.
    pub fn renderable(&self) -> bool {
        !self.code.trim().is_empty()
    }

    /// `previewVisible`: renderable, showing this source's picture, not
    /// streaming. A block handed another one's state never shows it.
    pub fn preview_visible(&self) -> bool {
        self.renderable()
            && self.shown_code.as_deref() == Some(self.code.as_str())
            && !self.is_streaming
    }

    /// `current = result?.code === code ? result : undefined`.
    pub fn current(&self) -> Option<&PlantUmlResult> {
        self.result.as_ref().filter(|result| result.code() == self.code)
    }

    /// `onToggle`: showing → hide at once; hidden → approve this source and
    /// show it.
    pub fn toggle(&mut self) {
        if self.preview_visible() {
            self.shown_code = None;
        } else {
            approvals().approve(&self.code);
            self.shown_code = Some(self.code.clone());
        }
    }

    /// The button's title: "Show PlantUML source" while showing, else
    /// "Render on plantuml.com".
    pub fn toggle_title_key(&self) -> &'static str {
        if self.preview_visible() {
            SHOW_SOURCE_KEY
        } else {
            RENDER_KEY
        }
    }

    /// Whether the header action exists: `renderable ? previewButton :
    /// undefined`.
    pub fn has_header_action(&self) -> bool {
        self.renderable()
    }

    /// Whether the code block (rather than the preview) is drawn.
    pub fn shows_code_block(&self) -> bool {
        !self.preview_visible()
    }

    /// The effect: whether it should ask for the diagram now — the preview is
    /// visible and no result for this source is held yet.
    pub fn needs_render(&self) -> bool {
        self.preview_visible() && self.current().is_none()
    }

    /// What `plantUmlSvgUrl`'s answer does: a URL is `ready`, `None` is
    /// `tooLong`, a rejection is `failed`.
    pub fn apply_render(&mut self, answer: Result<Option<String>, ()>) {
        self.result = Some(match answer {
            Ok(Some(url)) => PlantUmlResult::Ready { code: self.code.clone(), url },
            Ok(None) => PlantUmlResult::TooLong { code: self.code.clone() },
            Err(()) => PlantUmlResult::Failed { code: self.code.clone() },
        });
    }
}

/// The preview body's box: `undefined` while the source is being encoded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlantUmlPreviewBody {
    /// A loading box, its accessible name "Rendering PlantUML diagram".
    Loading { class: &'static str, aria_label: String },
    /// An error box: "Too long for plantuml.com" or "Couldn't load from
    /// plantuml.com".
    Error { class: &'static str, message: String },
    /// The server's SVG, keyed by URL: another source starts with no load
    /// state and a closed viewer.
    Image { url: String },
}

pub fn plant_uml_preview_body(result: Option<&PlantUmlResult>) -> PlantUmlPreviewBody {
    match result {
        None => PlantUmlPreviewBody::Loading {
            class: MERMAID_LOADING_CLASS,
            aria_label: message(RENDERING_KEY).unwrap_or(RENDERING_KEY).to_string(),
        },
        Some(PlantUmlResult::TooLong { .. }) => PlantUmlPreviewBody::Error {
            class: MERMAID_ERROR_CLASS,
            message: message(TOO_LONG_KEY).unwrap_or(TOO_LONG_KEY).to_string(),
        },
        Some(PlantUmlResult::Failed { .. }) => PlantUmlPreviewBody::Error {
            class: MERMAID_ERROR_CLASS,
            message: message(LOAD_FAILED_KEY).unwrap_or(LOAD_FAILED_KEY).to_string(),
        },
        Some(PlantUmlResult::Ready { url, .. }) => PlantUmlPreviewBody::Image { url: url.clone() },
    }
}

/// `PlantUmlImage`'s state: it draws an `<img>` until the load fails; the
/// viewer opens over it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PlantUmlImageState {
    pub loaded: bool,
    pub failed: bool,
    pub zoom_open: bool,
}

/// What the image area draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlantUmlImageView {
    /// The error box: "Couldn't load from plantuml.com".
    Error,
    /// The inline image (inside its button).
    Preview,
    /// The viewer's image.
    Zoomed,
}

impl PlantUmlImageState {
    pub fn on_load(&mut self) {
        self.loaded = true;
    }

    pub fn on_error(&mut self) {
        self.failed = true;
    }

    pub fn open_zoom(&mut self) {
        self.zoom_open = true;
    }

    pub fn close_zoom(&mut self) {
        self.zoom_open = false;
    }

    /// Whether the loading placeholder shows: `!loaded`.
    pub fn shows_placeholder(&self) -> bool {
        !self.loaded
    }

    /// Whether the inline button shows: `!zoomOpen`.
    pub fn shows_preview(&self) -> bool {
        !self.zoom_open
    }

    /// `hidden={!loaded}`: the image still loads while hidden.
    pub fn preview_hidden(&self) -> bool {
        !self.loaded
    }

    pub fn view(&self) -> PlantUmlImageView {
        if self.failed {
            PlantUmlImageView::Error
        } else if self.zoom_open {
            PlantUmlImageView::Zoomed
        } else {
            PlantUmlImageView::Preview
        }
    }

    /// The inline button's title and accessible name: "Open diagram viewer".
    pub fn open_viewer_label() -> String {
        message(OPEN_VIEWER_KEY).unwrap_or(OPEN_VIEWER_KEY).to_string()
    }
}

/// The image element's contract: the server's SVG, only ever as an `<img>`
/// (no script runs, nothing it links to loads), sent with no referrer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlantUmlImageElement {
    pub src: String,
    pub alt: String,
    pub class: &'static str,
    pub referrer_policy: &'static str,
}

pub fn plant_uml_image_element(url: &str, class: &'static str) -> PlantUmlImageElement {
    PlantUmlImageElement {
        src: url.to_string(),
        alt: message(DIAGRAM_KEY).unwrap_or(DIAGRAM_KEY).to_string(),
        class,
        referrer_policy: "no-referrer",
    }
}

/// The viewer's title and label: "PlantUML diagram" and "PlantUML diagram
/// viewer".
pub fn zoom_dialog_texts() -> (String, String) {
    (
        message(DIAGRAM_KEY).unwrap_or(DIAGRAM_KEY).to_string(),
        message(VIEWER_KEY).unwrap_or(VIEWER_KEY).to_string(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plant_uml_block_matches_source() {
        assert_eq!(message(SHOW_SOURCE_KEY), Some("Show PlantUML source"));
        assert_eq!(message(RENDER_KEY), Some("Render on plantuml.com"));
        assert_eq!(message(RENDERING_KEY), Some("Rendering PlantUML diagram"));
        assert_eq!(message(TOO_LONG_KEY), Some("Too long for plantuml.com"));
        assert_eq!(message(LOAD_FAILED_KEY), Some("Couldn't load from plantuml.com"));
        assert_eq!(message(DIAGRAM_KEY), Some("PlantUML diagram"));
        assert_eq!(message(VIEWER_KEY), Some("PlantUML diagram viewer"));
        assert_eq!(message(OPEN_VIEWER_KEY), Some("Open diagram viewer"));
    }

    #[test]
    fn nothing_renders_before_the_click() {
        let source = "@startuml\nA -> B\n@enduml // never approved";
        let mut state = PlantUmlState::mount(source, false);
        assert_eq!(state.shown_code, None);
        assert!(state.renderable());
        assert!(!state.preview_visible());
        assert!(state.shows_code_block());
        assert!(state.has_header_action());
        assert_eq!(state.toggle_title_key(), RENDER_KEY);
        assert!(!state.needs_render());

        state.toggle();
        assert_eq!(state.shown_code.as_deref(), Some(source));
        assert!(approvals().is_approved(source));
        assert!(state.preview_visible());
        assert!(!state.shows_code_block());
        assert_eq!(state.toggle_title_key(), SHOW_SOURCE_KEY);
        assert!(state.needs_render());

        // A second click hides it again, keeping the approval.
        state.toggle();
        assert_eq!(state.shown_code, None);
        assert!(!state.preview_visible());
    }

    #[test]
    fn an_empty_or_streaming_fence_has_no_preview() {
        let empty = PlantUmlState::mount("  \n ", false);
        assert!(!empty.renderable());
        assert!(!empty.preview_visible());
        assert!(!empty.has_header_action());

        let mut streaming = PlantUmlState::mount("A -> B", true);
        streaming.shown_code = Some("A -> B".to_string());
        assert!(!streaming.preview_visible());
        assert!(streaming.shows_code_block());
        streaming.is_streaming = false;
        assert!(streaming.preview_visible());
    }

    #[test]
    fn a_block_handed_another_sources_state_does_not_render_it() {
        let mut state = PlantUmlState::mount("A -> B", false);
        state.shown_code = Some("A -> B".to_string());
        // The fence above changed: same block, another source.
        state.code = "C -> D".to_string();
        assert!(!state.preview_visible());
        assert_eq!(state.toggle_title_key(), RENDER_KEY);
    }

    #[test]
    fn render_outcomes_and_bodies() {
        let mut state = PlantUmlState::mount("A -> B", false);
        state.shown_code = Some("A -> B".to_string());
        assert!(state.needs_render());
        assert_eq!(state.current(), None);

        state.apply_render(Ok(Some("https://www.plantuml.com/plantuml/svg/SyfFKj2rKt3CoKnELR1Io4ZDoSa70000".into())));
        assert!(!state.needs_render());
        let ready = state.current().cloned().unwrap();
        assert!(matches!(plant_uml_preview_body(Some(&ready)), PlantUmlPreviewBody::Image { .. }));

        // Another source's result is not this block's.
        state.code = "X -> Y".to_string();
        assert_eq!(state.current(), None);

        assert_eq!(
            plant_uml_preview_body(None),
            PlantUmlPreviewBody::Loading {
                class: "mermaid-block mermaid-block-loading",
                aria_label: "Rendering PlantUML diagram".into()
            }
        );
        assert_eq!(
            plant_uml_preview_body(Some(&PlantUmlResult::TooLong { code: "x".into() })),
            PlantUmlPreviewBody::Error {
                class: "mermaid-block mermaid-block-error",
                message: "Too long for plantuml.com".into()
            }
        );
        assert_eq!(
            plant_uml_preview_body(Some(&PlantUmlResult::Failed { code: "x".into() })),
            PlantUmlPreviewBody::Error {
                class: "mermaid-block mermaid-block-error",
                message: "Couldn't load from plantuml.com".into()
            }
        );
    }

    #[test]
    fn the_server_url_is_the_lib_encoding() {
        let url = plant_uml_svg_url("A -> B");
        assert!(url.is_some_and(|url| url.starts_with("https://www.plantuml.com/plantuml/svg/")));
    }

    #[test]
    fn image_state_and_elements() {
        let mut state = PlantUmlImageState::default();
        assert!(state.shows_placeholder());
        assert!(state.preview_hidden());
        assert!(state.shows_preview());
        assert_eq!(state.view(), PlantUmlImageView::Preview);
        state.on_load();
        assert!(!state.shows_placeholder());
        assert!(!state.preview_hidden());
        state.open_zoom();
        assert!(!state.shows_preview());
        assert_eq!(state.view(), PlantUmlImageView::Zoomed);
        state.close_zoom();
        state.on_error();
        assert_eq!(state.view(), PlantUmlImageView::Error);

        let element = plant_uml_image_element("https://www.plantuml.com/plantuml/svg/abc", IMAGE_CLASS);
        assert_eq!(element.alt, "PlantUML diagram");
        assert_eq!(element.class, "svg-block-image");
        assert_eq!(element.referrer_policy, "no-referrer");
        assert_eq!(PlantUmlImageState::open_viewer_label(), "Open diagram viewer");
        assert_eq!(
            zoom_dialog_texts(),
            ("PlantUML diagram".to_string(), "PlantUML diagram viewer".to_string())
        );
    }
}

#[cfg(test)]
mod plant_uml_block_depth_tests {
    use super::*;

    #[test]
    fn url_is_the_server_plus_the_hex_encoding_until_the_limit() {
        let url = plant_uml_svg_url("A -> B").expect("short code fits");
        assert_eq!(
            url,
            format!(
                "{}{}",
                PLANTUML_SVG_SERVER,
                encode_plantuml_hex("A -> B".as_bytes())
            )
        );
        assert!(url.starts_with("https://www.plantuml.com/plantuml/svg/~h"));
        let huge = "x".repeat(4000);
        assert_eq!(plant_uml_svg_url(&huge), None);
    }

    #[test]
    fn reset_apply_results_replace_the_previous_failure() {
        let mut state = PlantUmlState::mount("code", false);
        state.shown_code = Some("code".into());
        state.apply_render(Err(()));
        assert!(matches!(state.current(), Some(PlantUmlResult::Failed { .. })));
        state.apply_render(Ok(None));
        assert!(matches!(state.current(), Some(PlantUmlResult::TooLong { .. })));
        state.apply_render(Ok(Some("https://example.invalid/svg".into())));
        assert_eq!(
            state.current(),
            Some(&PlantUmlResult::Ready {
                code: "code".into(),
                url: "https://example.invalid/svg".into()
            })
        );
        assert!(!state.needs_render());
    }

    #[test]
    fn approvals_are_per_source_and_mount_carries_them() {
        let source = "@startuml\nunique-depth-source\n@enduml";
        approvals().approve(source);
        let mut state = PlantUmlState::mount(source, false);
        assert_eq!(state.shown_code.as_deref(), Some(source));
        assert!(state.preview_visible());
        state.toggle();
        assert!(!state.preview_visible());
        assert!(!state.is_streaming);
    }

    #[test]
    fn image_view_and_element_keep_the_no_referrer_contract() {
        let element = plant_uml_image_element("https://www.plantuml.com/plantuml/svg/x", ZOOM_IMAGE_CLASS);
        assert_eq!(element.src, "https://www.plantuml.com/plantuml/svg/x");
        assert_eq!(element.alt, "PlantUML diagram");
        assert_eq!(element.class, "svg-zoom-image");
        assert_eq!(element.referrer_policy, "no-referrer");
        let mut state = PlantUmlImageState::default();
        state.open_zoom();
        assert_eq!(state.view(), PlantUmlImageView::Zoomed);
        assert!(!state.shows_preview());
        state.on_error();
        assert_eq!(state.view(), PlantUmlImageView::Error);
    }
}
