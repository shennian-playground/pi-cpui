//! Translated from pi-web `lib/web-plugins.ts`: web plugins (ADR 0008). A pi extension registers a
//! browser card for one of its tools with a message on pi's event bus, and hands a `ctx.ui.custom`
//! request to that card with another. A command's `custom()` names its card in the claim itself.
//! Nothing here is a pi-web setting: a card exists only where pi registered the tool or command, and
//! its module is read from inside that tool's or command's own folder.

use crate::lib::mcp_config_values::ConfigValue;

pub const MODULE: &str = "lib/web-plugins.ts";

/// The channel a tool's card is registered on.
pub const WEB_CARD_CHANNEL: &str = "pi-web/v1/tool-card";

/// The channel a `ctx.ui.custom` request hands its card over on.
pub const WEB_CLAIM_CHANNEL: &str = "pi-web/v1/claim-ui";

/// A card module is one self-contained file; bigger than this is refused.
pub const WEB_CARD_MAX_BYTES: u64 = 2 * 1024 * 1024;

/// `MODULE_EXTENSIONS`.
pub const MODULE_EXTENSIONS: [&str; 4] = [".js", ".mjs", ".ts", ".mts"];

/// `TYPESCRIPT_EXTENSIONS`: the extensions whose types are stripped before the browser runs them.
pub const TYPESCRIPT_EXTENSIONS: [&str; 2] = [".ts", ".mts"];

/// `TOOL_NAME_PATTERN`: `/^[A-Za-z0-9_.:-]{1,128}$/`.
pub fn is_web_card_tool_name(value: &str) -> bool {
    let length = value.chars().count();
    (1..=128).contains(&length)
        && value
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || "_.:-".contains(character))
}

/// `isEntry()`: a module path a card may name.
fn is_entry(entry: &str) -> bool {
    let length = entry.chars().count();
    (1..=1024).contains(&length) && !entry.contains('\0')
}

/// `WebCardRegistration`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebCardRegistration {
    pub tool: String,
    pub entry: String,
}

/// `WebCardModuleRef`: a card's module, read only inside its extension's own folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebCardModuleRef {
    /// The extension's own folder: its package root, or its extension file's directory.
    pub root: String,
    /// Absolute path of the module, inside `root`.
    pub entry: String,
}

/// `WebCard`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebCard {
    pub tool: String,
    pub root: String,
    pub entry: String,
}

/// Where a command's card shows: in the extension panel's place, or in a right-panel tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WebCardPlacement {
    Float,
    Panel,
}

impl WebCardPlacement {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Float => "float",
            Self::Panel => "panel",
        }
    }
}

/// `WebCardClaim`: a tool's call names the call, whose tool registered the card; a command's
/// `custom()` names its card's module and placement, and hands over two functions on pi's in-process
/// bus: `props()`, the JSON its card draws, and `onMessage`, what the card sends back.
pub enum WebCardClaim {
    ToolCall {
        tool_call_id: String,
    },
    Module {
        entry: String,
        placement: WebCardPlacement,
        props: Option<Box<dyn Fn() -> ConfigValue>>,
        on_message: Option<Box<dyn Fn(&ConfigValue)>>,
    },
}

impl std::fmt::Debug for WebCardClaim {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ToolCall { tool_call_id } => f
                .debug_struct("ToolCall")
                .field("tool_call_id", tool_call_id)
                .finish(),
            Self::Module {
                entry,
                placement,
                props,
                on_message,
            } => f
                .debug_struct("Module")
                .field("entry", entry)
                .field("placement", placement)
                .field("props", &props.is_some())
                .field("on_message", &on_message.is_some())
                .finish(),
        }
    }
}

/// `parseToolCardMessage()`.
pub fn parse_tool_card_message(data: &ConfigValue) -> Option<WebCardRegistration> {
    if data.as_object().is_none() {
        return None;
    }
    let tool = match data.get("tool") {
        Some(ConfigValue::String(tool)) if is_web_card_tool_name(tool) => tool.clone(),
        _ => return None,
    };
    let entry = match data.get("entry") {
        Some(ConfigValue::String(entry)) if is_entry(entry) => entry.clone(),
        _ => return None,
    };
    Some(WebCardRegistration { tool, entry })
}

/// `parseClaimMessage()`.
pub fn parse_claim_message(data: &ConfigValue) -> Option<WebCardClaim> {
    if data.as_object().is_none() {
        return None;
    }
    if !matches!(data.get("toolCallId"), None | Some(ConfigValue::Undefined)) {
        let id = match data.get("toolCallId") {
            Some(ConfigValue::String(id)) => id,
            _ => return None,
        };
        let length = id.chars().count();
        return if (1..=512).contains(&length) {
            Some(WebCardClaim::ToolCall {
                tool_call_id: id.clone(),
            })
        } else {
            None
        };
    }
    let entry = match data.get("entry") {
        Some(ConfigValue::String(entry)) if is_entry(entry) => entry.clone(),
        _ => return None,
    };
    let placement = match data.get("placement") {
        None | Some(ConfigValue::Undefined) => WebCardPlacement::Float,
        Some(ConfigValue::String(placement)) if placement == "float" => WebCardPlacement::Float,
        Some(ConfigValue::String(placement)) if placement == "panel" => WebCardPlacement::Panel,
        // `placement !== undefined && placement !== "float" && placement !== "panel"`.
        Some(ConfigValue::Null) => WebCardPlacement::Float,
        Some(ConfigValue::String(_)) => return None,
        Some(_) => return None,
    };
    // `typeof props === "function"`: pi hands over the functions themselves, which JSON cannot carry;
    // a host builds them from its own bus.
    //
    // TODO(untranslated): `props()` and `onMessage` are live functions pi puts on its in-process event
    // bus. The crate has no event bus; a caller attaches them to the claim it parsed.
    Some(WebCardClaim::Module {
        entry,
        placement,
        props: None,
        on_message: None,
    })
}

