//! Translated from pi-web lib/web-card-shell.ts, data and all: the page a web
//! plugin's card runs in (ADR 0008) — a `srcDoc` iframe with
//! `sandbox="allow-scripts"` and never `allow-same-origin`, like the HTML
//! preview. The shell imports the card's module from a blob URL the page hands
//! it, calls its default export with the card, and talks to the page only by
//! `postMessage`.
//! `WEB_CARD_THEME_VARIABLES` (the 19 app theme variables a card gets: `--bg`,
//! `--bg-panel`, `--bg-hover`, `--bg-selected`, `--bg-subtle`, `--border`,
//! `--text`, `--text-muted`, `--text-dim`, `--accent`, `--accent-hover`,
//! `--accent-contrast`, `--user-bg`, `--tool-bg`, `--success`, `--warning`,
//! `--danger`, `--font-ui`, `--font-mono`), `WEB_CARD_MAX_MESSAGE_CHARS = 64 *
//! 1024` (a card's answer is JSON no longer than this; a bigger one is
//! dropped), `WEB_CARD_MAX_HEIGHT = 720`, `WEB_CARD_READY_TIMEOUT_MS = 5000`;
//! the snapshot/tool/message shapes; `frameJson(value)` — JSON-serializable
//! and at most the cap, else refused; `parseWebCardFrameMessage(data)` —
//! null for a non-object; `ready` → itself; `error` → the message when a
//! string cut to 2000 characters, else `"Card failed"`; `resize` → a finite
//! number, `max(0, ceil(height))`, else null; `answer` → `cancelled: true`
//! when so, else the value through `frameJson` (refused → null); `message` →
//! the value through `frameJson` when defined, else null; anything else null;
//! `SHELL_CSP`, `SHELL_SCRIPT` (plain ES2017 in the frame: old Safari 16.2
//! parses it, nothing goes through SWC — the `card` API with `done`, `cancel`
//! and `send` only while waiting, the theme applied from the snapshot, the
//! resize measured on the card's own box, the `init`/`update` messages, the
//! ready/error/resize/answer/message posts) and `SHELL_STYLE`;
//! `webCardShellHtml({ fill })` — the shell page, `class="fill"` when `fill`
//! (the card has the frame's whole height, a tab, instead of the frame fitting
//! the card).
//!
//! TODO(untranslated): the iframe, `Blob`/`URL.createObjectURL`, `import()`,
//! `ResizeObserver` and `postMessage` — the browser; the exact shell markup,
//! script, style, CSP, caps and message parsing are here.

pub const MODULE: &str = "lib/web-card-shell.ts";

/// The app theme's variables a card gets, read from the page's root.
pub const WEB_CARD_THEME_VARIABLES: [&str; 19] = [
    "--bg",
    "--bg-panel",
    "--bg-hover",
    "--bg-selected",
    "--bg-subtle",
    "--border",
    "--text",
    "--text-muted",
    "--text-dim",
    "--accent",
    "--accent-hover",
    "--accent-contrast",
    "--user-bg",
    "--tool-bg",
    "--success",
    "--warning",
    "--danger",
    "--font-ui",
    "--font-mono",
];

/// A card's answer is JSON no longer than this; a bigger one is dropped.
pub const WEB_CARD_MAX_MESSAGE_CHARS: usize = 64 * 1024;
/// The tallest a card's frame grows before it scrolls inside.
pub const WEB_CARD_MAX_HEIGHT: u32 = 720;
/// How long a card has to load its module and call back before the page gives
/// up on it.
pub const WEB_CARD_READY_TIMEOUT_MS: u64 = 5000;
/// The error message cut length and the fallback.
pub const MAX_ERROR_MESSAGE_CHARS: usize = 2000;
pub const CARD_FAILED_MESSAGE: &str = "Card failed";
/// The message types the two sides post.
pub const HOST_INIT: &str = "pi-web-card:init";
pub const HOST_UPDATE: &str = "pi-web-card:update";
pub const FRAME_READY: &str = "pi-web-card:ready";
pub const FRAME_ERROR: &str = "pi-web-card:error";
pub const FRAME_RESIZE: &str = "pi-web-card:resize";
pub const FRAME_ANSWER: &str = "pi-web-card:answer";
pub const FRAME_MESSAGE: &str = "pi-web-card:message";

