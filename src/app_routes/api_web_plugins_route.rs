//! Translated from pi-web app/api/web-plugins/route.ts (route core).
//!
//! GET /api/web-plugins?session=<id>&cwd=<cwd>             the session's web
//! cards (ADR 0008)
//! GET …&tool=<name>  one card's module, as the browser runs it
//! GET …&request=<id> the module a command's open custom request named
//!
//! A live session answers with its own cards: what its extensions registered
//! for the tools pi registered. A session read without a runtime gets the
//! cards its folder's last normal session loaded in this process, or none. A
//! command's card exists only while its request is open in a live session.
//! Nothing here starts a session, and only a file a loaded extension named,
//! inside its tool's or command's own folder, is ever read.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/web-plugins/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const WEB_PLUGINS_DYNAMIC: &str = "force-dynamic";

/// The query parameters the route reads.
pub const WEB_PLUGINS_QUERY_PARAMS: [&str; 4] = ["request", "session", "cwd", "tool"];

/// The 404 bodies.
pub const WEB_PLUGINS_NO_REQUEST_CARD: &str = "No card for this request";
pub const WEB_PLUGINS_NO_TOOL_CARD: &str = "No card for this tool";
pub const WEB_PLUGINS_NOT_FOUND_STATUS: u16 = 404;

/// The card list answer's key and its cache header.
pub const WEB_PLUGINS_CARDS_KEY: &str = "cards";
pub const WEB_PLUGINS_CACHE_CONTROL: &str = "no-store";

/// The module response headers, in source order.
pub const WEB_PLUGINS_MODULE_CONTENT_TYPE: &str = "text/javascript; charset=utf-8";
pub const WEB_PLUGINS_MODULE_CACHE_CONTROL: &str = "no-store";
pub const WEB_PLUGINS_MODULE_NOSNIFF: &str = "nosniff";
/// Opened directly, the module is text in a sandbox, never a script of this
/// origin.
pub const WEB_PLUGINS_MODULE_CSP: &str = "sandbox; default-src 'none'";
pub const WEB_PLUGINS_MODULE_VERSION_HEADER: &str = "X-Card-Version";

/// `sessionCards(sessionId, cwd)`: a live session answers with its own cards;
/// otherwise the folder's recalled cards, or none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardSource {
    Live,
    Recalled,
    None,
}

pub fn card_source(session_id: Option<&str>, live: bool, cwd: Option<&str>) -> CardSource {
    if session_id.is_some() && live {
        return CardSource::Live;
    }
    if cwd.is_some() {
        CardSource::Recalled
    } else {
        CardSource::None
    }
}

/// `{ cards: Array.from(cards.keys()).sort() }` — the card tool names, sorted
/// by UTF-16 code unit order as JS sorts strings.
pub fn card_names(names: &[String]) -> Vec<String> {
    let mut sorted = names.to_vec();
    sorted.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    sorted
}

/// `isWebCardToolName(tool) ? cards.get(tool) : undefined` — a name that is
/// not a web-card tool has no card.
pub fn tool_card_lookup(tool: &str, is_card_tool: bool) -> bool {
    is_card_tool && !tool.is_empty()
}

/// The GET flow, in source order: RequestCard (the `request` parameter answers
/// the module, or 404 when no live session holds it), CardList (no `tool`),
/// ToolCard (404 when the tool has no card), Module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebPluginsDecision {
    RequestCard,
    RequestCardMissing,
    CardList,
    ToolCard,
    ToolCardMissing,
    Module,
}

pub fn web_plugins_decision(
    request_present: bool,
    request_card_found: bool,
    tool_present: bool,
    tool_card_found: bool,
) -> WebPluginsDecision {
    if request_present {
        return if request_card_found {
            WebPluginsDecision::RequestCard
        } else {
            WebPluginsDecision::RequestCardMissing
        };
    }
    if !tool_present {
        return WebPluginsDecision::CardList;
    }
    if !tool_card_found {
        return WebPluginsDecision::ToolCardMissing;
    }
    WebPluginsDecision::Module
}

