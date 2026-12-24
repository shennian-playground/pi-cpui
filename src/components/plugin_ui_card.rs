//! Translated from pi-web components/PluginUiCard.tsx.
//!
//! The card a command's `custom()` named (ADR 0008), drawn for its open
//! request: in the extension panel's place, or filling a right-panel tab. It
//! answers with `done`/`cancel` and sends the extension messages; a card that
//! fails hands the request back to the TUI lines.
//!
//! TODO(untranslated): PluginUiCard the React element and `useCallback`
//! wrappers, and `WebCardFrame` (components/WebCardFrame.tsx) itself, which
//! loads and draws the extension's module — there is no module loader or DOM
//! in this crate. The request shapes, which card is drawn, its props and the
//! loader arguments are translated.

/// Where a command's card goes, as `custom()` names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WebCardTarget {
    /// `{ placement: "float" | "panel"; props?: unknown }`.
    Placement { placement: String, props: Option<String> },
    /// `{ toolCallId: string }`.
    ToolCall { tool_call_id: String },
}

/// `PluginUiCardRequest`: the open custom request whose `custom()` claimed it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginUiCardRequest {
    pub id: String,
    pub web_card: Option<WebCardTarget>,
}

impl PluginUiCardRequest {
    pub fn new(id: &str) -> Self {
        PluginUiCardRequest { id: id.to_string(), web_card: None }
    }

    /// `"placement" in request.webCard` — a card that named a tool call is not
    /// drawn by one.
    pub fn has_placement(&self) -> bool {
        matches!(self.web_card, Some(WebCardTarget::Placement { .. }))
    }
}

/// `showsPluginUiCard`: claimed by a card, which has not failed.
pub fn shows_plugin_ui_card(request: &PluginUiCardRequest, fallbacks: &[&str]) -> bool {
    request.has_placement() && !fallbacks.iter().any(|fallback| *fallback == request.id)
}

/// `props`: the card's props, only from a placement request.
pub fn web_card_props(request: &PluginUiCardRequest) -> Option<&str> {
    match &request.web_card {
        Some(WebCardTarget::Placement { props, .. }) => props.as_deref(),
        _ => None,
    }
}

/// The `placement` a card asked for, when it is a placement.
pub fn web_card_placement(request: &PluginUiCardRequest) -> Option<&str> {
    match &request.web_card {
        Some(WebCardTarget::Placement { placement, .. }) => Some(placement.as_str()),
        _ => None,
    }
}

/// `loadWebCardModule({ session, request })`: the arguments the frame loads
/// the extension's module with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebCardModuleArgs {
    pub session: String,
    pub request: String,
}

pub fn load_web_card_module_args(session_id: &str, request_id: &str) -> WebCardModuleArgs {
    WebCardModuleArgs { session: session_id.to_string(), request: request_id.to_string() }
}

/// The frame's props, as `PluginUiCard` passes them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginUiCardFrame {
    /// The frame's accessible name.
    pub title: String,
    pub load_module: WebCardModuleArgs,
    pub props: Option<String>,
    pub request_id: String,
    /// Filling a right-panel tab rather than the extension panel's place.
    pub fill: bool,
}

/// Resolve the frame's props from the component's own.
pub fn plugin_ui_card_frame(
    session_id: &str,
    request: &PluginUiCardRequest,
    title: &str,
    fill: bool,
) -> PluginUiCardFrame {
    PluginUiCardFrame {
        title: title.to_string(),
        load_module: load_web_card_module_args(session_id, &request.id),
        props: web_card_props(request).map(str::to_string),
        request_id: request.id.clone(),
        fill,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn placement_request(id: &str, placement: &str, props: Option<&str>) -> PluginUiCardRequest {
        PluginUiCardRequest {
            id: id.to_string(),
            web_card: Some(WebCardTarget::Placement {
                placement: placement.to_string(),
                props: props.map(str::to_string),
            }),
        }
    }

    #[test]
    fn plugin_ui_card_matches_source() {
        assert_eq!(PluginUiCardRequest::new("r1").web_card, None);
        assert!(!PluginUiCardRequest::new("r1").has_placement());
    }

    #[test]
    fn only_a_placement_card_that_has_not_failed_is_drawn() {
        let request = placement_request("r1", "panel", Some("{\"a\":1}"));
        assert!(shows_plugin_ui_card(&request, &[]));
        assert!(!shows_plugin_ui_card(&request, &["r1"]));
        assert!(shows_plugin_ui_card(&request, &["r2"]));

        // A tool-call card is not drawn by a placement card.
        let tool_call = PluginUiCardRequest {
            id: "r2".to_string(),
            web_card: Some(WebCardTarget::ToolCall { tool_call_id: "t1".to_string() }),
        };
        assert!(!shows_plugin_ui_card(&tool_call, &[]));
        assert_eq!(web_card_props(&tool_call), None);
        assert_eq!(web_card_placement(&tool_call), None);
        // A request no card claimed is not drawn either.
        assert!(!shows_plugin_ui_card(&PluginUiCardRequest::new("r3"), &[]));
    }

    #[test]
    fn frame_props_and_loader_args() {
        let request = placement_request("r1", "float", Some("{\"a\":1}"));
        assert_eq!(web_card_props(&request), Some("{\"a\":1}"));
        assert_eq!(web_card_placement(&request), Some("float"));
        let frame = plugin_ui_card_frame("s1", &request, "Card", true);
        assert_eq!(frame.load_module, WebCardModuleArgs { session: "s1".into(), request: "r1".into() });
        assert_eq!(frame.title, "Card");
        assert_eq!(frame.props.as_deref(), Some("{\"a\":1}"));
        assert_eq!(frame.request_id, "r1");
        assert!(frame.fill);

        let no_props = placement_request("r9", "panel", None);
        let frame = plugin_ui_card_frame("s1", &no_props, "Card", false);
        assert_eq!(frame.props, None);
        assert!(!frame.fill);
    }
}
