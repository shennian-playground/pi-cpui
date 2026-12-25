//! Translated from pi-web `lib/mcp-import-json.ts`: JSON shapes of other MCP clients, mapped onto
//! pi's schema.
//!
//! The `mcpServers` family (Claude Desktop and Code, Cursor, Windsurf, Cline, Gemini, Copilot, pi
//! itself), VS Code (`servers` + `inputs`), Zed (`context_servers`), opencode (`mcp`), single
//! server objects and maps of them, and an MCP registry `server.json`. Only known keys are read;
//! every other key is dropped with a note, so nothing unknown reaches mcp.json.

use crate::lib::mcp_config_values::ConfigValue;
use crate::lib::mcp_import_core::{
    is_loopback_redirect_uri, name_from_package, parse_url, parse_value, resolve_mcp_exposure,
    set_literal_url, source_text, timeout_from_milliseconds, timeout_from_seconds,
    timeout_guessing_unit, McpImportFormat, McpImportNote, Segment, ServerDraft, ValueGrammar,
    VsCodeInput, GEMINI_GRAMMAR, LITERAL_GRAMMAR, OPENCODE_GRAMMAR, UNION_GRAMMAR,
};
use crate::lib::mcp_secrets::is_secret_name;

pub const MODULE: &str = "lib/mcp-import-json.ts";

/// The JSON family an entry came from: which keys and grammars apply.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryFlavor {
    McpServers,
    VsCode,
    Zed,
    Opencode,
}