/// `readWebCardModule(card)`: `loaded.ok` false answers `{ error: loaded.error }`
/// with `loaded.status`; true answers the code with the module headers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModuleOutcome {
    Error,
    Code,
}

pub fn module_outcome(ok: bool) -> ModuleOutcome {
    if ok {
        ModuleOutcome::Code
    } else {
        ModuleOutcome::Error
    }
}

/// The module response headers: the type, `no-store`, `nosniff`, the sandbox
/// policy and the card version.
pub fn module_headers(version: &str) -> Vec<(String, String)> {
    vec![
        ("Content-Type".to_string(), WEB_PLUGINS_MODULE_CONTENT_TYPE.to_string()),
        ("Cache-Control".to_string(), WEB_PLUGINS_MODULE_CACHE_CONTROL.to_string()),
        ("X-Content-Type-Options".to_string(), WEB_PLUGINS_MODULE_NOSNIFF.to_string()),
        ("Content-Security-Policy".to_string(), WEB_PLUGINS_MODULE_CSP.to_string()),
        (WEB_PLUGINS_MODULE_VERSION_HEADER.to_string(), version.to_string()),
    ]
}

// TODO(untranslated): getLiveRpcSession (lib/rpc-manager.ts), isWebCardToolName/
// readWebCardModule/recalledWebCards and the WebCard/WebCardModuleRef types
// (lib/web-plugins.ts), and NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn sources() {
        assert_eq!(card_source(Some("s"), true, None), CardSource::Live);
        assert_eq!(card_source(Some("s"), false, Some("/c")), CardSource::Recalled);
        assert_eq!(card_source(None, false, Some("/c")), CardSource::Recalled);
        assert_eq!(card_source(None, false, None), CardSource::None);
        assert_eq!(card_source(Some("s"), false, None), CardSource::None);
    }
    #[test]
    fn card_names_sorted() {
        let names = vec!["b".to_string(), "a".to_string(), "c".to_string()];
        assert_eq!(card_names(&names), vec!["a".to_string(), "b".to_string(), "c".to_string()]);
        assert!(card_names(&[]).is_empty());
    }
    #[test]
    fn decisions() {
        assert_eq!(web_plugins_decision(true, true, false, false), WebPluginsDecision::RequestCard);
        assert_eq!(web_plugins_decision(true, false, false, false), WebPluginsDecision::RequestCardMissing);
        assert_eq!(web_plugins_decision(false, false, false, false), WebPluginsDecision::CardList);
        assert_eq!(web_plugins_decision(false, false, true, false), WebPluginsDecision::ToolCardMissing);
        assert_eq!(web_plugins_decision(false, false, true, true), WebPluginsDecision::Module);
        assert_eq!(module_outcome(true), ModuleOutcome::Code);
        assert_eq!(module_outcome(false), ModuleOutcome::Error);
        assert!(tool_card_lookup("t", true));
        assert!(!tool_card_lookup("t", false));
    }
    #[test]
    fn texts_and_headers() {
        assert_eq!(WEB_PLUGINS_NO_REQUEST_CARD, "No card for this request");
        assert_eq!(WEB_PLUGINS_NO_TOOL_CARD, "No card for this tool");
        assert_eq!(WEB_PLUGINS_CARDS_KEY, "cards");
        assert_eq!(WEB_PLUGINS_QUERY_PARAMS, ["request", "session", "cwd", "tool"]);
        assert_eq!(module_headers("v1")[0].1, "text/javascript; charset=utf-8");
        assert_eq!(module_headers("v1")[3].1, "sandbox; default-src 'none'");
        assert_eq!(module_headers("v1")[4], (WEB_PLUGINS_MODULE_VERSION_HEADER.to_string(), "v1".to_string()));
        assert_eq!(WEB_PLUGINS_DYNAMIC, "force-dynamic");
    }
}