/// The tool a card draws.
#[derive(Debug, Clone, PartialEq)]
pub struct WebCardTool {
    pub tool_call_id: String,
    pub name: String,
    /// `args: unknown` (its JSON text here).
    pub args_json: String,
    pub status: WebCardStatus,
    /// `result?: { content, details }` (JSON text).
    pub result_json: Option<String>,
}

/// The tool's status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebCardStatus {
    Running,
    Done,
    Error,
}

impl WebCardStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            WebCardStatus::Running => "running",
            WebCardStatus::Done => "done",
            WebCardStatus::Error => "error",
        }
    }
}

/// The snapshot a card sees.
#[derive(Debug, Clone, PartialEq)]
pub struct WebCardSnapshot {
    /// A tool's card: the call it draws.
    pub tool: Option<WebCardTool>,
    /// A command's card: the JSON the extension's `props()` returned last.
    pub props_json: Option<String>,
    pub theme: Vec<(String, String)>,
    pub color_scheme: ColorScheme,
    pub locale: String,
    pub waiting: bool,
}

/// The color scheme a card gets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorScheme {
    Light,
    Dark,
}

/// A message the frame sent, parsed.
#[derive(Debug, Clone, PartialEq)]
pub enum WebCardFrameMessage {
    Ready,
    Error { message: String },
    Resize { height: f64 },
    Answer { value: Option<String>, cancelled: bool },
    Message { message: String },
}

/// `frameJson(value)`: a JSON value within the size cap; anything else is
/// refused. The value is checked by its serialized length (passed in).
pub fn frame_json(serialized: Option<String>) -> Result<Option<String>, ()> {
    match serialized {
        None => Ok(None),
        // `serialized.length` is UTF-16 code units in JavaScript: an emoji is 2.
        Some(text) if text.encode_utf16().count() > WEB_CARD_MAX_MESSAGE_CHARS => Err(()),
        Some(text) => Ok(Some(text)),
    }
}

/// `String.prototype.slice(0, max)` on the UTF-16 code units: the error's
/// 2000-unit cap counts an emoji as 2 units.
pub fn truncate_utf16(value: &str, max: usize) -> String {
    let units: Vec<u16> = value.encode_utf16().take(max).collect();
    String::from_utf16_lossy(&units)
}

/// The raw fields a frame message may carry (already JSON-decoded by the
/// caller's message event).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RawFrameMessage {
    pub kind: Option<String>,
    pub message: Option<String>,
    pub height: Option<f64>,
    pub cancelled: Option<bool>,
    /// The `value` serialized as JSON, when the event carried one.
    pub value_json: Option<String>,
    /// The `message` field serialized as JSON (for the message type).
    pub message_json: Option<String>,
}

/// `parseWebCardFrameMessage(data)`: the parsed message, or null.
pub fn parse_web_card_frame_message(data: &RawFrameMessage) -> Option<WebCardFrameMessage> {
    match data.kind.as_deref() {
        Some(FRAME_READY) => Some(WebCardFrameMessage::Ready),
        Some(FRAME_ERROR) => Some(WebCardFrameMessage::Error {
            message: match &data.message {
                Some(message) => truncate_utf16(message, MAX_ERROR_MESSAGE_CHARS),
                None => CARD_FAILED_MESSAGE.to_string(),
            },
        }),
        Some(FRAME_RESIZE) => data
            .height
            .filter(|height| height.is_finite())
            .map(|height| WebCardFrameMessage::Resize {
                height: height.max(0.0).ceil(),
            }),
        Some(FRAME_ANSWER) => {
            if data.cancelled == Some(true) {
                return Some(WebCardFrameMessage::Answer {
                    value: None,
                    cancelled: true,
                });
            }
            match frame_json(data.value_json.clone()) {
                Ok(value) => Some(WebCardFrameMessage::Answer {
                    value,
                    cancelled: false,
                }),
                Err(()) => None,
            }
        }
        Some(FRAME_MESSAGE) => match frame_json(data.message_json.clone()) {
            Ok(Some(value)) => Some(WebCardFrameMessage::Message { message: value }),
            _ => None,
        },
        _ => None,
    }
}