impl EntryFlavor {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::McpServers => "mcp-servers",
            Self::VsCode => "vscode",
            Self::Zed => "zed",
            Self::Opencode => "opencode",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct EntryContext {
    pub source: McpImportFormat,
    pub flavor: EntryFlavor,
    /// Values are pi syntax (the "this is a pi config" toggle).
    pub raw_pi: bool,
    pub inputs: Vec<VsCodeInput>,
}

impl EntryContext {
    pub fn new(source: McpImportFormat, flavor: EntryFlavor, raw_pi: bool) -> Self {
        Self {
            source,
            flavor,
            raw_pi,
            inputs: Vec::new(),
        }
    }
}

/// A server read from the paste, or the note that says why it is not one.
#[derive(Clone, Debug, PartialEq)]
pub enum EntryOutcome {
    Draft(Box<ServerDraft>),
    Note(McpImportNote),
}

/// Keys that only Gemini's `settings.json` uses; its `$NAME` is a reference, unlike Claude's.
pub const GEMINI_KEYS: [&str; 8] = [
    "httpUrl",
    "trust",
    "includeTools",
    "excludeTools",
    "authProviderType",
    "targetAudience",
    "targetServiceAccount",
    "tcp",
];

fn has_key(entry: &ConfigValue, key: &str) -> bool {
    entry.has(key)
}

fn string_at(entry: &ConfigValue, key: &str) -> Option<String> {
    entry
        .get(key)
        .and_then(|value| value.as_str())
        .map(|value| value.to_string())
}

/// Keys only Cline (and its fork Roo Code) write; their `timeout` is in seconds.
pub fn is_cline_entry(entry: &ConfigValue) -> bool {
    ["autoApprove", "alwaysAllow", "transportType"]
        .iter()
        .any(|key| has_key(entry, key))
        || string_at(entry, "type").as_deref() == Some("streamableHttp")
}

pub fn is_gemini_entry(entry: &ConfigValue) -> bool {
    if GEMINI_KEYS.iter().any(|key| has_key(entry, key)) {
        return true;
    }
    match entry.get("oauth") {
        Some(oauth) if oauth.as_object().is_some() => [
            "redirectUri",
            "authorizationUrl",
            "tokenUrl",
            "audiences",
            "tokenParamName",
        ]
        .iter()
        .any(|key| has_key(oauth, key)),
        _ => false,
    }
}

/// Whether a JSON value looks like one server entry of any client.
pub fn looks_like_server(value: &ConfigValue) -> bool {
    if value.as_object().is_none() {
        return false;
    }
    match value.get("command") {
        Some(ConfigValue::String(command)) if !command.is_empty() => return true,
        Some(ConfigValue::Array(items))
            if items
                .first()
                .is_some_and(|first| matches!(first, ConfigValue::String(_))) =>
        {
            return true
        }
        Some(command)
            if command.as_object().is_some()
                && command.get("path").and_then(|path| path.as_str()).is_some() =>
        {
            return true
        }
        _ => {}
    }
    ["url", "serverUrl", "httpUrl"]
        .iter()
        .any(|key| value.get(key).and_then(|url| url.as_str()).is_some())
}

pub fn grammar_for(context: &EntryContext, entry: &ConfigValue) -> ValueGrammar {
    match context.flavor {
        EntryFlavor::Zed => LITERAL_GRAMMAR,
        EntryFlavor::Opencode => OPENCODE_GRAMMAR,
        EntryFlavor::VsCode => UNION_GRAMMAR,
        EntryFlavor::McpServers => {
            if is_gemini_entry(entry) {
                GEMINI_GRAMMAR
            } else {
                UNION_GRAMMAR
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Transport {
    Stdio,
    Http,
    Sse,
    Ws,
    Unknown,
}

/// `readType()`: `type.toLowerCase().replace(/[-_]/g, "")`, as the transports name it.
pub fn read_type(kind: &str) -> Transport {
    let normalized = kind.to_ascii_lowercase().replace(['-', '_'], "");
    match normalized.as_str() {
        "stdio" | "local" => Transport::Stdio,
        "http" | "streamablehttp" | "remote" => Transport::Http,
        "sse" => Transport::Sse,
        "ws" | "wss" | "websocket" => Transport::Ws,
        _ => Transport::Unknown,
    }
}

/// The streamable HTTP address next to a legacy `/sse` one (`…/sse` → `…/mcp`), which the test
/// then confirms.
pub fn sibling_mcp_url(url: &str) -> Option<String> {
    let parsed = parse_url(url)?;
    let path = parsed.pathname.trim_end_matches('/');
    let prefix = path.strip_suffix("/sse")?;
    let mut sibling = parsed.clone();
    sibling.pathname = format!("{prefix}/mcp");
    Some(crate::lib::mcp_import_core::url_to_string(&sibling))
}

pub fn sse_refusal(server: Option<&str>, url: Option<&str>) -> McpImportNote {
    let suggested = url.and_then(sibling_mcp_url);
    let mut note = McpImportNote::new("sse-transport");
    if let Some(server) = server {
        note.params.push(("server".to_string(), server.to_string()));
    }
    if let Some(url) = url {
        note.params.push(("url".to_string(), url.to_string()));
    }
    if let Some(suggested) = suggested {
        note.params.push(("suggestedUrl".to_string(), suggested));
    }
    note
}

fn server_param(name: Option<&str>) -> Vec<(String, String)> {
    name.map(|name| vec![("server".to_string(), name.to_string())])
        .unwrap_or_default()
}

fn note_with(code: &str, params: Vec<(String, String)>) -> McpImportNote {
    McpImportNote {
        code: code.to_string(),
        params,
    }
}

/// `String(value)` for a string, number or boolean.
pub fn as_string(value: &ConfigValue) -> Option<String> {
    match value {
        ConfigValue::String(text) => Some(text.clone()),
        ConfigValue::Number(number) => Some(crate::lib::mcp_import_core::format_number(*number)),
        ConfigValue::Bool(value) => Some(value.to_string()),
        _ => None,
    }
}

/// `take()`: the value of a key, recording that the key was read.
struct Take<'a> {
    entry: &'a ConfigValue,
    used: Vec<String>,
}

impl<'a> Take<'a> {
    fn new(entry: &'a ConfigValue) -> Self {
        Self {
            entry,
            used: Vec::new(),
        }
    }

    fn take(&mut self, key: &str) -> Option<ConfigValue> {
        self.used.push(key.to_string());
        match self.entry.get(key) {
            Some(ConfigValue::Undefined) | None => None,
            Some(value) => Some(value.clone()),
        }
    }
}

/// `value(text, resolved)`: the segments of a source value, noting pi syntax in another client's
/// file.
fn value_of(
    draft: &mut ServerDraft,
    context: &EntryContext,
    grammar: ValueGrammar,
    text: &str,
    resolved: bool,
) -> Vec<Segment> {
    if context.raw_pi {
        return source_text(text, true);
    }
    // `!command`, `$$` and `$!` mean something only in pi's own mcp.json.
    if resolved && context.flavor == EntryFlavor::McpServers && looks_like_pi_config(text) {
        draft.note_plain("looks-like-pi-config");
    }
    parse_value(text, grammar, resolved)
}

/// `/^!|\$\$|\$!/`: text that starts a pi command or uses a pi escape.
fn looks_like_pi_config(text: &str) -> bool {
    text.starts_with('!') || text.contains("$$") || text.contains("$!")
}

/// Maps one server entry onto a draft. `name` is the key it was listed under; a string `name`
/// inside the entry (VS Code install JSON) is used when there is none.
pub fn map_server_entry(
    name: Option<&str>,
    entry: &ConfigValue,
    context: &EntryContext,
) -> EntryOutcome {
    if entry.as_object().is_none() {
        return EntryOutcome::Note(note_with("no-command-or-url", server_param(name)));
    }
    let mut take = Take::new(entry);
    let grammar = grammar_for(context, entry);
    let own_name = take.take("name");
    let server_name = name.map(|name| name.to_string()).or_else(|| {
        own_name
            .as_ref()
            .and_then(|value| value.as_str())
            .map(|value| value.to_string())
    });
    let mut draft = ServerDraft::new(context.source, context.raw_pi);
    draft.name = server_name.clone();
    draft.inputs = if context.inputs.is_empty() {
        None
    } else {
        Some(context.inputs.clone())
    };
    let own_inputs = take.take("inputs");
    if let Some(ConfigValue::Array(inputs)) = own_inputs {
        let mut merged = context.inputs.clone();
        merged.extend(read_inputs(&ConfigValue::Array(inputs)));
        draft.inputs = Some(merged);
    }

    // Transport.
    let raw_type = take.take("type");
    let command = take.take("command");
    let url_value = ["httpUrl", "url", "serverUrl"]
        .iter()
        .filter_map(|key| take.take(key))
        .find(|value| matches!(value, ConfigValue::String(_)))
        .and_then(|value| as_string(&value));
    if entry.has("tcp") {
        return EntryOutcome::Note(note_with(
            "websocket-transport",
            server_param(server_name.as_deref()),
        ));
    }
    let mut transport: Option<Transport> = None;
    if let Some(raw_type) = &raw_type {
        transport = Some(match raw_type.as_str() {
            Some(kind) => read_type(kind),
            None => Transport::Unknown,
        });
        if transport == Some(Transport::Unknown) {
            let mut params = server_param(server_name.as_deref());
            params.push(("type".to_string(), raw_type_text(raw_type)));
            return EntryOutcome::Note(note_with("unsupported-transport", params));
        }
    }
    let has_command = match &command {
        Some(ConfigValue::String(command)) => !command.is_empty(),
        Some(ConfigValue::Array(_)) => true,
        Some(value) => value.as_object().is_some(),
        None => false,
    };
    let has_url = url_value.is_some();
    if transport == Some(Transport::Sse) {
        return EntryOutcome::Note(sse_refusal(server_name.as_deref(), url_value.as_deref()));
    }
    if transport == Some(Transport::Ws) {
        let mut params = server_param(server_name.as_deref());
        if let Some(url) = &url_value {
            params.push(("url".to_string(), url.clone()));
        }
        return EntryOutcome::Note(note_with("websocket-transport", params));
    }
    if transport.is_none() {
        if has_command && has_url {
            return EntryOutcome::Note(note_with(
                "ambiguous-command-and-url",
                server_param(server_name.as_deref()),
            ));
        }
        if let Some(url) = &url_value {
            if sibling_mcp_url(url).is_some() {
                return EntryOutcome::Note(sse_refusal(server_name.as_deref(), Some(url)));
            }
            transport = Some(Transport::Http);
            if context.flavor == EntryFlavor::McpServers
                && entry.get("url").and_then(|url| url.as_str()).is_some()
                && entry.get("httpUrl").and_then(|url| url.as_str()).is_none()
            {
                draft.note_plain("transport-guessed");
            }
        } else if has_command {
            transport = Some(Transport::Stdio);
        } else {
            return EntryOutcome::Note(note_with(
                "no-command-or-url",
                server_param(server_name.as_deref()),
            ));
        }
    }
    match transport {
        Some(Transport::Stdio) | Some(Transport::Http) => {}
        other => {
            let mut params = server_param(server_name.as_deref());
            params.push((
                "type".to_string(),
                raw_type.as_ref().map(raw_type_text).unwrap_or_default(),
            ));
            let _ = other;
            return EntryOutcome::Note(note_with("unsupported-transport", params));
        }
    }
    if (transport == Some(Transport::Stdio) && !has_command)
        || (transport == Some(Transport::Http) && !has_url)
    {
        return EntryOutcome::Note(note_with(
            "no-command-or-url",
            server_param(server_name.as_deref()),
        ));
    }
    draft.transport = match transport {
        Some(Transport::Stdio) => Some("stdio"),
        _ => Some("http"),
    };

    match transport {
        Some(Transport::Stdio) => {
            if let Some(problem) =
                map_stdio(&mut draft, entry, &command, &mut take, context, grammar)
            {
                return EntryOutcome::Note(problem);
            }
        }
        _ => {
            let url = url_value.clone().unwrap_or_default();
            map_http(&mut draft, entry, &url, &mut take, context, grammar);
        }
    }

    // Options both transports share.
    let timeout = take.take("timeout");
    if let Some(timeout) = &timeout {
        let number = match timeout {
            ConfigValue::Number(number) => Some(*number),
            _ => None,
        };
        if context.raw_pi {
            match number {
                Some(number) if number > 0.0 => draft.timeout = Some(number as u64),
                _ => draft.note("timeout-dropped", &[("value", raw_type_text(timeout))]),
            }
        } else if context.flavor == EntryFlavor::Opencode {
            // opencode's timeout bounds fetching the tool list, not each request.
            draft.note("timeout-dropped", &[("value", raw_type_text(timeout))]);
        } else if is_gemini_entry(entry) {
            timeout_from_milliseconds(&mut draft, number);
        } else if is_cline_entry(entry) {
            timeout_from_seconds(&mut draft, number);
        } else {
            timeout_guessing_unit(&mut draft, number);
        }
    }
    let enabled = take.take("enabled");
    let disabled = take.take("disabled");
    let enabled_false = matches!(enabled, Some(ConfigValue::Bool(false)));
    let disabled_true = matches!(disabled, Some(ConfigValue::Bool(true)));
    if enabled_false || disabled_true {
        draft.enabled = Some(false);
        draft.note_plain("imported-disabled");
    } else if enabled
        .as_ref()
        .is_some_and(|value| value.as_bool().is_none())
        || disabled
            .as_ref()
            .is_some_and(|value| value.as_bool().is_none())
    {
        draft.note(
            "dropped-key",
            &[(
                "key",
                if enabled.is_some() {
                    "enabled"
                } else {
                    "disabled"
                }
                .to_string(),
            )],
        );
    }
    // An old exposure name pi still accepts (`codemode-deferred`) is written as what it now
    // means.
    let exposure = take.take("exposure");
    if let Some(exposure) = &exposure {
        match resolve_mcp_exposure(exposure.as_str()) {
            Some(resolved) => draft.exposure = Some(resolved),
            None => draft.note(
                "invalid-exposure-dropped",
                &[("value", raw_type_text(exposure))],
            ),
        }
    }
    let tool_exposure = take.take("toolExposure");
    if let Some(tool_exposure) = &tool_exposure {
        let resolved: Option<Vec<(String, Option<&'static str>)>> =
            tool_exposure.as_object().map(|entries| {
                entries
                    .iter()
                    .map(|(tool, value)| (tool.clone(), resolve_mcp_exposure(value.as_str())))
                    .collect()
            });
        match resolved {
            Some(resolved) if resolved.iter().all(|(_, value)| value.is_some()) => {
                draft.tool_exposure = Some(
                    resolved
                        .into_iter()
                        .map(|(tool, value)| (tool, value.unwrap_or("codemode")))
                        .collect(),
                );
            }
            _ => draft.note(
                "invalid-exposure-dropped",
                &[("value", "toolExposure".to_string())],
            ),
        }
    }
    // pi 1.8: the MCP revision to speak, `"auto"` (the default) or `"2026-07-28"`.
    let protocol = take.take("protocol");
    match protocol.as_ref().and_then(|value| value.as_str()) {
        Some("auto") => draft.protocol = Some("auto"),
        Some("2026-07-28") => draft.protocol = Some("2026-07-28"),
        _ => {
            if protocol.is_some() {
                draft.note("dropped-key", &[("key", "protocol".to_string())]);
            }
        }
    }
    if !context.raw_pi
        && (exposure.is_some() || tool_exposure.is_some() || draft.protocol.is_some())
    {
        draft.note_plain("looks-like-pi-config");
    }
    // pi lists the server with its description in the system prompt. Only pi syntax, which the
    // user writes, carries it: another client's text would reach the prompt unseen in the
    // preview.
    if context.raw_pi {
        let description = take.take("description");
        match &description {
            Some(ConfigValue::String(text)) => draft.description = Some(text.clone()),
            Some(_) => draft.note("dropped-key", &[("key", "description".to_string())]),
            None => {}
        }
    }
    let include = take.take("includeTools");
    let exclude = take.take("excludeTools");
    map_tool_filters(&mut draft, include.as_ref(), exclude.as_ref());

    for key in entry.entries() {
        if !take.used.iter().any(|used| *used == key.0) {
            draft.note("dropped-key", &[("key", key.0.clone())]);
        }
    }
    EntryOutcome::Draft(Box::new(draft))
}

/// `String(value)`, as a note's parameters carry it.
fn raw_type_text(value: &ConfigValue) -> String {
    match value {
        ConfigValue::String(text) => text.clone(),
        ConfigValue::Number(number) => crate::lib::mcp_import_core::format_number(*number),
        ConfigValue::Bool(value) => value.to_string(),
        ConfigValue::Null => "null".to_string(),
        ConfigValue::Undefined => "undefined".to_string(),
        _ => "[object Object]".to_string(),
    }
}

/// `splitShellWords()` from `lib/shell-words.ts` (not in this line's manifest): words with their
/// quotes and escapes removed, `None` when a quote is unterminated or a shell operator or
/// substitution is found.
///
/// TODO(untranslated): `lib/shell-words.ts` — this is a minimal splitter for the one place the
/// importer needs it (Cursor install links put a whole command line into `command`).
pub fn split_shell_words(text: &str) -> Option<Vec<String>> {
    let mut words: Vec<String> = Vec::new();
    let mut word = String::new();
    let mut started = false;
    let mut chars = text.chars().peekable();
    while let Some(character) = chars.next() {
        match character {
            '\'' => {
                started = true;
                loop {
                    match chars.next() {
                        Some('\'') => break,
                        Some(inner) => word.push(inner),
                        None => return None,
                    }
                }
            }
            '"' => {
                started = true;
                loop {
                    match chars.next() {
                        Some('"') => break,
                        Some('\\') => match chars.next() {
                            Some(escaped @ ('"' | '\\' | '$' | '`')) => word.push(escaped),
                            Some(other) => {
                                word.push('\\');
                                word.push(other);
                            }
                            None => return None,
                        },
                        Some(inner) => word.push(inner),
                        None => return None,
                    }
                }
            }
            '\\' => match chars.next() {
                Some(escaped) => {
                    started = true;
                    word.push(escaped);
                }
                None => return None,
            },
            character if character.is_whitespace() => {
                if started {
                    words.push(std::mem::take(&mut word));
                    started = false;
                }
            }
            '|' | '&' | ';' | '<' | '>' | '(' | ')' => return None,
            '$' => match chars.peek() {
                Some('(') | Some('{') => return None,
                _ => {
                    started = true;
                    word.push(character);
                }
            },
            '`' => return None,
            character => {
                started = true;
                word.push(character);
            }
        }
    }
    if started {
        words.push(word);
    }
    Some(words)
}

fn map_stdio(
    draft: &mut ServerDraft,
    entry: &ConfigValue,
    command: &Option<ConfigValue>,
    take: &mut Take<'_>,
    context: &EntryContext,
    grammar: ValueGrammar,
) -> Option<McpImportNote> {
    let mut command_text: Option<String> = None;
    let mut args = take.take("args");
    let mut env = if context.flavor == EntryFlavor::Opencode {
        take.take("environment")
    } else {
        take.take("env")
    };
    if context.flavor == EntryFlavor::Opencode && env.is_none() {
        env = take.take("env");
    }
    match command {
        Some(ConfigValue::Array(words)) => {
            // opencode: the command and its arguments in one array.
            let all_strings = !words.is_empty()
                && words
                    .iter()
                    .all(|word| matches!(word, ConfigValue::String(_)));
            if !all_strings {
                let mut params = server_param(draft.name.as_deref());
                params.push(("problem".to_string(), "args".to_string()));
                return Some(note_with("invalid-config", params));
            }
            command_text = words
                .first()
                .and_then(|word| word.as_str())
                .map(|word| word.to_string());
            let mut combined: Vec<ConfigValue> = words.iter().skip(1).cloned().collect();
            if let Some(ConfigValue::Array(existing)) = &args {
                combined.extend(existing.clone());
            }
            args = Some(ConfigValue::Array(combined));
        }
        Some(value) if value.as_object().is_some() => {
            // Zed's older `"command": { "path", "args", "env" }`.
            command_text = value
                .get("path")
                .and_then(|path| path.as_str())
                .map(|path| path.to_string());
            if args.is_none() {
                args = value.get("args").cloned();
            }
            if env.is_none() {
                env = value.get("env").cloned();
            }
            for (key, _) in value.entries() {
                if !["path", "args", "env"].contains(&key.as_str()) {
                    draft.note("dropped-key", &[("key", format!("command.{key}"))]);
                }
            }
        }
        Some(ConfigValue::String(text)) => command_text = Some(text.clone()),
        _ => {}
    }
    let Some(command_text) = command_text.filter(|text| !text.is_empty()) else {
        return Some(note_with(
            "no-command-or-url",
            server_param(draft.name.as_deref()),
        ));
    };

    let mut arg_list: Vec<ConfigValue> = match &args {
        Some(ConfigValue::Array(items)) => items.clone(),
        None => Vec::new(),
        Some(_) => {
            let mut params = server_param(draft.name.as_deref());
            params.push(("problem".to_string(), "args".to_string()));
            return Some(note_with("invalid-config", params));
        }
    };
    let mut command_text = command_text;
    if arg_list.is_empty()
        && command_text.chars().any(char::is_whitespace)
        && !starts_with_path(&command_text)
    {
        // Cursor install links put a whole command line into `command`.
        if let Some(words) = split_shell_words(command_text.trim()) {
            if words.len() > 1 {
                draft.note("command-split", &[("command", command_text.clone())]);
                command_text = words[0].clone();
                arg_list.extend(
                    words[1..]
                        .iter()
                        .map(|word| ConfigValue::String(word.clone())),
                );
            }
        }
    }
    let segments = value_of(draft, context, grammar, &command_text, false);
    draft.command = Some(segments);
    for (index, arg) in arg_list.iter().enumerate() {
        let Some(text) = as_string(arg) else {
            let mut params = server_param(draft.name.as_deref());
            params.push(("problem".to_string(), "args".to_string()));
            params.push(("index".to_string(), index.to_string()));
            return Some(note_with("invalid-config", params));
        };
        let segments = value_of(draft, context, grammar, &text, false);
        draft.args.push(segments);
    }
    if let Some(env) = &env {
        let Some(entries) = env.as_object() else {
            let mut params = server_param(draft.name.as_deref());
            params.push(("problem".to_string(), "env".to_string()));
            return Some(note_with("invalid-config", params));
        };
        for (key, raw) in entries {
            if matches!(raw, ConfigValue::Null) {
                // VS Code unsets an inherited variable with null; pi cannot.
                draft.note("env-null-dropped", &[("name", key.clone())]);
                continue;
            }
            let Some(text) = as_string(raw) else {
                draft.note("dropped-key", &[("key", format!("env.{key}"))]);
                continue;
            };
            if !matches!(raw, ConfigValue::String(_)) {
                draft.note("env-value-stringified", &[("name", key.clone())]);
            }
            if text.is_empty() && is_secret_name(key) {
                draft.env.push((
                    key.clone(),
                    vec![Segment::Prompt {
                        id: format!("env.{key}"),
                        reason: crate::lib::mcp_import_core::McpImportFieldReason::Empty,
                        label: key.clone(),
                        from: String::new(),
                        secret: true,
                        description: None,
                        default_value: None,
                        optional: false,
                        options: Vec::new(),
                    }],
                ));
                continue;
            }
            let segments = value_of(draft, context, grammar, &text, true);
            draft.env.push((key.clone(), segments));
        }
    }
    let cwd = take.take("cwd");
    match &cwd {
        Some(ConfigValue::String(cwd)) if !cwd.is_empty() => {
            draft.cwd = Some(value_of(draft, context, grammar, cwd, false));
        }
        Some(ConfigValue::String(_)) | None => {}
        Some(_) => draft.note("dropped-key", &[("key", "cwd".to_string())]),
    }
    for key in ["headers", "oauth", "auth", "url", "httpUrl", "serverUrl"] {
        if entry.has(key) {
            take.take(key);
            draft.note("dropped-key", &[("key", key.to_string())]);
        }
    }
    let _ = entry;
    None
}

/// `/^(?:[A-Za-z]:[\\/]|[\\/]|~[\\/]|\.{1,2}[\\/])/`: a command that is already a path.
fn starts_with_path(text: &str) -> bool {
    let trimmed = text.trim();
    let chars: Vec<char> = trimmed.chars().collect();
    if chars.len() >= 3
        && chars[0].is_ascii_alphabetic()
        && chars[1] == ':'
        && matches!(chars[2], '/' | '\\')
    {
        return true;
    }
    if matches!(chars.first(), Some('/') | Some('\\') | Some('~')) {
        return matches!(chars.first(), Some('/') | Some('\\'))
            || matches!(chars.get(1), Some('/') | Some('\\'));
    }
    if matches!(chars.first(), Some('.')) {
        let dots = chars
            .iter()
            .take_while(|character| **character == '.')
            .count();
        if dots <= 2 {
            return matches!(chars.get(dots), Some('/') | Some('\\'));
        }
    }
    false
}

fn map_http(
    draft: &mut ServerDraft,
    entry: &ConfigValue,
    url: &str,
    take: &mut Take<'_>,
    context: &EntryContext,
    grammar: ValueGrammar,
) {
    let headers = take.take("headers");
    let url_segments = value_of(draft, context, grammar, url, false);
    let has_authorization = headers
        .as_ref()
        .and_then(|headers| headers.as_object())
        .is_some_and(|entries| {
            entries
                .iter()
                .any(|(key, _)| key.to_ascii_lowercase() == "authorization")
        });
    if url_segments.len() == 1 && matches!(url_segments[0], Segment::Text { .. }) {
        set_literal_url(draft, url, has_authorization);
    } else {
        draft.url = Some(url_segments);
    }
    if let Some(headers) = &headers {
        if let Some(entries) = headers.as_object() {
            for (key, raw) in entries {
                let Some(text) = as_string(raw) else {
                    draft.note("dropped-key", &[("key", format!("headers.{key}"))]);
                    continue;
                };
                if text.trim().is_empty() {
                    if key.to_ascii_lowercase() == "authorization" {
                        // An empty Authorization header is still sent, and it turns OAuth off.
                        draft.note_plain("empty-authorization-dropped");
                    } else if is_secret_name(key) {
                        draft.headers.push((
                            key.clone(),
                            vec![Segment::Prompt {
                                id: format!("headers.{key}"),
                                reason: crate::lib::mcp_import_core::McpImportFieldReason::Empty,
                                label: key.clone(),
                                from: String::new(),
                                secret: true,
                                description: None,
                                default_value: None,
                                optional: true,
                                options: Vec::new(),
                            }],
                        ));
                    } else {
                        draft.headers.push((key.clone(), Vec::new()));
                    }
                    continue;
                }
                let segments = value_of(draft, context, grammar, &text, true);
                draft.headers.push((key.clone(), segments));
            }
        } else {
            draft.note("dropped-key", &[("key", "headers".to_string())]);
        }
    }

    let oauth = take.take("oauth");
    let auth = take.take("auth");
    match &oauth {
        Some(ConfigValue::Bool(false)) => draft.note_plain("oauth-disable-unsupported"),
        Some(oauth) if oauth.as_object().is_some() => {
            map_oauth(draft, oauth, context, grammar, "oauth.")
        }
        Some(_) => draft.note("dropped-key", &[("key", "oauth".to_string())]),
        None => {}
    }
    if let Some(auth) = &auth {
        if auth.as_object().is_some() {
            // Cursor: { CLIENT_ID, CLIENT_SECRET, scopes }.
            let mut translated = Vec::new();
            if let Some(client_id) = auth.get("CLIENT_ID") {
                translated.push(("clientId", client_id.clone()));
            }
            if let Some(client_secret) = auth.get("CLIENT_SECRET") {
                translated.push(("clientSecret", client_secret.clone()));
            }
            if let Some(scopes) = auth.get("scopes") {
                translated.push(("scopes", scopes.clone()));
            }
            let translated = ConfigValue::Object(
                translated
                    .into_iter()
                    .map(|(key, value)| (key.to_string(), value))
                    .collect(),
            );
            map_oauth(draft, &translated, context, grammar, "auth.");
            for (key, _) in auth.entries() {
                if !["CLIENT_ID", "CLIENT_SECRET", "scopes"].contains(&key.as_str()) {
                    draft.note("oauth-option-dropped", &[("key", format!("auth.{key}"))]);
                }
            }
        } else {
            draft.note("dropped-key", &[("key", "auth".to_string())]);
        }
    }
    for key in ["command", "args", "env", "environment", "cwd"] {
        if entry.has(key) {
            take.take(key);
            draft.note("dropped-key", &[("key", key.to_string())]);
        }
    }
}

fn map_oauth(
    draft: &mut ServerDraft,
    oauth: &ConfigValue,
    context: &EntryContext,
    grammar: ValueGrammar,
    prefix: &str,
) {
    let Some(entries) = oauth.as_object() else {
        return;
    };
    for (key, raw) in entries {
        let text = raw.as_str();
        match key.as_str() {
            "clientId" => {
                if let Some(text) = text.filter(|text| !text.is_empty()) {
                    draft.oauth.client_id = Some(value_of(draft, context, grammar, text, false));
                }
            }
            "clientSecret" => {
                if let Some(text) = text.filter(|text| !text.is_empty()) {
                    draft.oauth.client_secret = Some(value_of(draft, context, grammar, text, true));
                }
            }
            "callbackPort" => {
                let valid = matches!(raw, ConfigValue::Number(number) if number.fract() == 0.0 && (1.0..=65535.0).contains(number));
                if valid {
                    draft.oauth.callback_port = match raw {
                        ConfigValue::Number(number) => Some(*number as u16),
                        _ => None,
                    };
                } else {
                    draft.note("callback-port-dropped", &[("value", raw_type_text(raw))]);
                }
            }
            "clientName" => match text.filter(|text| !text.trim().is_empty()) {
                Some(text) => {
                    draft.oauth.client_name = Some(value_of(draft, context, grammar, text, false))
                }
                None => draft.note("oauth-option-dropped", &[("key", format!("{prefix}{key}"))]),
            },
            "clientRegistration" => {
                // pi's own key: "auto" (its default), "dcr" or "cimd"; validation says when
                // "cimd" cannot work with the rest.
                match text {
                    Some("auto") => draft.oauth.client_registration = Some("auto"),
                    Some("dcr") => draft.oauth.client_registration = Some("dcr"),
                    Some("cimd") => draft.oauth.client_registration = Some("cimd"),
                    _ => draft.note("oauth-option-dropped", &[("key", format!("{prefix}{key}"))]),
                }
            }
            "authServerMetadataUrl" => match text.filter(|text| !text.is_empty()) {
                Some(text) => {
                    draft.oauth.auth_server_metadata_url =
                        Some(value_of(draft, context, grammar, text, false))
                }
                None => draft.note("oauth-option-dropped", &[("key", format!("{prefix}{key}"))]),
            },
            "callbackUrl" | "redirectUri" => {
                match text.filter(|text| is_loopback_redirect_uri(text)) {
                    Some(text) => {
                        draft.oauth.callback_url =
                            Some(value_of(draft, context, grammar, text, false))
                    }
                    None => draft.note("callback-url-dropped", &[("value", raw_type_text(raw))]),
                }
            }
            "scope" | "scopes" => {
                let scope = match raw {
                    ConfigValue::Array(items) => items
                        .iter()
                        .filter_map(|item| item.as_str())
                        .collect::<Vec<&str>>()
                        .join(" "),
                    ConfigValue::String(text) => text.clone(),
                    _ => String::new(),
                };
                if !scope.is_empty() {
                    draft.oauth.scope = Some(value_of(draft, context, grammar, &scope, false));
                }
            }
            "enabled" => {
                // Gemini's switch for OAuth; pi uses OAuth whenever no Authorization header is
                // set.
                if matches!(raw, ConfigValue::Bool(false)) {
                    draft.note_plain("oauth-disable-unsupported");
                }
            }
            _ => draft.note("oauth-option-dropped", &[("key", format!("{prefix}{key}"))]),
        }
    }
    let callback_port = draft.oauth.callback_port;
    if let (Some(port), Some(callback_url)) = (callback_port, draft.oauth.callback_url.clone()) {
        let text: String = callback_url
            .iter()
            .map(|segment| match segment {
                Segment::Text { text } => text.clone(),
                _ => String::new(),
            })
            .collect();
        if let Some(url) = parse_url(&text) {
            if !url.port.is_empty() && url.port.parse::<u16>().ok() != Some(port) {
                draft.note("callback-url-dropped", &[("value", text)]);
                draft.oauth.callback_url = None;
            }
        }
    }
}

/// Gemini's `includeTools` / `excludeTools` as pi's `toolExposure`, so an exclusion keeps those
/// tools out.
pub fn map_tool_filters(
    draft: &mut ServerDraft,
    include: Option<&ConfigValue>,
    exclude: Option<&ConfigValue>,
) {
    let names = |list: Option<&ConfigValue>| -> Vec<String> {
        match list {
            Some(ConfigValue::Array(items)) => items
                .iter()
                .filter_map(|item| item.as_str())
                .filter(|item| !item.is_empty())
                .map(|item| item.to_string())
                .collect(),
            _ => Vec::new(),
        }
    };
    let included = names(include);
    let excluded = names(exclude);
    if included.is_empty() && excluded.is_empty() {
        return;
    }
    let mut tool_exposure: Vec<(String, &'static str)> =
        draft.tool_exposure.clone().unwrap_or_default();
    if !included.is_empty() {
        let base = draft.exposure.unwrap_or("codemode");
        draft.exposure = Some("hidden");
        for tool in &included {
            tool_exposure.retain(|(name, _)| name != tool);
            tool_exposure.push((tool.clone(), base));
        }
        draft.note(
            "tool-filter-imported",
            &[
                ("mode", "include".to_string()),
                ("tools", included.join(", ")),
            ],
        );
    }
    for tool in &excluded {
        tool_exposure.retain(|(name, _)| name != tool);
        tool_exposure.push((tool.clone(), "hidden"));
    }
    if !excluded.is_empty() {
        draft.note(
            "tool-filter-imported",
            &[
                ("mode", "exclude".to_string()),
                ("tools", excluded.join(", ")),
            ],
        );
    }
    draft.tool_exposure = Some(tool_exposure);
}

/// VS Code `inputs`, by id.
pub fn read_inputs(inputs: &ConfigValue) -> Vec<VsCodeInput> {
    let Some(ConfigValue::Array(items)) = Some(inputs) else {
        return Vec::new();
    };
    let mut collected: Vec<VsCodeInput> = Vec::new();
    for input in items {
        let Some(id) = input.get("id").and_then(|id| id.as_str()) else {
            continue;
        };
        let options = match input.get("options") {
            Some(ConfigValue::Array(options)) => options
                .iter()
                .map(|option| match option {
                    ConfigValue::Object(_) => option.get("value").cloned(),
                    other => Some(other.clone()),
                })
                .filter_map(|option| option.and_then(|option| option.as_str().map(str::to_string)))
                .collect(),
            _ => Vec::new(),
        };
        collected.push(VsCodeInput {
            id: id.to_string(),
            kind: input
                .get("type")
                .and_then(|kind| kind.as_str())
                .map(str::to_string),
            description: input
                .get("description")
                .and_then(|description| description.as_str())
                .map(str::to_string),
            password: matches!(input.get("password"), Some(ConfigValue::Bool(true))),
            default: input
                .get("default")
                .and_then(|default| default.as_str())
                .map(str::to_string),
            options,
        });
    }
    collected
}

/// Every server in a parsed JSON paste, in the order they appear.
#[derive(Clone, Debug, PartialEq)]
pub enum JsonServers {
    Servers {
        entries: Vec<EntryOutcome>,
        notes: Vec<McpImportNote>,
    },
    Error(McpImportNote),
}

pub fn read_json_servers(value: &ConfigValue, raw_pi: bool) -> JsonServers {
    let mut notes: Vec<McpImportNote> = Vec::new();
    let map_all = |servers: &ConfigValue, context: &EntryContext| -> Vec<EntryOutcome> {
        servers
            .entries()
            .into_iter()
            .map(|(name, entry)| map_server_entry(Some(&name), &entry, context))
            .collect()
    };
    if let ConfigValue::Array(items) = value {
        let servers: Vec<&ConfigValue> = items
            .iter()
            .filter(|item| looks_like_server(item))
            .collect();
        if servers.is_empty() {
            return JsonServers::Error(McpImportNote::new("no-servers-found"));
        }
        let context = EntryContext::new(
            McpImportFormat::ServerObject,
            EntryFlavor::McpServers,
            raw_pi,
        );
        return JsonServers::Servers {
            entries: servers
                .into_iter()
                .map(|entry| map_server_entry(None, entry, &context))
                .collect(),
            notes,
        };
    }
    if value.as_object().is_none() {
        return JsonServers::Error(McpImportNote::new("no-servers-found"));
    }

    let registry = if value.get("server").is_some_and(|server| {
        server.as_object().is_some()
            && (server
                .get("remotes")
                .is_some_and(|remotes| matches!(remotes, ConfigValue::Array(_)))
                || server
                    .get("packages")
                    .is_some_and(|packages| matches!(packages, ConfigValue::Array(_))))
    }) {
        value.get("server")
    } else if value
        .get("remotes")
        .is_some_and(|remotes| matches!(remotes, ConfigValue::Array(_)))
        || value
            .get("packages")
            .is_some_and(|packages| matches!(packages, ConfigValue::Array(_)))
    {
        Some(value)
    } else {
        None
    };
    if let Some(registry) = registry {
        return JsonServers::Servers {
            entries: read_registry_server(registry),
            notes,
        };
    }

    if value
        .get("mcpServers")
        .is_some_and(|servers| servers.as_object().is_some())
    {
        if value
            .get("autoEnableCodemode")
            .is_some_and(|flag| matches!(flag, ConfigValue::Bool(_)))
            && !raw_pi
        {
            notes.push(McpImportNote::new("looks-like-pi-config"));
        }
        let context = EntryContext::new(
            McpImportFormat::McpServersJson,
            EntryFlavor::McpServers,
            raw_pi,
        );
        return JsonServers::Servers {
            entries: map_all(value.get("mcpServers").unwrap(), &context),
            notes,
        };
    }
    if value
        .get("servers")
        .is_some_and(|servers| servers.as_object().is_some())
    {
        let mut context =
            EntryContext::new(McpImportFormat::VsCodeJson, EntryFlavor::VsCode, false);
        context.inputs = read_inputs(
            &value
                .get("inputs")
                .cloned()
                .unwrap_or(ConfigValue::Undefined),
        );
        return JsonServers::Servers {
            entries: map_all(value.get("servers").unwrap(), &context),
            notes,
        };
    }
    if let Some(mcp) = value.get("mcp").filter(|mcp| mcp.as_object().is_some()) {
        if mcp
            .get("servers")
            .is_some_and(|servers| servers.as_object().is_some())
        {
            // VS Code's older `"mcp": { "servers", "inputs" }` inside settings.json.
            let mut context =
                EntryContext::new(McpImportFormat::VsCodeJson, EntryFlavor::VsCode, false);
            context.inputs =
                read_inputs(&mcp.get("inputs").cloned().unwrap_or(ConfigValue::Undefined));
            return JsonServers::Servers {
                entries: map_all(mcp.get("servers").unwrap(), &context),
                notes,
            };
        }
        let context =
            EntryContext::new(McpImportFormat::OpencodeJson, EntryFlavor::Opencode, false);
        return JsonServers::Servers {
            entries: map_all(mcp, &context),
            notes,
        };
    }
    if let Some(context_servers) = value
        .get("context_servers")
        .filter(|servers| servers.as_object().is_some())
    {
        let context = EntryContext::new(McpImportFormat::ZedJson, EntryFlavor::Zed, false);
        let entries = context_servers
            .entries()
            .into_iter()
            .map(|(name, entry)| {
                if entry.as_object().is_some()
                    && (entry.get("source").and_then(|source| source.as_str()) == Some("extension")
                        || !looks_like_server(&entry))
                {
                    return EntryOutcome::Note(note_with(
                        "zed-extension-server",
                        server_param(Some(&name)),
                    ));
                }
                let without_source = if entry.as_object().is_some() {
                    without_key(&entry, "source")
                } else {
                    entry.clone()
                };
                map_server_entry(Some(&name), &without_source, &context)
            })
            .collect();
        return JsonServers::Servers { entries, notes };
    }
    if looks_like_server(value) {
        let context = EntryContext::new(
            McpImportFormat::ServerObject,
            EntryFlavor::McpServers,
            raw_pi,
        );
        return JsonServers::Servers {
            entries: vec![map_server_entry(None, value, &context)],
            notes,
        };
    }
    let values = value.entries();
    if !values.is_empty()
        && values.iter().all(|(_, value)| value.as_object().is_some())
        && values.iter().any(|(_, value)| looks_like_server(value))
    {
        let context =
            EntryContext::new(McpImportFormat::ServerMap, EntryFlavor::McpServers, raw_pi);
        return JsonServers::Servers {
            entries: map_all(value, &context),
            notes,
        };
    }
    JsonServers::Error(McpImportNote::new("no-servers-found"))
}

fn without_key(entry: &ConfigValue, key: &str) -> ConfigValue {
    let Some(entries) = entry.as_object() else {
        return entry.clone();
    };
    ConfigValue::Object(
        entries
            .iter()
            .filter(|(name, _)| name != key)
            .map(|(name, value)| (name.clone(), value.clone()))
            .collect(),
    )
}

/// `{name}` variables of a registry URL or header value.
fn registry_template(
    text: &str,
    variables: Option<&ConfigValue>,
    id_prefix: &str,
    reason: crate::lib::mcp_import_core::McpImportFieldReason,
) -> Vec<Segment> {
    // `/\{([A-Za-z_][A-Za-z0-9_-]*)\}/g`, as a scanner.
    let chars: Vec<char> = text.chars().collect();
    let mut segments: Vec<Segment> = Vec::new();
    let mut last = 0usize;
    let mut index = 0usize;
    while index < chars.len() {
        if chars[index] == '{' {
            let mut end = index + 1;
            while end < chars.len()
                && (chars[end].is_ascii_alphanumeric() || chars[end] == '_' || chars[end] == '-')
            {
                end += 1;
            }
            let starts_ok = index + 1 < chars.len()
                && (chars[index + 1].is_ascii_alphabetic() || chars[index + 1] == '_');
            if starts_ok && end < chars.len() && chars[end] == '}' {
                let name: String = chars[index + 1..end].iter().collect();
                if index > last {
                    segments.push(Segment::Text {
                        text: chars[last..index].iter().collect(),
                    });
                }
                let variable = variables
                    .and_then(|variables| variables.get(&name))
                    .filter(|variable| variable.as_object().is_some());
                segments.push(registry_prompt(
                    &format!("{id_prefix}{name}"),
                    &name,
                    &chars[index..=end].iter().collect::<String>(),
                    variable,
                    reason,
                ));
                last = end + 1;
                index = end + 1;
                continue;
            }
        }
        index += 1;
    }
    if last < chars.len() {
        segments.push(Segment::Text {
            text: chars[last..].iter().collect(),
        });
    }
    segments
}

fn registry_prompt(
    id: &str,
    label: &str,
    from: &str,
    input: Option<&ConfigValue>,
    reason: crate::lib::mcp_import_core::McpImportFieldReason,
) -> Segment {
    let choices = match input.and_then(|input| input.get("choices")) {
        Some(ConfigValue::Array(choices)) => choices
            .iter()
            .filter_map(|choice| choice.as_str())
            .map(str::to_string)
            .collect(),
        _ => Vec::new(),
    };
    let field = |key: &str| {
        input
            .and_then(|input| input.get(key))
            .and_then(|value| value.as_str())
            .map(str::to_string)
    };
    let is_required = input
        .and_then(|input| input.get("isRequired"))
        .is_some_and(|required| matches!(required, ConfigValue::Bool(true)));
    Segment::Prompt {
        id: id.to_string(),
        reason,
        label: label.to_string(),
        from: from.to_string(),
        secret: input
            .and_then(|input| input.get("isSecret"))
            .is_some_and(|secret| matches!(secret, ConfigValue::Bool(true))),
        description: field("description"),
        default_value: field("default"),
        optional: !is_required
            && reason == crate::lib::mcp_import_core::McpImportFieldReason::RegistryHeader,
        options: choices,
    }
}

/// An MCP registry `server.json`: its streamable HTTP remotes; packages wait for registry
/// support.
fn read_registry_server(server: &ConfigValue) -> Vec<EntryOutcome> {
    let full_name = server
        .get("name")
        .and_then(|name| name.as_str())
        .unwrap_or_default()
        .to_string();
    let name = if full_name.is_empty() {
        None
    } else {
        let last = full_name.rsplit('/').next().unwrap_or(&full_name);
        Some(name_from_package(last))
    };
    let remotes: Vec<&ConfigValue> = match server.get("remotes") {
        Some(ConfigValue::Array(remotes)) => remotes
            .iter()
            .filter(|remote| remote.as_object().is_some())
            .collect(),
        _ => Vec::new(),
    };
    let streamable: Vec<&&ConfigValue> = remotes
        .iter()
        .filter(|remote| {
            remote
                .get("type")
                .and_then(|kind| kind.as_str())
                .is_some_and(|kind| read_type(kind) == Transport::Http)
                && remote.get("url").and_then(|url| url.as_str()).is_some()
        })
        .collect();
    if streamable.is_empty() {
        if let Some(sse) = remotes
            .iter()
            .find(|remote| remote.get("type").and_then(|kind| kind.as_str()) == Some("sse"))
        {
            return vec![EntryOutcome::Note(sse_refusal(
                name.as_deref(),
                sse.get("url").and_then(|url| url.as_str()),
            ))];
        }
        return vec![EntryOutcome::Note(note_with(
            "registry-packages-unsupported",
            server_param(name.as_deref()),
        ))];
    }
    streamable
        .into_iter()
        .map(|remote| {
            let mut draft = ServerDraft::new(McpImportFormat::RegistryServerJson, false);
            draft.name = name.clone();
            if !full_name.is_empty() && name.as_deref() != Some(full_name.as_str()) {
                draft.original_name = Some(full_name.clone());
            }
            draft.transport = Some("http");
            let url = remote
                .get("url")
                .and_then(|url| url.as_str())
                .unwrap_or_default();
            draft.url = Some(registry_template(
                url,
                remote.get("variables"),
                "url.",
                crate::lib::mcp_import_core::McpImportFieldReason::RegistryVariable,
            ));
            let headers: Vec<&ConfigValue> = match remote.get("headers") {
                Some(ConfigValue::Array(headers)) => headers
                    .iter()
                    .filter(|header| header.as_object().is_some())
                    .collect(),
                _ => Vec::new(),
            };
            for header in headers {
                let Some(header_name) = header.get("name").and_then(|name| name.as_str()) else {
                    continue;
                };
                if header_name.is_empty() {
                    continue;
                }
                let value = header.get("value").and_then(|value| value.as_str());
                match value.filter(|value| !value.is_empty()) {
                    Some(value) => draft.headers.push((
                        header_name.to_string(),
                        registry_template(
                            value,
                            header.get("variables"),
                            &format!("headers.{header_name}."),
                            crate::lib::mcp_import_core::McpImportFieldReason::RegistryHeader,
                        ),
                    )),
                    None => draft.headers.push((
                        header_name.to_string(),
                        vec![registry_prompt(
                            &format!("headers.{header_name}"),
                            header_name,
                            "",
                            Some(header),
                            crate::lib::mcp_import_core::McpImportFieldReason::RegistryHeader,
                        )],
                    )),
                }
            }
            EntryOutcome::Draft(Box::new(draft))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lib::mcp_import_core::{is_mcp_exposure, preview_text};

    fn s(value: &str) -> ConfigValue {
        ConfigValue::String(value.to_string())
    }

    fn obj(entries: Vec<(&str, ConfigValue)>) -> ConfigValue {
        ConfigValue::object(entries)
    }

    fn arr(items: Vec<ConfigValue>) -> ConfigValue {
        ConfigValue::Array(items)
    }

    fn note_codes(notes: &[McpImportNote]) -> Vec<String> {
        notes.iter().map(|note| note.code.clone()).collect()
    }

    fn draft_of(outcome: &EntryOutcome) -> &ServerDraft {
        match outcome {
            EntryOutcome::Draft(draft) => draft,
            EntryOutcome::Note(note) => panic!("expected a draft, got the note {}", note.code),
        }
    }

    fn note_of(outcome: &EntryOutcome) -> &McpImportNote {
        match outcome {
            EntryOutcome::Note(note) => note,
            EntryOutcome::Draft(draft) => {
                panic!("expected a note, got the draft {:?}", draft.name)
            }
        }
    }

    #[test]
    fn the_transports_are_the_sdks() {
        assert_eq!(read_type("stdio"), Transport::Stdio);
        assert_eq!(read_type("LOCAL"), Transport::Stdio);
        assert_eq!(read_type("streamable-http"), Transport::Http);
        assert_eq!(read_type("remote"), Transport::Http);
        assert_eq!(read_type("SSE"), Transport::Sse);
        assert_eq!(read_type("WebSocket"), Transport::Ws);
        assert_eq!(read_type("carrier-pigeon"), Transport::Unknown);
        assert_eq!(
            sibling_mcp_url("https://example.com/sse"),
            Some("https://example.com/mcp".to_string())
        );
        assert_eq!(
            sibling_mcp_url("https://example.com/sse/"),
            Some("https://example.com/mcp".to_string())
        );
        assert_eq!(sibling_mcp_url("https://example.com/mcp"), None);
        assert_eq!(sibling_mcp_url("not a url"), None);
    }

    #[test]
    fn a_claude_entry_becomes_a_stdio_server() {
        let entry = obj(vec![
            ("command", s("npx")),
            (
                "args",
                arr(vec![s("-y"), s("@modelcontextprotocol/server-git")]),
            ),
            ("env", obj(vec![("TOKEN", s("${TOKEN}"))])),
            ("mystery", s("x")),
        ]);
        let context = EntryContext::new(
            McpImportFormat::McpServersJson,
            EntryFlavor::McpServers,
            false,
        );
        let outcome = map_server_entry(Some("git"), &entry, &context);
        let draft = draft_of(&outcome);
        assert_eq!(draft.name.as_deref(), Some("git"));
        assert_eq!(draft.transport, Some("stdio"));
        assert_eq!(
            draft.command.as_ref().map(|command| preview_text(command)),
            Some("npx".to_string())
        );
        assert_eq!(draft.args.len(), 2);
        assert_eq!(draft.env.len(), 1);
        assert_eq!(draft.env[0].0, "TOKEN");
        assert!(matches!(draft.env[0].1[0], Segment::Env { .. }));
        assert_eq!(note_codes(&draft.notes), vec!["dropped-key".to_string()]);
        assert_eq!(
            draft.notes[0].params,
            vec![("key".to_string(), "mystery".to_string())]
        );
    }

    #[test]
    fn a_url_entry_guesses_http_and_refuses_legacy_sse() {
        let context = EntryContext::new(
            McpImportFormat::McpServersJson,
            EntryFlavor::McpServers,
            false,
        );
        let entry = obj(vec![("url", s("https://mcp.notion.com/mcp"))]);
        let outcome = map_server_entry(Some("notion"), &entry, &context);
        let draft = draft_of(&outcome);
        assert_eq!(draft.transport, Some("http"));
        assert_eq!(
            draft.url.as_ref().map(|url| preview_text(url)),
            Some("https://mcp.notion.com/mcp".to_string())
        );
        assert_eq!(
            note_codes(&draft.notes),
            vec!["transport-guessed".to_string()]
        );

        let sse = obj(vec![("url", s("https://example.com/sse"))]);
        let outcome = map_server_entry(Some("legacy"), &sse, &context);
        let note = note_of(&outcome);
        assert_eq!(note.code, "sse-transport");
        assert_eq!(
            note.params,
            vec![
                ("server".to_string(), "legacy".to_string()),
                ("url".to_string(), "https://example.com/sse".to_string()),
                (
                    "suggestedUrl".to_string(),
                    "https://example.com/mcp".to_string()
                ),
            ]
        );

        let both = obj(vec![
            ("command", s("npx")),
            ("url", s("https://example.com/mcp")),
        ]);
        assert_eq!(
            note_of(&map_server_entry(None, &both, &context)).code,
            "ambiguous-command-and-url"
        );

        let ws = obj(vec![
            ("type", s("websocket")),
            ("url", s("wss://example.com/x")),
        ]);
        assert_eq!(
            note_of(&map_server_entry(None, &ws, &context)).code,
            "websocket-transport"
        );

        let unknown = obj(vec![
            ("type", s("carrier-pigeon")),
            ("url", s("https://example.com/x")),
        ]);
        let outcome = map_server_entry(None, &unknown, &context);
        let note = note_of(&outcome);
        assert_eq!(note.code, "unsupported-transport");
        assert_eq!(
            note.params,
            vec![("type".to_string(), "carrier-pigeon".to_string())]
        );

        assert_eq!(
            note_of(&map_server_entry(None, &obj(vec![]), &context)).code,
            "no-command-or-url"
        );
    }

    #[test]
    fn headers_and_oauth_are_read() {
        let context = EntryContext::new(
            McpImportFormat::McpServersJson,
            EntryFlavor::McpServers,
            false,
        );
        let entry = obj(vec![
            ("url", s("https://example.com/mcp")),
            (
                "headers",
                obj(vec![
                    ("Authorization", s("")),
                    ("X-Key", s("${KEY}")),
                    ("bad", ConfigValue::Null),
                ]),
            ),
            (
                "oauth",
                obj(vec![
                    ("clientId", s("abc")),
                    ("callbackPort", ConfigValue::Number(8080.0)),
                    ("scopes", arr(vec![s("read"), s("write")])),
                    ("clientRegistration", s("cimd")),
                    ("bogus", s("x")),
                ]),
            ),
        ]);
        let outcome = map_server_entry(Some("docs"), &entry, &context);
        let draft = draft_of(&outcome);
        assert_eq!(draft.headers[0].0, "X-Key");
        assert!(matches!(draft.headers[0].1[0], Segment::Env { .. }));
        assert_eq!(
            draft.oauth.client_id.as_ref().map(|id| preview_text(id)),
            Some("abc".to_string())
        );
        assert_eq!(draft.oauth.callback_port, Some(8080));
        assert_eq!(
            draft.oauth.scope.as_ref().map(|scope| preview_text(scope)),
            Some("read write".to_string())
        );
        assert_eq!(draft.oauth.client_registration, Some("cimd"));
        let codes = note_codes(&draft.notes);
        assert!(codes.contains(&"empty-authorization-dropped".to_string()));
        assert!(codes.contains(&"oauth-option-dropped".to_string()));
        assert!(codes.contains(&"dropped-key".to_string()));
    }

    #[test]
    fn vs_code_inputs_reach_a_prompt() {
        let inputs = read_inputs(&arr(vec![
            obj(vec![
                ("id", s("token")),
                ("type", s("promptString")),
                ("password", ConfigValue::Bool(true)),
                ("options", arr(vec![obj(vec![("value", s("a"))])])),
            ]),
            obj(vec![("type", s("promptString"))]),
        ]));
        assert_eq!(inputs.len(), 1);
        assert_eq!(inputs[0].id, "token");
        assert!(inputs[0].password);
        assert_eq!(inputs[0].options, vec!["a".to_string()]);

        let value = obj(vec![
            (
                "servers",
                obj(vec![(
                    "docs",
                    obj(vec![("url", s("https://example.com/${input:token}"))]),
                )]),
            ),
            ("inputs", arr(vec![obj(vec![("id", s("token"))])])),
        ]);
        match read_json_servers(&value, false) {
            JsonServers::Servers { entries, .. } => {
                let draft = draft_of(&entries[0]);
                assert!(draft
                    .inputs
                    .as_ref()
                    .is_some_and(|inputs| inputs.len() == 1));
                let url = draft.url.as_ref().unwrap();
                assert!(url
                    .iter()
                    .any(|segment| matches!(segment, Segment::Input { id, .. } if id == "token")));
            }
            JsonServers::Error(note) => panic!("unexpected {}", note.code),
        }
    }

    #[test]
    fn the_families_are_told_apart() {
        let claude = obj(vec![(
            "mcpServers",
            obj(vec![("git", obj(vec![("command", s("npx"))]))]),
        )]);
        match read_json_servers(&claude, false) {
            JsonServers::Servers { entries, .. } => {
                assert_eq!(
                    draft_of(&entries[0]).source,
                    McpImportFormat::McpServersJson
                )
            }
            JsonServers::Error(note) => panic!("unexpected {}", note.code),
        }
        let pi = obj(vec![
            ("mcpServers", obj(vec![])),
            ("autoEnableCodemode", ConfigValue::Bool(true)),
        ]);
        match read_json_servers(&pi, false) {
            JsonServers::Servers { notes, .. } => {
                assert_eq!(note_codes(&notes), vec!["looks-like-pi-config".to_string()])
            }
            JsonServers::Error(note) => panic!("unexpected {}", note.code),
        }
        let zed = obj(vec![(
            "context_servers",
            obj(vec![
                (
                    "ext",
                    obj(vec![("source", s("extension")), ("command", s("x"))]),
                ),
                (
                    "mine",
                    obj(vec![
                        ("source", s("custom")),
                        ("command", obj(vec![("path", s("x"))])),
                    ]),
                ),
            ]),
        )]);
        match read_json_servers(&zed, false) {
            JsonServers::Servers { entries, .. } => {
                assert_eq!(note_of(&entries[0]).code, "zed-extension-server");
                assert_eq!(draft_of(&entries[1]).source, McpImportFormat::ZedJson);
            }
            JsonServers::Error(note) => panic!("unexpected {}", note.code),
        }
        let opencode = obj(vec![(
            "mcp",
            obj(vec![(
                "docs",
                obj(vec![
                    ("type", s("local")),
                    ("command", arr(vec![s("npx"), s("-y"), s("pkg")])),
                    ("environment", obj(vec![("K", s("v"))])),
                ]),
            )]),
        )]);
        match read_json_servers(&opencode, false) {
            JsonServers::Servers { entries, .. } => {
                let draft = draft_of(&entries[0]);
                assert_eq!(draft.source, McpImportFormat::OpencodeJson);
                assert_eq!(draft.args.len(), 2);
                assert_eq!(draft.env[0].0, "K");
            }
            JsonServers::Error(note) => panic!("unexpected {}", note.code),
        }
        assert!(matches!(
            read_json_servers(&obj(vec![("nope", s("x"))]), false),
            JsonServers::Error(McpImportNote { ref code, .. }) if code == "no-servers-found"
        ));
        match read_json_servers(&arr(vec![obj(vec![("command", s("npx"))])]), false) {
            JsonServers::Servers { entries, .. } => {
                assert_eq!(draft_of(&entries[0]).source, McpImportFormat::ServerObject)
            }
            JsonServers::Error(note) => panic!("unexpected {}", note.code),
        }
        match read_json_servers(&obj(vec![("a", obj(vec![("url", s("https://x"))]))]), false) {
            JsonServers::Servers { entries, .. } => {
                assert_eq!(draft_of(&entries[0]).source, McpImportFormat::ServerMap)
            }
            JsonServers::Error(note) => panic!("unexpected {}", note.code),
        }
    }

    #[test]
    fn a_registry_server_json_asks_for_its_variables() {
        let registry = obj(vec![
            ("name", s("io.github.x/weather")),
            (
                "remotes",
                arr(vec![obj(vec![
                    ("type", s("streamable-http")),
                    ("url", s("https://api.example.com/{tenant}/mcp")),
                    (
                        "headers",
                        arr(vec![
                            obj(vec![("name", s("X-Key")), ("value", s("{apiKey}"))]),
                            obj(vec![("name", s("X-Empty"))]),
                        ]),
                    ),
                ])]),
            ),
        ]);
        match read_json_servers(&registry, false) {
            JsonServers::Servers { entries, .. } => {
                let draft = draft_of(&entries[0]);
                assert_eq!(draft.name.as_deref(), Some("weather"));
                assert_eq!(draft.original_name.as_deref(), Some("io.github.x/weather"));
                assert_eq!(draft.source, McpImportFormat::RegistryServerJson);
                assert!(matches!(
                    draft.url.as_ref().unwrap()[1],
                    Segment::Prompt { .. }
                ));
                assert!(matches!(
                    draft.headers[1].1[0],
                    Segment::Prompt { optional: true, .. }
                ));
            }
            JsonServers::Error(note) => panic!("unexpected {}", note.code),
        }
        let packages_only = obj(vec![("name", s("x/y")), ("packages", arr(vec![]))]);
        match read_json_servers(&packages_only, false) {
            JsonServers::Servers { entries, .. } => {
                assert_eq!(note_of(&entries[0]).code, "registry-packages-unsupported")
            }
            JsonServers::Error(note) => panic!("unexpected {}", note.code),
        }
    }

    #[test]
    fn gemini_filters_become_a_tool_exposure() {
        let mut draft = ServerDraft::new(McpImportFormat::McpServersJson, false);
        draft.exposure = Some("direct");
        map_tool_filters(
            &mut draft,
            Some(&arr(vec![s("search")])),
            Some(&arr(vec![s("danger"), s("")])),
        );
        assert_eq!(draft.exposure, Some("hidden"));
        assert_eq!(
            draft.tool_exposure,
            Some(vec![
                ("search".to_string(), "direct"),
                ("danger".to_string(), "hidden"),
            ])
        );
        assert_eq!(
            note_codes(&draft.notes),
            vec![
                "tool-filter-imported".to_string(),
                "tool-filter-imported".to_string()
            ]
        );
        let mut empty = ServerDraft::new(McpImportFormat::McpServersJson, false);
        map_tool_filters(&mut empty, None, None);
        assert!(empty.notes.is_empty());
        assert!(empty.tool_exposure.is_none());
    }

    #[test]
    fn a_whole_command_line_is_split() {
        assert_eq!(
            split_shell_words("npx -y 'my pkg'"),
            Some(vec![
                "npx".to_string(),
                "-y".to_string(),
                "my pkg".to_string()
            ])
        );
        assert_eq!(split_shell_words("npx 'unterminated"), None);
        assert_eq!(split_shell_words("npx && rm -rf /"), None);
        assert!(starts_with_path("C:\\tools\\x.exe"));
        assert!(starts_with_path("/usr/bin/x"));
        assert!(starts_with_path("~/.local/bin/x"));
        assert!(starts_with_path("../x"));
        assert!(!starts_with_path("npx -y x"));

        let context = EntryContext::new(
            McpImportFormat::McpServersJson,
            EntryFlavor::McpServers,
            false,
        );
        let entry = obj(vec![("command", s("npx -y @scope/server-git"))]);
        let outcome = map_server_entry(Some("git"), &entry, &context);
        let draft = draft_of(&outcome);
        assert_eq!(
            draft.command.as_ref().map(|command| preview_text(command)),
            Some("npx".to_string())
        );
        assert_eq!(draft.args.len(), 2);
        assert_eq!(note_codes(&draft.notes), vec!["command-split".to_string()]);
    }

    #[test]
    fn a_gemini_timeout_is_read_in_milliseconds_and_clines_in_seconds() {
        let gemini = obj(vec![
            ("httpUrl", s("https://example.com/mcp")),
            ("timeout", ConfigValue::Number(1500.0)),
        ]);
        let context = EntryContext::new(
            McpImportFormat::McpServersJson,
            EntryFlavor::McpServers,
            false,
        );
        let outcome = map_server_entry(None, &gemini, &context);
        let draft = draft_of(&outcome);
        assert_eq!(draft.transport, Some("http"));
        assert_eq!(draft.timeout, Some(2));
        assert_eq!(
            note_codes(&draft.notes),
            vec!["timeout-converted".to_string()]
        );
        let cline = obj(vec![
            ("url", s("https://example.com/mcp")),
            ("autoApprove", arr(vec![s("x")])),
            ("timeout", ConfigValue::Number(30.0)),
        ]);
        let outcome = map_server_entry(None, &cline, &context);
        let draft = draft_of(&outcome);
        assert_eq!(draft.timeout, Some(30));
        assert!(!note_codes(&draft.notes).contains(&"timeout-converted".to_string()));
    }

    #[test]
    fn pi_syntax_is_read_only_when_the_toggle_says_so() {
        let entry = obj(vec![
            ("command", s("npx")),
            ("env", obj(vec![("RUN", s("!date"))])),
            ("description", s("a server")),
        ]);
        let pi = EntryContext::new(
            McpImportFormat::McpServersJson,
            EntryFlavor::McpServers,
            true,
        );
        let outcome = map_server_entry(Some("clock"), &entry, &pi);
        let draft = draft_of(&outcome);
        assert_eq!(draft.description.as_deref(), Some("a server"));
        assert!(matches!(draft.env[0].1[0], Segment::Pi { .. }));
        let other = EntryContext::new(
            McpImportFormat::McpServersJson,
            EntryFlavor::McpServers,
            false,
        );
        let outcome = map_server_entry(Some("clock"), &entry, &other);
        let draft = draft_of(&outcome);
        assert!(draft.description.is_none());
        assert!(note_codes(&draft.notes).contains(&"looks-like-pi-config".to_string()));
        assert!(is_mcp_exposure(Some("codemode")));
    }
}


#[cfg(test)]
mod mcp_import_json_depth_tests {
    use super::*;

    fn text(value: &str) -> ConfigValue {
        ConfigValue::String(value.to_string())
    }

    #[test]
    fn entry_flavors_are_detected_from_their_keys() {
        let cline = ConfigValue::object(vec![("autoApprove".to_string(), ConfigValue::Bool(true))]);
        assert!(is_cline_entry(&cline));
        let gemini = ConfigValue::object(vec![("httpUrl".to_string(), text("https://x"))]);
        assert!(is_gemini_entry(&gemini));
        let normal = ConfigValue::object(vec![("command".to_string(), text("npx"))]);
        assert!(!is_cline_entry(&normal));
        assert!(!is_gemini_entry(&normal));
        assert!(looks_like_server(&normal));
    }

    #[test]
    fn transports_are_normalized_from_their_type_names() {
        assert_eq!(read_type("stdio"), Transport::Stdio);
        assert_eq!(read_type("local"), Transport::Stdio);
        assert_eq!(read_type("streamable-http"), Transport::Http);
        assert_eq!(read_type("SSE"), Transport::Sse);
        assert_eq!(read_type("websocket"), Transport::Ws);
        assert_eq!(read_type("other"), Transport::Unknown);
    }

    #[test]
    fn the_legacy_sse_refusal_suggests_its_mcp_sibling() {
        assert_eq!(
            sibling_mcp_url("https://example.test/sse"),
            Some("https://example.test/mcp".to_string())
        );
        assert_eq!(sibling_mcp_url("https://example.test/mcp"), None);
        let note = sse_refusal(Some("docs"), Some("https://example.test/sse"));
        assert_eq!(note.code, "sse-transport");
        assert!(note.params.iter().any(|(key, value)| key == "suggestedUrl" && value == "https://example.test/mcp"));
    }

    #[test]
    fn config_values_are_converted_to_source_text() {
        assert_eq!(as_string(&text("hello")), Some("hello".to_string()));
        assert_eq!(as_string(&ConfigValue::Number(1.0)), Some("1".to_string()));
        assert_eq!(as_string(&ConfigValue::Null), None);
    }

    #[test]
    fn shell_words_are_split_for_install_command_strings() {
        assert_eq!(
            split_shell_words("npx -y '@scope/pkg' \"/a b\""),
            Some(vec!["npx".to_string(), "-y".to_string(), "@scope/pkg".to_string(), "/a b".to_string()])
        );
        assert_eq!(split_shell_words("echo 'open"), None);
        assert_eq!(split_shell_words("echo a | b"), None);
    }
}
