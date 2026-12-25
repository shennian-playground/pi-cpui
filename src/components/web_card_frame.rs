//! Translated from pi-web components/WebCardFrame.tsx (frame core).
//!
//! One web plugin's card (ADR 0008). The module runs in a sandboxed `srcDoc`
//! frame; the page fetches it (same origin, with the web password's cookie) and
//! hands it over as text. A card that fails, or does not start in time, reports
//! it once, and a request it was to answer goes back to the extension's own
//! panel.

use crate::lib::web_card_shell::{
    ColorScheme, WebCardFrameMessage, WEB_CARD_MAX_HEIGHT, WEB_CARD_READY_TIMEOUT_MS,
};

/// The component's name.
pub const WEB_CARD_FRAME_COMPONENT: &str = "WebCardFrame";

/// `GET /api/web-plugins` with the card's params.
pub const WEB_CARD_MODULE_ENDPOINT: &str = "/api/web-plugins";

/// `cache: "no-store"`.
pub const WEB_CARD_MODULE_CACHE: &str = "no-store";

/// A failed or edited module is fetched again by the next card that mounts, so
/// a successful module is forgotten after this delay.
pub const WEB_CARD_MODULE_CACHE_MS: u64 = 2_000;

/// The iframe's sandbox: scripts only.
pub const WEB_CARD_SANDBOX: &str = "allow-scripts";

/// The attribute the frame is marked with: `data-web-card={title}`.
pub const WEB_CARD_DATA_ATTRIBUTE: &str = "data-web-card";

/// The warning a failed card logs: `[pi-web] web card ${title} failed: ${reason}`.
pub fn web_card_warning(title: &str, reason: &str) -> String {
    format!("[pi-web] web card {} failed: {}", title, reason)
}

/// `Card module: HTTP ${response.status}`.
pub fn web_card_module_error(status: u16) -> String {
    format!("Card module: HTTP {}", status)
}

/// `fetch(`/api/web-plugins?${search}`, { cache: "no-store" })`.
pub fn web_card_module_url(search: &str) -> String {
    format!("{}?{}", WEB_CARD_MODULE_ENDPOINT, search)
}

/// The module cache: a successful module is dropped after
/// `WEB_CARD_MODULE_CACHE_MS`, a failed one immediately, so the next card that
/// mounts asks again.
pub fn web_card_module_cache_ms(ok: bool) -> Option<u64> {
    if ok {
        Some(WEB_CARD_MODULE_CACHE_MS)
    } else {
        None
    }
}

/// `readTheme().colorScheme`: `style.colorScheme.includes("dark") ? "dark" :
/// "light"`.
pub fn web_card_color_scheme(style_color_scheme: &str) -> ColorScheme {
    if style_color_scheme.contains("dark") {
        ColorScheme::Dark
    } else {
        ColorScheme::Light
    }
}

/// `readTheme().theme`: a variable is carried only when its computed value is
/// non-empty after trimming.
pub fn web_card_theme_entries(entries: &[(String, String)]) -> Vec<(String, String)> {
    entries
        .iter()
        .filter_map(|(name, value)| {
            let value = value.trim();
            if value.is_empty() {
                None
            } else {
                Some((name.clone(), value.to_string()))
            }
        })
        .collect()
}

/// `JSON.stringify(next) === JSON.stringify(previous) ? previous : next` — a
/// theme change is only stored when the snapshot really changed.
pub fn web_card_theme_changed(previous_json: &str, next_json: &str) -> bool {
    previous_json != next_json
}

/// The snapshot's `waiting` field: `requestId !== null`.
pub fn web_card_waiting(request_id: Option<&str>) -> bool {
    request_id.is_some()
}

/// What one frame message does.
#[derive(Debug, Clone, PartialEq)]
pub enum WebCardMessageAction {
    /// `pi-web-card:ready`.
    Ready,
    /// `pi-web-card:error` — fail with the card's message.
    Fail(String),
    /// `pi-web-card:resize` — `Math.min(message.height, WEB_CARD_MAX_HEIGHT)`.
    Resize(f64),
    /// `pi-web-card:answer` — answer the open request, or drop the message.
    Answer(Option<String>),
    /// `pi-web-card:message` — pass it to the open request, or drop it.
    Message(String),
    /// Not a card message.
    Ignore,
}

/// `event.source !== frameRef.current.contentWindow → return`: only the card's
/// own frame is heard.
pub fn web_card_frame_matches(source_is_frame: bool) -> bool {
    source_is_frame
}

/// The routing of a parsed message, given the request it would answer.
pub fn web_card_message_action(
    message: WebCardFrameMessage,
    request_id: Option<&str>,
) -> WebCardMessageAction {
    match message {
        WebCardFrameMessage::Ready => WebCardMessageAction::Ready,
        WebCardFrameMessage::Error { message } => WebCardMessageAction::Fail(message),
        WebCardFrameMessage::Resize { height } => {
            WebCardMessageAction::Resize(height.min(WEB_CARD_MAX_HEIGHT as f64))
        }
        WebCardFrameMessage::Answer { value, cancelled } => {
            if request_id.is_some() {
                // `message.cancelled ? undefined : message.value`
                WebCardMessageAction::Answer(if cancelled { None } else { value })
            } else {
                WebCardMessageAction::Ignore
            }
        }
        WebCardFrameMessage::Message { message } => {
            if request_id.is_some() {
                WebCardMessageAction::Message(message)
            } else {
                WebCardMessageAction::Ignore
            }
        }
    }
}