/// `WebPluginHost`: the host one session's resource loader shares its event bus with. It subscribes
/// before extensions load, so their default exports' registrations are heard; a reload runs them again
/// and the last registration for a tool wins. Claims are answered by the wrapper, which knows the
/// custom request being opened.
///
/// The source subscribes to the bus in its constructor; here the caller feeds each message in, which
/// is what the subscription does.
#[derive(Default)]
pub struct WebPluginHost {
    registrations: Vec<(String, String)>,
    claim_handler: Option<Box<dyn Fn(&WebCardClaim)>>,
}

impl WebPluginHost {
    pub fn new() -> Self {
        Self::default()
    }

    /// The `WEB_CARD_CHANNEL` subscription.
    pub fn handle_card_message(&mut self, data: &ConfigValue) {
        if let Some(registration) = parse_tool_card_message(data) {
            match self
                .registrations
                .iter_mut()
                .find(|(tool, _)| *tool == registration.tool)
            {
                Some(slot) => slot.1 = registration.entry,
                None => self
                    .registrations
                    .push((registration.tool, registration.entry)),
            }
        }
    }

    /// The `WEB_CLAIM_CHANNEL` subscription.
    pub fn handle_claim_message(&self, data: &ConfigValue) {
        if let Some(claim) = parse_claim_message(data) {
            if let Some(handler) = &self.claim_handler {
                handler(&claim);
            }
        }
    }

    pub fn on_claim(&mut self, handler: Option<Box<dyn Fn(&WebCardClaim)>>) {
        self.claim_handler = handler;
    }

    pub fn get_registrations(&self) -> &[(String, String)] {
        &self.registrations
    }
}

// The `node:path` calls this file makes. They are POSIX paths: a card's folder and module are paths pi
// hands over as strings, and pi's own paths are absolute.
//
// TODO(untranslated): `node:path` (`isAbsolute`, `resolve`, `relative`, `dirname`, `extname`) is the
// host's. These are its POSIX rules; a Windows path (`C:\…`) is recognised as absolute but is not
// otherwise normalised.

/// `path.isAbsolute()`.
pub fn is_absolute(path: &str) -> bool {
    if path.starts_with('/') {
        return true;
    }
    let bytes: Vec<char> = path.chars().collect();
    bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == ':'
        && (bytes[2] == '/' || bytes[2] == '\\')
}

/// `path.extname()`: the extension of the last segment, `""` when it has none.
pub fn extname(path: &str) -> String {
    let base = match path.rfind('/') {
        Some(index) => &path[index + 1..],
        None => path,
    };
    match base.rfind('.') {
        Some(index) if index > 0 => base[index..].to_string(),
        _ => String::new(),
    }
}

/// `path.dirname()`.
pub fn dirname(path: &str) -> String {
    match path.rfind('/') {
        Some(0) => "/".to_string(),
        Some(index) => path[..index].to_string(),
        None => ".".to_string(),
    }
}

/// The segments of an absolute path, `.` and `..` resolved, `..` past the root kept.
fn normalize(path: &str) -> Vec<String> {
    let mut segments: Vec<String> = Vec::new();
    for segment in path.split('/') {
        match segment {
            "" | "." => continue,
            // `..` never climbs past the root: `path.resolve("/a", "../../b")` is `/b`.
            ".." => {
                segments.pop();
            }
            other => segments.push(other.to_string()),
        }
    }
    segments
}

/// `path.resolve(root, entry)`.
pub fn resolve(root: &str, entry: &str) -> String {
    if is_absolute(entry) {
        return format!("/{}", normalize(entry).join("/"));
    }
    let joined = format!("{}/{}", root.trim_end_matches('/'), entry);
    format!("/{}", normalize(&joined).join("/"))
}

/// `path.relative(root, path)`: `None` when the two have nothing in common.
pub fn relative(root: &str, path: &str) -> Option<String> {
    let root = normalize(root);
    let path = normalize(path);
    let mut common = 0;
    while common < root.len() && common < path.len() && root[common] == path[common] {
        common += 1;
    }
    let mut parts: Vec<String> = Vec::new();
    for _ in common..root.len() {
        parts.push("..".to_string());
    }
    parts.extend(path[common..].iter().cloned());
    Some(parts.join("/"))
}

/// `isWithin()`: `path` is inside `root`, and not `root` itself.
fn is_within(root: &str, path: &str) -> bool {
    match relative(root, path) {
        Some(relation) => {
            !relation.is_empty() && !relation.starts_with("..") && !is_absolute(&relation)
        }
        None => false,
    }
}

/// `isSyntheticPath()`: a built-in or inline extension's path, which has no folder.
pub fn is_synthetic_path(path: &str) -> bool {
    path.starts_with("builtin:") || (path.starts_with('<') && path.ends_with('>'))
}

/// The `sourceInfo` an extension's tool carries.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SourceInfo {
    pub path: Option<String>,
    pub origin: Option<String>,
    pub base_dir: Option<String>,
}

impl SourceInfo {
    /// `sourceInfo` as the SDK hands it over.
    pub fn from_value(value: &ConfigValue) -> Self {
        let text = |key: &str| match value.get(key) {
            Some(ConfigValue::String(text)) => Some(text.clone()),
            _ => None,
        };
        Self {
            path: text("path"),
            origin: text("origin"),
            base_dir: text("baseDir"),
        }
    }
}

/// The folder a tool's card may read from. A package's extension has the package root as its
/// `baseDir` (pi's package manager sets both together). Any other extension is its own folder when pi
/// names a directory (an extension path given as a folder), else its file's directory, never the
/// shared extensions folder pi lists it from. Built-in and inline extensions have no folder.
///
/// `is_directory` is `statSync(path).isDirectory()`.
pub fn web_card_root(
    source_info: Option<&SourceInfo>,
    is_directory: &dyn Fn(&str) -> bool,
) -> Option<String> {
    let source_info = source_info?;
    let path = source_info.path.as_deref()?;
    if path.is_empty() || is_synthetic_path(path) || !is_absolute(path) {
        return None;
    }
    if source_info.origin.as_deref() == Some("package") {
        if let Some(base_dir) = source_info.base_dir.as_deref() {
            if is_absolute(base_dir) && (base_dir == path || is_within(base_dir, path)) {
                return Some(base_dir.to_string());
            }
        }
    }
    Some(if is_directory(path) {
        path.to_string()
    } else {
        dirname(path)
    })
}