/// `SHELL_CSP`: the shell's Content-Security-Policy.
pub fn shell_csp() -> String {
    [
        "default-src 'none'",
        "script-src 'unsafe-inline' blob:",
        "style-src 'unsafe-inline'",
        "img-src data: blob:",
        "font-src data:",
        "media-src data: blob:",
        "connect-src 'none'",
        "form-action 'none'",
        "base-uri 'none'",
    ]
    .join("; ")
}

/// `SHELL_SCRIPT`: the frame's script, plain ES2017.
pub const SHELL_SCRIPT: &str = r####"
(function () {
  var root = document.getElementById("card");
  var api = null;
  var state = null;
  var started = false;
  var lastHeight = -1;
  function post(message) { parent.postMessage(message, "*"); }
  function applyTheme(snapshot) {
    var style = document.documentElement.style;
    var theme = snapshot.theme || {};
    Object.keys(theme).forEach(function (name) { style.setProperty(name, theme[name]); });
    style.colorScheme = snapshot.colorScheme === "dark" ? "dark" : "light";
    document.documentElement.lang = snapshot.locale || "";
  }
  function card(snapshot) {
    return {
      el: root,
      tool: snapshot.tool,
      props: snapshot.props,
      theme: snapshot.theme,
      colorScheme: snapshot.colorScheme,
      locale: snapshot.locale,
      waiting: snapshot.waiting === true,
      done: function (value) {
        if (!state || !state.waiting) return false;
        state = Object.assign({}, state, { waiting: false });
        post({ type: "pi-web-card:answer", value: value });
        return true;
      },
      cancel: function () {
        if (!state || !state.waiting) return false;
        state = Object.assign({}, state, { waiting: false });
        post({ type: "pi-web-card:answer", cancelled: true });
        return true;
      },
      send: function (message) {
        if (!state || !state.waiting) return false;
        post({ type: "pi-web-card:message", message: message });
        return true;
      }
    };
  }
  // The card's own box, not the document's: a document is never shorter than its frame,
  // so its height could grow with the card but never shrink back.
  function measure() {
    var height = Math.ceil(root.getBoundingClientRect().height);
    if (height !== lastHeight) { lastHeight = height; post({ type: "pi-web-card:resize", height: height }); }
  }
  function fail(error) {
    post({ type: "pi-web-card:error", message: String(error && error.message ? error.message : error) });
  }
  window.addEventListener("error", function (event) { fail(event.error || event.message); });
  window.addEventListener("unhandledrejection", function (event) { fail(event.reason); });
  window.addEventListener("message", function (event) {
    if (event.source !== parent) return;
    var message = event.data;
    if (!message || typeof message !== "object") return;
    if (message.type === "pi-web-card:init" && !started) {
      started = true;
      state = message.card;
      applyTheme(state);
      var url = URL.createObjectURL(new Blob([message.code], { type: "text/javascript" }));
      import(url).then(function (module) {
        URL.revokeObjectURL(url);
        if (typeof module.default !== "function") throw new Error("A card module's default export must be a function");
        return module.default(card(state));
      }).then(function (handle) {
        api = handle && typeof handle === "object" ? handle : null;
        if (typeof ResizeObserver === "function") new ResizeObserver(measure).observe(root);
        measure();
        post({ type: "pi-web-card:ready" });
      }).catch(fail);
    } else if (message.type === "pi-web-card:update" && started) {
      state = message.card;
      applyTheme(state);
      try { if (api && typeof api.update === "function") api.update(card(state)); } catch (error) { fail(error); }
      measure();
    }
  });
})();
"####;

/// `SHELL_STYLE`: the frame's style.
pub const SHELL_STYLE: &str = r####"
html, body { margin: 0; padding: 0; background: transparent; }
body { color: var(--text); font-family: var(--font-ui, system-ui, sans-serif); font-size: 13px; line-height: 1.5; }
#card { padding: 8px 10px; }
html.fill, html.fill body { height: 100%; }
html.fill #card { box-sizing: border-box; min-height: 100%; }
"####;