/// `fail` reports once: `if (failedRef.current) return; failedRef.current = true`.
pub fn web_card_should_fail(already_failed: bool) -> bool {
    !already_failed
}

/// A failure asks the request it was to answer to fall back, then tells the host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WebCardFailure {
    pub fall_back: bool,
    pub failed: bool,
}

pub fn web_card_failure(request_id: Option<&str>) -> WebCardFailure {
    WebCardFailure {
        fall_back: request_id.is_some(),
        failed: true,
    }
}

/// The reason a card that never said it was ready reports.
pub const WEB_CARD_TIMEOUT_REASON: &str = "did not start in time";

/// `if (ready || code === null) return;` — the ready timeout only runs while a
/// module is loaded and the card has not reported.
pub fn web_card_timeout_armed(ready: bool, has_code: bool) -> bool {
    !ready && has_code
}

pub fn web_card_timeout_ms() -> u64 {
    WEB_CARD_READY_TIMEOUT_MS
}

/// `if (code === null || !frameLoaded || initSentRef.current) return;` — the
/// frame's load and the module's arrival can come in either order; a message
/// posted before the shell loaded would reach the frame's blank first document
/// and be lost.
pub fn web_card_init_ready(has_code: bool, frame_loaded: bool, init_sent: bool) -> bool {
    has_code && frame_loaded && !init_sent
}

/// `if (ready) post({ type: "pi-web-card:update", card: snapshot })`.
pub fn web_card_update_ready(ready: bool) -> bool {
    ready
}

/// `if (ready && requestId) frameRef.current?.focus()` — a card that waits on the
/// person takes the keyboard, as the extension's panel would.
pub fn web_card_focuses(ready: bool, request_id: Option<&str>) -> bool {
    ready && request_id.is_some()
}

/// `error instanceof Error ? error.message : String(error)` — the caller passes
/// the message either way, so the result is the same string.
pub fn web_card_error_text(_is_error: bool, message: &str) -> String {
    message.to_string()
}

/// The iframe's height: `ready ? (fill ? "100%" : height) : 0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebCardHeight {
    Zero,
    Fill,
    Pixels(u32),
}

pub fn web_card_frame_height(ready: bool, fill: bool, height: f64) -> WebCardHeight {
    if !ready {
        return WebCardHeight::Zero;
    }
    if fill {
        return WebCardHeight::Fill;
    }
    let capped = height.min(WEB_CARD_MAX_HEIGHT as f64);
    WebCardHeight::Pixels(if capped < 0.0 { 0 } else { capped as u32 })
}

/// The iframe's fixed style values.
pub const WEB_CARD_DISPLAY: &str = "block";
pub const WEB_CARD_WIDTH: &str = "100%";
pub const WEB_CARD_FILL_HEIGHT: &str = "100%";
pub const WEB_CARD_ZERO_HEIGHT: u32 = 0;
pub const WEB_CARD_BORDER: &str = "none";
pub const WEB_CARD_BACKGROUND: &str = "transparent";