/// `resolveWebCardModule()`: a card module named relative to the folder of the extension that
/// registered the tool or command: inside that folder, with a module's extension, or nothing.
pub fn resolve_web_card_module(
    source_info: Option<&SourceInfo>,
    entry: &str,
    is_directory: &dyn Fn(&str) -> bool,
) -> Option<WebCardModuleRef> {
    let root = web_card_root(source_info, is_directory)?;
    if is_absolute(entry) {
        return None;
    }
    let entry_path = resolve(&root, entry);
    if !is_within(&root, &entry_path) {
        return None;
    }
    if !MODULE_EXTENSIONS.contains(&extname(&entry_path).to_lowercase().as_str()) {
        return None;
    }
    Some(WebCardModuleRef {
        root,
        entry: entry_path,
    })
}

/// `isDirectoryPath()`: `statSync(path).isDirectory()`, false when the path does not exist.
///
/// TODO(untranslated): `node:fs.statSync()` is the host's, so `resolve_web_card_module()` and
/// `resolve_web_cards()` take its answer as `is_directory`.

/// The tool a card belongs to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolSource {
    pub name: String,
    pub source_info: Option<SourceInfo>,
}

/// The cards a session has: each registration whose tool the session has, resolved against that
/// tool's own folder. A registration for a tool pi did not register (disabled, untrusted, Chat only, a
/// side chat's allow-list) resolves to nothing.
pub fn resolve_web_cards(
    registrations: &[(String, String)],
    tools: &[ToolSource],
    is_directory: &dyn Fn(&str) -> bool,
) -> Vec<WebCard> {
    let mut cards = Vec::new();
    if registrations.is_empty() {
        return cards;
    }
    for (tool, entry) in registrations {
        let Some(info) = tools.iter().find(|candidate| candidate.name == *tool) else {
            continue;
        };
        if let Some(card) = resolve_web_card_module(info.source_info.as_ref(), entry, is_directory)
        {
            cards.push(WebCard {
                tool: tool.clone(),
                root: card.root,
                entry: card.entry,
            });
        }
    }
    cards
}

/// `globalThis.__piWebCardsByCwd`: a normal session's cards, kept for its folder in this process, so a
/// session read without a live runtime draws its past calls with the cards its folder last loaded.
static WEB_CARDS_BY_CWD: std::sync::Mutex<Vec<(String, Vec<WebCard>)>> =
    std::sync::Mutex::new(Vec::new());

/// `rememberWebCards()`.
pub fn remember_web_cards(cwd: &str, cards: &[WebCard]) {
    let mut by_cwd = WEB_CARDS_BY_CWD
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if cards.is_empty() {
        by_cwd.retain(|(key, _)| key != cwd);
        return;
    }
    match by_cwd.iter_mut().find(|(key, _)| key == cwd) {
        Some(slot) => slot.1 = cards.to_vec(),
        None => by_cwd.push((cwd.to_string(), cards.to_vec())),
    }
}

/// `recalledWebCards()`.
pub fn recalled_web_cards(cwd: &str) -> Vec<WebCard> {
    let by_cwd = WEB_CARDS_BY_CWD
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    by_cwd
        .iter()
        .find(|(key, _)| key == cwd)
        .map(|(_, cards)| cards.clone())
        .unwrap_or_default()
}

/// `WebCardModule`: the card's module as the browser runs it, or why it cannot be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WebCardModule {
    Ok { code: String, version: String },
    Err { status: u16, error: String },
}

/// A card module's file facts, as `statSync()` reports them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CardFileStats {
    pub is_file: bool,
    pub size: u64,
    /// `stats.mtimeMs`, truncated to whole milliseconds.
    pub mtime_ms: i64,
}

/// The file system `readWebCardModule()` reads through.
///
/// TODO(untranslated): `realpathSync()`, `statSync()` and `readFileSync()` are `node:fs`, and
/// `stripTypeScriptTypes(source, { mode: "strip" })` is `node:module`; the crate has no file system and
/// no TypeScript stripper. A host supplies them.
pub trait WebCardIo {
    fn realpath(&self, path: &str) -> Result<String, String>;
    fn stat(&self, path: &str) -> Result<CardFileStats, String>;
    fn read_text(&self, path: &str) -> Result<String, String>;
    /// `stripTypeScriptTypes(source, { mode: "strip" })`.
    fn strip_typescript_types(&self, source: &str) -> Result<String, String>;
}

/// `moduleCache`: a card module's code, keyed by its real path and its version.
static MODULE_CACHE: std::sync::Mutex<Vec<(String, String, String)>> =
    std::sync::Mutex::new(Vec::new());