/// `webCardShellHtml({ fill })`: the shell page. `fill` gives the card the
/// frame's whole height (a tab), instead of the frame fitting the card.
pub fn web_card_shell_html(fill: bool) -> String {
    let fill_attr = if fill { " class=\"fill\"" } else { "" };
    format!(
        concat!(
            "<!doctype html><html{fill}><head><meta charset=\"utf-8\">",
            "<meta http-equiv=\"Content-Security-Policy\" content=\"{csp}\">",
            "<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">",
            "<style>{style}</style></head>",
            "<body><div id=\"card\"></div><script>{script}</script></body></html>"
        ),
        fill = fill_attr,
        csp = shell_csp(),
        style = SHELL_STYLE,
        script = SHELL_SCRIPT,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_constants_match_source() {
        assert_eq!(WEB_CARD_THEME_VARIABLES.len(), 19);
        assert_eq!(WEB_CARD_THEME_VARIABLES[0], "--bg");
        assert_eq!(WEB_CARD_THEME_VARIABLES[18], "--font-mono");
        assert_eq!(WEB_CARD_MAX_MESSAGE_CHARS, 65_536);
        assert_eq!(WEB_CARD_MAX_HEIGHT, 720);
        assert_eq!(WEB_CARD_READY_TIMEOUT_MS, 5000);
        assert_eq!(MAX_ERROR_MESSAGE_CHARS, 2000);
        assert_eq!(CARD_FAILED_MESSAGE, "Card failed");
        assert_eq!(HOST_INIT, "pi-web-card:init");
        assert_eq!(FRAME_READY, "pi-web-card:ready");
        assert_eq!(WebCardStatus::Running.as_str(), "running");
    }

    #[test]
    fn the_csp_matches_source() {
        assert_eq!(
            shell_csp(),
            "default-src 'none'; script-src 'unsafe-inline' blob:; style-src 'unsafe-inline'; img-src data: blob:; font-src data:; media-src data: blob:; connect-src 'none'; form-action 'none'; base-uri 'none'"
        );
    }

    #[test]
    fn the_shell_script_and_style_match_source() {
        assert!(SHELL_SCRIPT.starts_with("\n(function () {"));
        assert!(SHELL_SCRIPT.contains("parent.postMessage(message, \"*\");"));
        assert!(SHELL_SCRIPT.contains("if (!state || !state.waiting) return false;"));
        assert!(SHELL_SCRIPT.contains("pi-web-card:init"));
        assert!(SHELL_SCRIPT.ends_with("})();\n"));
        assert!(SHELL_STYLE.contains("#card { padding: 8px 10px; }"));
        assert!(SHELL_STYLE.contains("html.fill #card"));
    }

    #[test]
    fn the_shell_html_matches_source() {
        let html = web_card_shell_html(false);
        assert!(html.starts_with("<!doctype html><html><head><meta charset=\"utf-8\">"));
        assert!(html.contains("<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none';"));
        assert!(html.contains("<style>"));
        assert!(html.contains("<div id=\"card\"></div><script>"));
        assert!(html.ends_with("</script></body></html>"));
        assert!(!html.contains("class=\"fill\""));

        // Fill mode adds the class.
        let fill = web_card_shell_html(true);
        assert!(fill.starts_with("<!doctype html><html class=\"fill\"><head>"));
    }

    #[test]
    fn the_frame_json_cap_matches_source() {
        // K ± 1: the cap is inclusive.
        let exact = "x".repeat(WEB_CARD_MAX_MESSAGE_CHARS);
        assert_eq!(frame_json(Some(exact.clone())), Ok(Some(exact)));
        let over = "x".repeat(WEB_CARD_MAX_MESSAGE_CHARS + 1);
        assert_eq!(frame_json(Some(over)), Err(()));
        // `undefined` stays undefined.
        assert_eq!(frame_json(None), Ok(None));
    }

    #[test]
    fn the_frame_message_parser_matches_source() {
        // Ready.
        let raw = RawFrameMessage {
            kind: Some(FRAME_READY.into()),
            ..Default::default()
        };
        assert_eq!(
            parse_web_card_frame_message(&raw),
            Some(WebCardFrameMessage::Ready)
        );
        // Error with and without a message.
        let raw = RawFrameMessage {
            kind: Some(FRAME_ERROR.into()),
            message: Some("boom".into()),
            ..Default::default()
        };
        assert_eq!(
            parse_web_card_frame_message(&raw),
            Some(WebCardFrameMessage::Error {
                message: "boom".into()
            })
        );
        let raw = RawFrameMessage {
            kind: Some(FRAME_ERROR.into()),
            message: None,
            ..Default::default()
        };
        assert_eq!(
            parse_web_card_frame_message(&raw),
            Some(WebCardFrameMessage::Error {
                message: "Card failed".into()
            })
        );
        // A long error message is cut at 2000 characters.
        let raw = RawFrameMessage {
            kind: Some(FRAME_ERROR.into()),
            message: Some("e".repeat(2500)),
            ..Default::default()
        };
        match parse_web_card_frame_message(&raw).unwrap() {
            WebCardFrameMessage::Error { message } => {
                assert_eq!(message.chars().count(), 2000)
            }
            _ => panic!("an error message"),
        }
        // Resize: finite, ceiled, at least 0.
        let raw = RawFrameMessage {
            kind: Some(FRAME_RESIZE.into()),
            height: Some(12.1),
            ..Default::default()
        };
        assert_eq!(
            parse_web_card_frame_message(&raw),
            Some(WebCardFrameMessage::Resize { height: 13.0 })
        );
        let raw = RawFrameMessage {
            kind: Some(FRAME_RESIZE.into()),
            height: Some(-5.0),
            ..Default::default()
        };
        assert_eq!(
            parse_web_card_frame_message(&raw),
            Some(WebCardFrameMessage::Resize { height: 0.0 })
        );
        // A non-finite height or none: null.
        let raw = RawFrameMessage {
            kind: Some(FRAME_RESIZE.into()),
            height: Some(f64::NAN),
            ..Default::default()
        };
        assert_eq!(parse_web_card_frame_message(&raw), None);
        let raw = RawFrameMessage {
            kind: Some(FRAME_RESIZE.into()),
            height: None,
            ..Default::default()
        };
        assert_eq!(parse_web_card_frame_message(&raw), None);
        // Answer: cancelled wins over a value.
        let raw = RawFrameMessage {
            kind: Some(FRAME_ANSWER.into()),
            cancelled: Some(true),
            value_json: Some("\"ignored\"".into()),
            ..Default::default()
        };
        assert_eq!(
            parse_web_card_frame_message(&raw),
            Some(WebCardFrameMessage::Answer {
                value: None,
                cancelled: true
            })
        );
        // Answer with a value.
        let raw = RawFrameMessage {
            kind: Some(FRAME_ANSWER.into()),
            value_json: Some("42".into()),
            ..Default::default()
        };
        assert_eq!(
            parse_web_card_frame_message(&raw),
            Some(WebCardFrameMessage::Answer {
                value: Some("42".into()),
                cancelled: false
            })
        );
        // An oversized answer value is refused.
        let raw = RawFrameMessage {
            kind: Some(FRAME_ANSWER.into()),
            value_json: Some("x".repeat(WEB_CARD_MAX_MESSAGE_CHARS + 1)),
            ..Default::default()
        };
        assert_eq!(parse_web_card_frame_message(&raw), None);
        // Message requires a defined value.
        let raw = RawFrameMessage {
            kind: Some(FRAME_MESSAGE.into()),
            message_json: None,
            ..Default::default()
        };
        assert_eq!(parse_web_card_frame_message(&raw), None);
        let raw = RawFrameMessage {
            kind: Some(FRAME_MESSAGE.into()),
            message_json: Some("{\"a\":1}".into()),
            ..Default::default()
        };
        assert_eq!(
            parse_web_card_frame_message(&raw),
            Some(WebCardFrameMessage::Message {
                message: "{\"a\":1}".into()
            })
        );
        // Unknown types: null.
        let raw = RawFrameMessage {
            kind: Some("other".into()),
            ..Default::default()
        };
        assert_eq!(parse_web_card_frame_message(&raw), None);
        assert_eq!(parse_web_card_frame_message(&RawFrameMessage::default()), None);
    }
}

#[cfg(test)]
mod web_card_shell_depth_tests {
    use super::*;

    #[test]
    fn frame_json_cap_counts_utf16_units() {
        // 65534 ASCII + one emoji (2 units) = 65536: at the cap, accepted.
        let exact = format!("{}😀", "x".repeat(WEB_CARD_MAX_MESSAGE_CHARS - 2));
        assert_eq!(exact.encode_utf16().count(), WEB_CARD_MAX_MESSAGE_CHARS);
        assert_eq!(exact.chars().count(), WEB_CARD_MAX_MESSAGE_CHARS - 1);
        assert_eq!(frame_json(Some(exact.clone())), Ok(Some(exact)));
        // One more unit is refused.
        let over = format!("{}😀", "x".repeat(WEB_CARD_MAX_MESSAGE_CHARS - 1));
        assert_eq!(over.encode_utf16().count(), WEB_CARD_MAX_MESSAGE_CHARS + 1);
        assert_eq!(frame_json(Some(over)), Err(()));
    }

    #[test]
    fn error_truncation_counts_utf16_units_and_falls_back_only_for_non_strings() {
        let message = format!("{}😀", "e".repeat(MAX_ERROR_MESSAGE_CHARS - 2));
        let raw = RawFrameMessage {
            kind: Some(FRAME_ERROR.into()),
            message: Some(message),
            ..Default::default()
        };
        match parse_web_card_frame_message(&raw).unwrap() {
            WebCardFrameMessage::Error { message } => {
                assert_eq!(message.encode_utf16().count(), MAX_ERROR_MESSAGE_CHARS);
            }
            _ => panic!("expected error"),
        }
        // Empty string is still a string: no fallback.
        let raw = RawFrameMessage {
            kind: Some(FRAME_ERROR.into()),
            message: Some(String::new()),
            ..Default::default()
        };
        assert_eq!(
            parse_web_card_frame_message(&raw),
            Some(WebCardFrameMessage::Error { message: String::new() })
        );
    }

    #[test]
    fn answer_and_message_parsers_handle_missing_and_empty_values() {
        // Answer with no value: value is null/None and cancelled false.
        let raw = RawFrameMessage {
            kind: Some(FRAME_ANSWER.into()),
            value_json: None,
            cancelled: Some(false),
            ..Default::default()
        };
        assert_eq!(
            parse_web_card_frame_message(&raw),
            Some(WebCardFrameMessage::Answer { value: None, cancelled: false })
        );
        // Answer cancelled false with oversized value is refused.
        let raw = RawFrameMessage {
            kind: Some(FRAME_ANSWER.into()),
            value_json: Some("x".repeat(WEB_CARD_MAX_MESSAGE_CHARS + 1)),
            cancelled: Some(false),
            ..Default::default()
        };
        assert_eq!(parse_web_card_frame_message(&raw), None);
        // Message with a JSON null text is defined and allowed.
        let raw = RawFrameMessage {
            kind: Some(FRAME_MESSAGE.into()),
            message_json: Some("null".into()),
            ..Default::default()
        };
        assert_eq!(
            parse_web_card_frame_message(&raw),
            Some(WebCardFrameMessage::Message { message: "null".into() })
        );
    }

    #[test]
    fn shell_script_posts_the_exact_message_type_names() {
        for name in [
            HOST_INIT,
            HOST_UPDATE,
            FRAME_READY,
            FRAME_ERROR,
            FRAME_RESIZE,
            FRAME_ANSWER,
            FRAME_MESSAGE,
        ] {
            assert!(SHELL_SCRIPT.contains(name), "missing {name}");
        }
        assert!(web_card_shell_html(true).contains("class=\"fill\""));
        assert!(!web_card_shell_html(false).contains("class=\"fill\""));
    }
}