// TODO(untranslated): the JSX tree, the `iframe` element, `postMessage`,
// `getComputedStyle`, `MutationObserver`, `matchMedia`, `useMemo`/`useState`
// and `webCardShellHtml` (lib/web-card-shell.ts, translated separately) — DOM
// measurement and React rendering are not translated here.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn web_card_frame_matches_source() {
        assert_eq!(WEB_CARD_FRAME_COMPONENT, "WebCardFrame");
        assert_eq!(WEB_CARD_SANDBOX, "allow-scripts");
        assert_eq!(WEB_CARD_MODULE_ENDPOINT, "/api/web-plugins");
    }
    #[test]
    fn module_loading() {
        assert_eq!(
            web_card_module_url("a=1&b=2"),
            "/api/web-plugins?a=1&b=2"
        );
        assert_eq!(web_card_module_error(500), "Card module: HTTP 500");
        assert_eq!(web_card_module_cache_ms(true), Some(2_000));
        assert_eq!(web_card_module_cache_ms(false), None);
        assert_eq!(WEB_CARD_MODULE_CACHE, "no-store");
        assert_eq!(
            web_card_warning("Weather", "boom"),
            "[pi-web] web card Weather failed: boom"
        );
        assert_eq!(web_card_error_text(true, "boom"), "boom");
        assert_eq!(web_card_error_text(false, "boom"), "boom");
    }
    #[test]
    fn theme_reading() {
        assert_eq!(web_card_color_scheme("dark"), ColorScheme::Dark);
        assert_eq!(web_card_color_scheme("light dark"), ColorScheme::Dark);
        assert_eq!(web_card_color_scheme("light"), ColorScheme::Light);
        assert_eq!(web_card_color_scheme(""), ColorScheme::Light);
        let entries = vec![
            ("--bg".to_string(), " #fff ".to_string()),
            ("--text".to_string(), "  ".to_string()),
        ];
        assert_eq!(
            web_card_theme_entries(&entries),
            vec![("--bg".to_string(), "#fff".to_string())]
        );
        assert!(web_card_theme_changed("a", "b"));
        assert!(!web_card_theme_changed("a", "a"));
        assert!(web_card_waiting(Some("r")));
        assert!(!web_card_waiting(None));
    }
    #[test]
    fn message_routing() {
        assert!(web_card_frame_matches(true));
        assert!(!web_card_frame_matches(false));
        assert_eq!(
            web_card_message_action(WebCardFrameMessage::Ready, None),
            WebCardMessageAction::Ready
        );
        assert_eq!(
            web_card_message_action(
                WebCardFrameMessage::Error {
                    message: "bad".to_string()
                },
                None
            ),
            WebCardMessageAction::Fail("bad".to_string())
        );
        assert_eq!(
            web_card_message_action(WebCardFrameMessage::Resize { height: 2000.0 }, None),
            WebCardMessageAction::Resize(720.0)
        );
        assert_eq!(
            web_card_message_action(WebCardFrameMessage::Resize { height: 100.0 }, None),
            WebCardMessageAction::Resize(100.0)
        );
        assert_eq!(
            web_card_message_action(
                WebCardFrameMessage::Answer {
                    value: Some("v".to_string()),
                    cancelled: false
                },
                Some("r")
            ),
            WebCardMessageAction::Answer(Some("v".to_string()))
        );
        // Cancelled answers pass undefined.
        assert_eq!(
            web_card_message_action(
                WebCardFrameMessage::Answer {
                    value: Some("v".to_string()),
                    cancelled: true
                },
                Some("r")
            ),
            WebCardMessageAction::Answer(None)
        );
        // Without an open request the answer and message are dropped.
        assert_eq!(
            web_card_message_action(
                WebCardFrameMessage::Answer {
                    value: Some("v".to_string()),
                    cancelled: false
                },
                None
            ),
            WebCardMessageAction::Ignore
        );
        assert_eq!(
            web_card_message_action(
                WebCardFrameMessage::Message {
                    message: "m".to_string()
                },
                Some("r")
            ),
            WebCardMessageAction::Message("m".to_string())
        );
        assert_eq!(
            web_card_message_action(
                WebCardFrameMessage::Message {
                    message: "m".to_string()
                },
                None
            ),
            WebCardMessageAction::Ignore
        );
    }
    #[test]
    fn lifecycle() {
        assert!(web_card_should_fail(false));
        assert!(!web_card_should_fail(true));
        assert_eq!(
            web_card_failure(Some("r")),
            WebCardFailure {
                fall_back: true,
                failed: true
            }
        );
        assert!(!web_card_failure(None).fall_back);
        assert!(web_card_timeout_armed(false, true));
        assert!(!web_card_timeout_armed(true, true));
        assert!(!web_card_timeout_armed(false, false));
        assert_eq!(web_card_timeout_ms(), 5_000);
        assert_eq!(WEB_CARD_TIMEOUT_REASON, "did not start in time");
        assert!(web_card_init_ready(true, true, false));
        assert!(!web_card_init_ready(true, false, false));
        assert!(!web_card_init_ready(true, true, true));
        assert!(web_card_update_ready(true));
        assert!(!web_card_update_ready(false));
        assert!(web_card_focuses(true, Some("r")));
        assert!(!web_card_focuses(true, None));
        assert!(!web_card_focuses(false, Some("r")));
    }
    #[test]
    fn heights() {
        assert_eq!(web_card_frame_height(false, false, 300.0), WebCardHeight::Zero);
        assert_eq!(web_card_frame_height(false, true, 300.0), WebCardHeight::Zero);
        assert_eq!(web_card_frame_height(true, true, 300.0), WebCardHeight::Fill);
        assert_eq!(
            web_card_frame_height(true, false, 300.0),
            WebCardHeight::Pixels(300)
        );
        assert_eq!(
            web_card_frame_height(true, false, 900.0),
            WebCardHeight::Pixels(720)
        );
        assert_eq!(WEB_CARD_ZERO_HEIGHT, 0);
        assert_eq!(WEB_CARD_FILL_HEIGHT, "100%");
        assert_eq!(WEB_CARD_BACKGROUND, "transparent");
    }
}

/// `loadWebCardModule`'s decision: dedupe by the params' search string; a
/// miss fetches `/api/web-plugins?<search>` no-store.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WebCardModuleLoad {
    JoinInFlight,
    Fetch(String),
}

pub fn load_web_card_module(in_flight: &[String], search: &str) -> WebCardModuleLoad {
    if in_flight.iter().any(|key| key == search) {
        WebCardModuleLoad::JoinInFlight
    } else {
        WebCardModuleLoad::Fetch(web_card_module_url(search))
    }
}