/// `readWebCardModule()`: the card's module as the browser runs it: read only inside its extension's
/// real folder, a regular file, TypeScript with its types stripped as Node strips them (no
/// transforms, no bundling).
pub fn read_web_card_module(card: &WebCardModuleRef, io: &dyn WebCardIo) -> WebCardModule {
    let not_found = || WebCardModule::Err {
        status: 404,
        error: "Card module not found".to_string(),
    };
    let (Ok(real_root), Ok(real_entry)) = (io.realpath(&card.root), io.realpath(&card.entry))
    else {
        return not_found();
    };
    if !is_within(&real_root, &real_entry) {
        return not_found();
    }
    let Ok(stats) = io.stat(&real_entry) else {
        return not_found();
    };
    if !stats.is_file {
        return not_found();
    }
    if stats.size > WEB_CARD_MAX_BYTES {
        return WebCardModule::Err {
            status: 413,
            error: "Card module is too large".to_string(),
        };
    }
    let version = format!("{}-{}", stats.mtime_ms, stats.size);
    {
        let cache = MODULE_CACHE
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some((_, _, code)) = cache
            .iter()
            .find(|(path, key, _)| path == &real_entry && key == &version)
        {
            return WebCardModule::Ok {
                code: code.clone(),
                version,
            };
        }
    }
    let Ok(source) = io.read_text(&real_entry) else {
        return not_found();
    };
    let mut code = source.clone();
    if TYPESCRIPT_EXTENSIONS.contains(&extname(&real_entry).to_lowercase().as_str()) {
        match io.strip_typescript_types(&source) {
            Ok(stripped) => code = stripped,
            Err(error) => return WebCardModule::Err { status: 422, error },
        }
    }
    let mut cache = MODULE_CACHE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    match cache.iter_mut().find(|(path, _, _)| path == &real_entry) {
        Some(slot) => {
            slot.1 = version.clone();
            slot.2 = code.clone();
        }
        None => cache.push((real_entry, version.clone(), code.clone())),
    }
    WebCardModule::Ok { code, version }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn s(value: &str) -> ConfigValue {
        ConfigValue::String(value.to_string())
    }

    fn object(entries: Vec<(&str, ConfigValue)>) -> ConfigValue {
        ConfigValue::object(entries)
    }

    fn none(_path: &str) -> bool {
        false
    }

    #[test]
    fn a_tool_name_is_a_short_name_of_letters_digits_and_four_punctuation_marks() {
        for name in ["read_file", "mcp:acme.read", "a.b-c:d", "A1"] {
            assert!(is_web_card_tool_name(name), "{name}");
        }
        assert!(is_web_card_tool_name(&"a".repeat(128)));
        for name in ["", "a b", "tool/name", "café", &"a".repeat(129)[..]] {
            assert!(!is_web_card_tool_name(name), "{name}");
        }
    }

    #[test]
    fn a_registration_names_a_tool_and_a_module() {
        assert_eq!(
            parse_tool_card_message(&object(vec![
                ("tool", s("read_file")),
                ("entry", s("card.js"))
            ])),
            Some(WebCardRegistration {
                tool: "read_file".to_string(),
                entry: "card.js".to_string()
            })
        );
        for data in [
            object(vec![("entry", s("card.js"))]),
            object(vec![("tool", s("a b")), ("entry", s("card.js"))]),
            object(vec![("tool", s("read_file")), ("entry", s(""))]),
            object(vec![("tool", s("read_file")), ("entry", s("a\u{0}b"))]),
            object(vec![
                ("tool", s("read_file")),
                ("entry", s(&"a".repeat(1025))),
            ]),
            object(vec![
                ("tool", ConfigValue::Number(1.0)),
                ("entry", s("card.js")),
            ]),
            ConfigValue::Null,
            ConfigValue::Array(Vec::new()),
        ] {
            assert_eq!(parse_tool_card_message(&data), None, "{data:?}");
        }
    }

    #[test]
    fn a_claim_names_a_call_or_a_card() {
        match parse_claim_message(&object(vec![("toolCallId", s("call-1"))])) {
            Some(WebCardClaim::ToolCall { tool_call_id }) => assert_eq!(tool_call_id, "call-1"),
            other => panic!("{other:?}"),
        }
        // A call id that is not usable is refused, and the entry is not looked at.
        assert!(parse_claim_message(&object(vec![
            ("toolCallId", s("")),
            ("entry", s("card.js"))
        ]))
        .is_none());
        assert!(parse_claim_message(&object(vec![("toolCallId", s(&"a".repeat(513)))])).is_none());
        assert!(
            parse_claim_message(&object(vec![("toolCallId", ConfigValue::Number(1.0))])).is_none()
        );

        match parse_claim_message(&object(vec![("entry", s("card.js"))])) {
            Some(WebCardClaim::Module {
                entry, placement, ..
            }) => {
                assert_eq!(entry, "card.js");
                assert_eq!(placement, WebCardPlacement::Float, "float by default");
            }
            other => panic!("{other:?}"),
        }
        match parse_claim_message(&object(vec![
            ("entry", s("card.js")),
            ("placement", s("panel")),
        ])) {
            Some(WebCardClaim::Module { placement, .. }) => {
                assert_eq!(placement, WebCardPlacement::Panel)
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(WebCardPlacement::Float.as_str(), "float");
        assert_eq!(WebCardPlacement::Panel.as_str(), "panel");
        // A placement pi does not know is refused.
        for placement in [s("right"), s(""), ConfigValue::Bool(true)] {
            assert!(
                parse_claim_message(&object(vec![
                    ("entry", s("card.js")),
                    ("placement", placement.clone()),
                ]))
                .is_none(),
                "{placement:?}"
            );
        }
        assert!(parse_claim_message(&object(vec![("entry", s(""))])).is_none());
        assert!(parse_claim_message(&ConfigValue::Null).is_none());
    }

    #[test]
    fn the_host_hears_registrations_and_claims() {
        let mut host = WebPluginHost::new();
        host.handle_card_message(&object(vec![
            ("tool", s("read_file")),
            ("entry", s("one.js")),
        ]));
        host.handle_card_message(&object(vec![("tool", s("other")), ("entry", s("two.js"))]));
        // A reload registers again: the last registration for a tool wins.
        host.handle_card_message(&object(vec![
            ("tool", s("read_file")),
            ("entry", s("three.js")),
        ]));
        assert_eq!(
            host.get_registrations(),
            &[
                ("read_file".to_string(), "three.js".to_string()),
                ("other".to_string(), "two.js".to_string()),
            ]
        );
        // A message that is not a registration changes nothing.
        host.handle_card_message(&ConfigValue::Null);
        assert_eq!(host.get_registrations().len(), 2);

        // A claim reaches the handler the wrapper set.
        let seen = std::rc::Rc::new(RefCell::new(Vec::new()));
        let sink = seen.clone();
        host.on_claim(Some(Box::new(move |claim: &WebCardClaim| {
            sink.borrow_mut().push(format!("{claim:?}"));
        })));
        host.handle_claim_message(&object(vec![("toolCallId", s("call-1"))]));
        host.handle_claim_message(&ConfigValue::Null);
        let seen = seen.borrow();
        assert_eq!(seen.len(), 1, "only the claim is handed over");
        assert!(seen[0].contains("call-1"));
        // Without a handler nothing happens.
        host.on_claim(None);
        host.handle_claim_message(&object(vec![("toolCallId", s("call-2"))]));
        assert_eq!(seen.len(), 1);
    }

    #[test]
    fn the_path_helpers_are_the_nodes() {
        assert!(is_absolute("/work/card.js"));
        assert!(!is_absolute("card.js"));
        assert!(is_absolute("C:/work/card.js"));
        assert_eq!(extname("/work/card.js"), ".js");
        assert_eq!(extname("/work/card"), "");
        assert_eq!(extname("/work/.hidden"), "");
        assert_eq!(extname("/work/a.b.ts"), ".ts");
        assert_eq!(dirname("/work/ext/card.js"), "/work/ext");
        assert_eq!(dirname("/card.js"), "/");
        assert_eq!(dirname("card.js"), ".");
        assert_eq!(resolve("/work/ext", "card.js"), "/work/ext/card.js");
        assert_eq!(
            resolve("/work/ext", "./cards/card.js"),
            "/work/ext/cards/card.js"
        );
        assert_eq!(resolve("/work/ext", "../card.js"), "/work/card.js");
        assert_eq!(resolve("/work/ext", "../../../card.js"), "/card.js");
        assert_eq!(resolve("/work/ext", "/etc/card.js"), "/etc/card.js");
        assert_eq!(
            relative("/work/ext", "/work/ext/card.js").as_deref(),
            Some("card.js")
        );
        assert_eq!(relative("/work/ext", "/work/ext").as_deref(), Some(""));
        assert_eq!(
            relative("/work/ext", "/work/other/card.js").as_deref(),
            Some("../other/card.js")
        );
        assert_eq!(is_within("/work/ext", "/work/ext/card.js"), true);
        assert_eq!(is_within("/work/ext", "/work/ext"), false);
        assert_eq!(is_within("/work/ext", "/work/extras/card.js"), false);
    }

    #[test]
    fn only_a_real_folder_is_a_cards_root() {
        let is_directory = |path: &str| path == "/work/ext";
        // Built-in and inline extensions have no folder.
        for path in ["builtin:read_file", "<inline>", "", "relative/ext.js"] {
            let info = SourceInfo {
                path: Some(path.to_string()),
                ..SourceInfo::default()
            };
            assert_eq!(web_card_root(Some(&info), &is_directory), None, "{path}");
        }
        assert_eq!(web_card_root(None, &is_directory), None);
        // A package's extension uses the package root pi names.
        let package = SourceInfo {
            path: Some("/work/pkg/ext/index.js".to_string()),
            origin: Some("package".to_string()),
            base_dir: Some("/work/pkg".to_string()),
        };
        assert_eq!(
            web_card_root(Some(&package), &is_directory).as_deref(),
            Some("/work/pkg")
        );
        // A baseDir that does not hold the extension file is not used.
        let outside = SourceInfo {
            base_dir: Some("/etc".to_string()),
            ..package.clone()
        };
        assert_eq!(
            web_card_root(Some(&outside), &is_directory).as_deref(),
            Some("/work/pkg/ext"),
            "the extension file's own directory"
        );
        // A directory path is its own folder, else the file's directory.
        let info = SourceInfo {
            path: Some("/work/ext".to_string()),
            ..SourceInfo::default()
        };
        assert_eq!(
            web_card_root(Some(&info), &is_directory).as_deref(),
            Some("/work/ext")
        );
        let info = SourceInfo {
            path: Some("/work/ext/index.js".to_string()),
            ..SourceInfo::default()
        };
        assert_eq!(
            web_card_root(Some(&info), &is_directory).as_deref(),
            Some("/work/ext")
        );
    }

    #[test]
    fn a_card_module_is_resolved_inside_its_own_folder() {
        let info = SourceInfo {
            path: Some("/work/ext/index.js".to_string()),
            ..SourceInfo::default()
        };
        assert_eq!(
            resolve_web_card_module(Some(&info), "card.js", &none),
            Some(WebCardModuleRef {
                root: "/work/ext".to_string(),
                entry: "/work/ext/card.js".to_string()
            })
        );
        // A module's extension, in any case.
        assert!(resolve_web_card_module(Some(&info), "cards/CARD.TS", &none).is_some());
        for entry in [
            "card.txt",
            "card",
            "../card.js",
            "/etc/card.js",
            "a/../../card.js",
            "",
        ] {
            assert_eq!(
                resolve_web_card_module(Some(&info), entry, &none),
                None,
                "{entry}"
            );
        }
        assert_eq!(resolve_web_card_module(None, "card.js", &none), None);
    }

    #[test]
    fn only_a_tools_the_session_has_get_their_cards() {
        let tools = vec![
            ToolSource {
                name: "read_file".to_string(),
                source_info: Some(SourceInfo {
                    path: Some("/work/ext/index.js".to_string()),
                    ..SourceInfo::default()
                }),
            },
            ToolSource {
                name: "builtin".to_string(),
                source_info: Some(SourceInfo {
                    path: Some("builtin:builtin".to_string()),
                    ..SourceInfo::default()
                }),
            },
        ];
        let registrations = vec![
            ("read_file".to_string(), "card.js".to_string()),
            // A tool pi did not register (disabled, untrusted, Chat only) resolves to nothing.
            ("gone".to_string(), "card.js".to_string()),
            // A built-in extension has no folder.
            ("builtin".to_string(), "card.js".to_string()),
        ];
        let cards = resolve_web_cards(&registrations, &tools, &none);
        assert_eq!(
            cards,
            vec![WebCard {
                tool: "read_file".to_string(),
                root: "/work/ext".to_string(),
                entry: "/work/ext/card.js".to_string()
            }]
        );
        assert!(resolve_web_cards(&[], &tools, &none).is_empty());
    }

    #[test]
    fn a_folders_cards_are_remembered_for_a_session_without_a_runtime() {
        let card = WebCard {
            tool: "read_file".to_string(),
            root: "/work/ext".to_string(),
            entry: "/work/ext/card.js".to_string(),
        };
        remember_web_cards("/remembered/work", &[card.clone()]);
        assert_eq!(recalled_web_cards("/remembered/work"), vec![card]);
        assert!(recalled_web_cards("/nowhere").is_empty());
        // An empty answer forgets the folder.
        remember_web_cards("/remembered/work", &[]);
        assert!(recalled_web_cards("/remembered/work").is_empty());
    }

    /// A host whose files, real paths and stats the test sets up.
    struct FakeIo {
        real_paths: Vec<(String, String)>,
        files: Vec<(String, CardFileStats, String)>,
        strip_fails: bool,
        reads: RefCell<usize>,
    }

    impl FakeIo {
        fn new(files: Vec<(&str, CardFileStats, &str)>) -> Self {
            Self {
                real_paths: Vec::new(),
                files: files
                    .into_iter()
                    .map(|(path, stats, text)| (path.to_string(), stats, text.to_string()))
                    .collect(),
                strip_fails: false,
                reads: RefCell::new(0),
            }
        }
    }

    impl WebCardIo for FakeIo {
        fn realpath(&self, path: &str) -> Result<String, String> {
            match self.real_paths.iter().find(|(key, _)| key == path) {
                Some((_, target)) => Ok(target.clone()),
                None if self.files.iter().any(|(key, _, _)| key == path) => Ok(path.to_string()),
                // A folder the files live in.
                None if self
                    .files
                    .iter()
                    .any(|(key, _, _)| key.starts_with(&format!("{path}/"))) =>
                {
                    Ok(path.to_string())
                }
                None => Err(format!("ENOENT: {path}")),
            }
        }

        fn stat(&self, path: &str) -> Result<CardFileStats, String> {
            match self.files.iter().find(|(key, _, _)| key == path) {
                Some((_, stats, _)) => Ok(*stats),
                None => Err(format!("ENOENT: {path}")),
            }
        }

        fn read_text(&self, path: &str) -> Result<String, String> {
            *self.reads.borrow_mut() += 1;
            match self.files.iter().find(|(key, _, _)| key == path) {
                Some((_, _, text)) => Ok(text.clone()),
                None => Err(format!("ENOENT: {path}")),
            }
        }

        fn strip_typescript_types(&self, source: &str) -> Result<String, String> {
            if self.strip_fails {
                return Err("TypeScript stripping failed".to_string());
            }
            Ok(source.replace(": string", ""))
        }
    }

    fn stats(size: u64, mtime_ms: i64) -> CardFileStats {
        CardFileStats {
            is_file: true,
            size,
            mtime_ms,
        }
    }

    fn card(entry: &str) -> WebCardModuleRef {
        WebCardModuleRef {
            root: "/work/ext".to_string(),
            entry: entry.to_string(),
        }
    }

    #[test]
    fn a_card_module_is_read_and_its_types_stripped() {
        let io = FakeIo::new(vec![(
            "/work/ext/card-js.js",
            stats(10, 1_000),
            "export const a = 1;",
        )]);
        assert_eq!(
            read_web_card_module(&card("/work/ext/card-js.js"), &io),
            WebCardModule::Ok {
                code: "export const a = 1;".to_string(),
                version: "1000-10".to_string()
            }
        );
        let io = FakeIo::new(vec![(
            "/work/ext/card-ts.ts",
            stats(20, 2_000),
            "const name: string = 'a';",
        )]);
        assert_eq!(
            read_web_card_module(&card("/work/ext/card-ts.ts"), &io),
            WebCardModule::Ok {
                code: "const name = 'a';".to_string(),
                version: "2000-20".to_string()
            }
        );
        // The version is the file's mtime and size, so a second read reuses the code.
        let io = FakeIo::new(vec![(
            "/work/ext/cached.js",
            stats(5, 3_000),
            "export const cached = true;",
        )]);
        assert!(matches!(
            read_web_card_module(&card("/work/ext/cached.js"), &io),
            WebCardModule::Ok { .. }
        ));
        let first_reads = *io.reads.borrow();
        assert!(matches!(
            read_web_card_module(&card("/work/ext/cached.js"), &io),
            WebCardModule::Ok { .. }
        ));
        assert_eq!(*io.reads.borrow(), first_reads, "the cached code is reused");
    }

    #[test]
    fn a_module_outside_its_folder_or_too_large_is_refused() {
        let not_found = WebCardModule::Err {
            status: 404,
            error: "Card module not found".to_string(),
        };
        // The module does not exist.
        let io = FakeIo::new(Vec::new());
        assert_eq!(
            read_web_card_module(&card("/work/ext/card.js"), &io),
            not_found
        );
        // It resolves outside the folder, through a symbolic link.
        let mut io = FakeIo::new(vec![("/etc/card.js", stats(5, 1), "export const a = 1;")]);
        io.real_paths = vec![
            ("/work/ext".to_string(), "/work/ext".to_string()),
            ("/work/ext/card.js".to_string(), "/etc/card.js".to_string()),
        ];
        assert_eq!(
            read_web_card_module(&card("/work/ext/card.js"), &io),
            not_found
        );
        // It is not a regular file.
        let io = FakeIo::new(vec![(
            "/work/ext/dir.js",
            CardFileStats {
                is_file: false,
                size: 0,
                mtime_ms: 0,
            },
            "",
        )]);
        assert_eq!(
            read_web_card_module(&card("/work/ext/dir.js"), &io),
            not_found
        );
        // It is too large.
        let io = FakeIo::new(vec![(
            "/work/ext/big.js",
            stats(WEB_CARD_MAX_BYTES + 1, 1),
            "",
        )]);
        assert_eq!(
            read_web_card_module(&card("/work/ext/big.js"), &io),
            WebCardModule::Err {
                status: 413,
                error: "Card module is too large".to_string()
            }
        );
        // Stripping its types failed.
        let mut io = FakeIo::new(vec![("/work/ext/broken.ts", stats(5, 1), "const a: = 1;")]);
        io.strip_fails = true;
        assert_eq!(
            read_web_card_module(&card("/work/ext/broken.ts"), &io),
            WebCardModule::Err {
                status: 422,
                error: "TypeScript stripping failed".to_string()
            }
        );
        assert_eq!(WEB_CARD_MAX_BYTES, 2 * 1024 * 1024);
        assert_eq!(WEB_CARD_CHANNEL, "pi-web/v1/tool-card");
        assert_eq!(WEB_CLAIM_CHANNEL, "pi-web/v1/claim-ui");
    }
}

#[cfg(test)]
mod web_plugins_depth_tests {
    //! `parseClaimMessage()`, `webCardRoot()`, `resolveWebCardModule()` and `readWebCardModule()`
    //! from `web-plugins.ts`: the entry and id limits, the placement default, the package root rule,
    //! the module's extension, and the size and cache rules.
    use super::*;
    use std::cell::RefCell;

    fn s(value: &str) -> ConfigValue {
        ConfigValue::String(value.to_string())
    }

    fn object(entries: Vec<(&str, ConfigValue)>) -> ConfigValue {
        ConfigValue::object(entries)
    }

    fn none(_path: &str) -> bool {
        false
    }

    fn is_dir(_path: &str) -> bool {
        true
    }

    #[test]
    fn a_claim_names_a_call_or_a_module_with_a_placement() {
        // `toolCallId` wins, and is 1..=512 characters.
        let claim = parse_claim_message(&object(vec![("toolCallId", s("call-1"))])).unwrap();
        assert!(
            matches!(claim, WebCardClaim::ToolCall { tool_call_id } if tool_call_id == "call-1")
        );
        assert!(parse_claim_message(&object(vec![("toolCallId", s(""))])).is_none());
        assert!(parse_claim_message(&object(vec![("toolCallId", s(&"a".repeat(513)))])).is_none());
        assert!(
            parse_claim_message(&object(vec![("toolCallId", ConfigValue::Number(1.0))])).is_none()
        );
        // A module claim: the placement defaults to `float`; anything but the two names is refused.
        match parse_claim_message(&object(vec![("entry", s("card.js"))])).unwrap() {
            WebCardClaim::Module { placement, .. } => {
                assert_eq!(placement, WebCardPlacement::Float)
            }
            other => panic!("{other:?}"),
        }
        match parse_claim_message(&object(vec![
            ("entry", s("card.js")),
            ("placement", s("panel")),
        ]))
        .unwrap()
        {
            WebCardClaim::Module { placement, .. } => {
                assert_eq!(placement, WebCardPlacement::Panel)
            }
            other => panic!("{other:?}"),
        }
        assert!(parse_claim_message(&object(vec![
            ("entry", s("card.js")),
            ("placement", s("right")),
        ]))
        .is_none());
        // The entry obeys `isEntry()`: non-empty, at most 1024 characters, no NUL.
        assert!(parse_claim_message(&object(vec![("entry", s(""))])).is_none());
        assert!(parse_claim_message(&object(vec![("entry", s(&"a".repeat(1025)))])).is_none());
        assert!(parse_claim_message(&object(vec![("entry", s("a\0b"))])).is_none());
        assert!(parse_claim_message(&object(vec![("entry", ConfigValue::Bool(true))])).is_none());
    }

    #[test]
    fn a_cards_folder_is_the_package_root_or_the_extensions_own_directory() {
        // A package's extension: `baseDir` when it contains the path (or is it).
        let source_info = SourceInfo {
            path: Some("/pkgs/acme/ext/index.js".to_string()),
            origin: Some("package".to_string()),
            base_dir: Some("/pkgs/acme".to_string()),
        };
        assert_eq!(
            web_card_root(Some(&source_info), &none).as_deref(),
            Some("/pkgs/acme")
        );
        // A `baseDir` that does not contain the path is ignored: the file's directory is the root.
        let source_info = SourceInfo {
            base_dir: Some("/elsewhere".to_string()),
            ..source_info
        };
        assert_eq!(
            web_card_root(Some(&source_info), &none).as_deref(),
            Some("/pkgs/acme/ext")
        );
        // An extension path that is a directory is its own folder.
        let source_info = SourceInfo {
            path: Some("/ext/acme".to_string()),
            ..SourceInfo::default()
        };
        assert_eq!(
            web_card_root(Some(&source_info), &is_dir).as_deref(),
            Some("/ext/acme")
        );
        // Built-in and inline extensions have no folder, nor has a relative path or none at all.
        for path in ["builtin:acme", "<inline:1>", "ext/acme", ""] {
            let source_info = SourceInfo {
                path: Some(path.to_string()),
                ..SourceInfo::default()
            };
            assert_eq!(web_card_root(Some(&source_info), &is_dir), None, "{path}");
        }
        assert_eq!(web_card_root(None, &is_dir), None);
    }

    #[test]
    fn a_module_must_stay_inside_the_folder_with_a_module_extension() {
        let source_info = SourceInfo {
            path: Some("/ext/acme/index.js".to_string()),
            ..SourceInfo::default()
        };
        // Inside the folder, with a module's extension.
        assert_eq!(
            resolve_web_card_module(Some(&source_info), "card.ts", &none),
            Some(WebCardModuleRef {
                root: "/ext/acme".to_string(),
                entry: "/ext/acme/card.ts".to_string(),
            })
        );
        // `..` may not climb out, and an absolute entry is refused.
        assert_eq!(
            resolve_web_card_module(Some(&source_info), "../other/card.js", &none),
            None
        );
        assert_eq!(
            resolve_web_card_module(Some(&source_info), "/etc/card.js", &none),
            None
        );
        // Only a module's extension; the check is case-insensitive.
        assert_eq!(
            resolve_web_card_module(Some(&source_info), "card.json", &none),
            None
        );
        assert_eq!(
            resolve_web_card_module(Some(&source_info), "card.JS", &none).map(|card| card.entry),
            Some("/ext/acme/card.JS".to_string())
        );
        assert_eq!(resolve_web_card_module(None, "card.js", &none), None);
    }

    #[test]
    fn only_a_registered_tool_with_a_folder_gets_a_card() {
        let registrations = vec![
            ("read_file".to_string(), "card.js".to_string()),
            ("gone".to_string(), "card.js".to_string()),
        ];
        let tools = vec![ToolSource {
            name: "read_file".to_string(),
            source_info: Some(SourceInfo {
                path: Some("/ext/acme/index.js".to_string()),
                ..SourceInfo::default()
            }),
        }];
        let cards = resolve_web_cards(&registrations, &tools, &none);
        assert_eq!(
            cards,
            vec![WebCard {
                tool: "read_file".to_string(),
                root: "/ext/acme".to_string(),
                entry: "/ext/acme/card.js".to_string(),
            }]
        );
        // A tool pi did not register resolves to nothing.
        assert!(resolve_web_cards(&registrations[1..], &tools, &none).is_empty());
        assert!(resolve_web_cards(&[], &tools, &none).is_empty());
    }

    /// A file system holding one module, recording what was stripped.
    struct FakeIo {
        files: RefCell<Vec<(String, String)>>,
        size: u64,
        mtime_ms: i64,
        real: RefCell<Vec<(String, String)>>,
        stripped: RefCell<usize>,
    }

    impl WebCardIo for FakeIo {
        fn realpath(&self, path: &str) -> Result<String, String> {
            self.real
                .borrow()
                .iter()
                .find(|(key, _)| key == path)
                .map(|(_, value)| value.clone())
                .ok_or_else(|| format!("ENOENT: {path}"))
        }
        fn stat(&self, path: &str) -> Result<CardFileStats, String> {
            if self.files.borrow().iter().any(|(key, _)| key == path) {
                Ok(CardFileStats {
                    is_file: true,
                    size: self.size,
                    mtime_ms: self.mtime_ms,
                })
            } else {
                Err(format!("ENOENT: {path}"))
            }
        }
        fn read_text(&self, path: &str) -> Result<String, String> {
            self.files
                .borrow()
                .iter()
                .find(|(key, _)| key == path)
                .map(|(_, text)| text.clone())
                .ok_or_else(|| format!("ENOENT: {path}"))
        }
        fn strip_typescript_types(&self, source: &str) -> Result<String, String> {
            *self.stripped.borrow_mut() += 1;
            Ok(source.replace(": string", ""))
        }
    }

    /// One module at `/ext/acme/<name>`, whose real path is `/real/acme/<name>`.
    fn io(name: &str, text: &str) -> FakeIo {
        FakeIo {
            files: RefCell::new(vec![(format!("/real/acme/{name}"), text.to_string())]),
            size: 10,
            mtime_ms: 1_700_000_000_000,
            real: RefCell::new(vec![
                ("/ext/acme".to_string(), "/real/acme".to_string()),
                (format!("/ext/acme/{name}"), format!("/real/acme/{name}")),
            ]),
            stripped: RefCell::new(0),
        }
    }

    #[test]
    fn a_typescript_module_is_stripped_and_cached_by_its_version() {
        let card = WebCardModuleRef {
            root: "/ext/acme".to_string(),
            entry: "/ext/acme/card.ts".to_string(),
        };
        let fs = io("card.ts", "const name: string = \"x\";");
        match read_web_card_module(&card, &fs) {
            WebCardModule::Ok { code, version } => {
                assert_eq!(code, "const name = \"x\";");
                // `${Math.trunc(stats.mtimeMs)}-${stats.size}`.
                assert_eq!(version, "1700000000000-10");
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(*fs.stripped.borrow(), 1);
        // The same version comes from the cache: nothing is read or stripped again.
        let fs = io("card.ts", "const name: string = \"x\";");
        assert!(matches!(
            read_web_card_module(&card, &fs),
            WebCardModule::Ok { .. }
        ));
        assert_eq!(*fs.stripped.borrow(), 0);
    }

    #[test]
    fn a_missing_escaped_or_oversized_module_is_refused() {
        let card = WebCardModuleRef {
            root: "/ext/acme".to_string(),
            entry: "/ext/acme/card.js".to_string(),
        };
        // The real entry escapes the real root.
        let fs = FakeIo {
            files: RefCell::new(vec![("/real/other.js".to_string(), "x".to_string())]),
            size: 1,
            mtime_ms: 0,
            real: RefCell::new(vec![
                ("/ext/acme".to_string(), "/real/acme".to_string()),
                (
                    "/ext/acme/card.js".to_string(),
                    "/real/other.js".to_string(),
                ),
            ]),
            stripped: RefCell::new(0),
        };
        match read_web_card_module(&card, &fs) {
            WebCardModule::Err { status, error } => {
                assert_eq!(status, 404);
                assert_eq!(error, "Card module not found");
            }
            other => panic!("{other:?}"),
        }
        // Over the size limit.
        let mut fs = io("card.js", "x");
        fs.size = WEB_CARD_MAX_BYTES + 1;
        match read_web_card_module(&card, &fs) {
            WebCardModule::Err { status, error } => {
                assert_eq!(status, 413);
                assert_eq!(error, "Card module is too large");
            }
            other => panic!("{other:?}"),
        }
        // A path that cannot be resolved.
        let fs = io("card.js", "x");
        let missing = WebCardModuleRef {
            root: "/ext/acme".to_string(),
            entry: "/ext/acme/gone.js".to_string(),
        };
        assert!(matches!(
            read_web_card_module(&missing, &fs),
            WebCardModule::Err { status: 404, .. }
        ));
    }
}
