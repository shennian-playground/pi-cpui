//! Translated from pi-web components/mcp-add-helpers.ts.
//!
//! The add pane of Settings › MCP: what a paste becomes, previewed in the
//! browser with the same pure importer the route parses it with again, where it
//! can be saved, and why Add cannot be used. Nothing here sends anything.
//!
//! `mcpAddSecretPaths` and `mcpAddPreview` now call the shared Rust importer
//! (`lib/mcp_import.rs`, `lib/mcp_config_values.rs`); `mcpAddAnalysis`'s
//! assembly of the whole pane (scope retry, error precedence) remains built
//! from these decisions and the `mcp_add_request` helpers.
//!
//! TODO(untranslated): `mcpAddAnalysis`'s browser state object is not turned
//! into one Rust struct: its pieces (`parseMcpImport`, `fillMcpImportFields`,
//! `validationProblem`, `mcpAddFieldValues`, `mcpAddSecretPaths`,
//! `mcpAddPreview`, `mcpAddProjectMode`) are available individually.
//!
//! TODO(untranslated): `btoa`/`encodeURIComponent` in the example install
//! links, which the Rust `MCP_ADD_EXAMPLES` keeps as the source's text.

use crate::lib::lib_i18n_format::interpolate_message;
use crate::lib::lib_i18n_messages_en::message;
use crate::lib::mcp_config_values::{resolved_config_values, ConfigFieldKind, ConfigValue, WEB_PASSWORD_VARIABLE};
use crate::lib::mcp_import::{
    config_value_env_var_names, encode_uri_component, fill_mcp_import_fields, is_command_config_value,
    is_env_name, McpImportFillResult, McpImportServer,
};
use crate::lib::mcp_import_links::ParseJsonc;
use crate::lib::mcp_server_display::{format_mcp_command_line, reveal_hidden_characters};

/// The severity table of pi-web lib/mcp-import-core.ts. It has no Rust
/// counterpart yet; kept here so note severities stay the source's.
pub const MCP_IMPORT_NOTE_SEVERITY: [(&str, &str); 84] = [
    ("empty-input", "error"),
    ("unrecognized-input", "error"),
    ("invalid-json", "error"),
    ("no-servers-found", "error"),
    ("shell-operator", "error"),
    ("shell-command-substitution", "error"),
    ("shell-multiple-commands", "error"),
    ("shell-unterminated-quote", "error"),
    ("shell-parameter", "error"),
    ("shell-expansion", "error"),
    ("unsupported-url-scheme", "error"),
    ("github-repo-link", "error"),
    ("github-mcp-page", "error"),
    ("github-page", "error"),
    ("by-name-link", "error"),
    ("badge-image", "error"),
    ("install-link-invalid", "error"),
    ("claude-desktop-import", "error"),
    ("cli-unsupported", "error"),
    ("cli-usage", "error"),
    ("cli-unknown-option", "error"),
    ("cli-option-needs-value", "error"),
    ("cli-option-wrong-transport", "error"),
    ("cli-invalid-pair", "error"),
    ("cli-not-a-server", "error"),
    ("pi-help", "error"),
    ("field-required", "error"),
    ("field-invalid-option", "error"),
    ("field-reference-invalid", "error"),
    ("sse-transport", "error"),
    ("websocket-transport", "error"),
    ("unsupported-transport", "error"),
    ("ambiguous-command-and-url", "error"),
    ("no-command-or-url", "error"),
    ("zed-extension-server", "error"),
    ("registry-packages-unsupported", "error"),
    ("invalid-config", "error"),
    ("dropped-key", "warning"),
    ("variable-unsupported-here", "warning"),
    ("variable-fallback-dropped", "warning"),
    ("bare-dollar-literal", "warning"),
    ("header-env-reference", "warning"),
    ("client-secret-env-reference", "warning"),
    ("shell-command-value", "warning"),
    ("shell-variable", "warning"),
    ("unsupported-variable", "warning"),
    ("input-undefined", "warning"),
    ("input-command-unsupported", "warning"),
    ("timeout-clamped", "warning"),
    ("timeout-dropped", "warning"),
    ("timeout-unit-guessed", "warning"),
    ("env-null-dropped", "warning"),
    ("oauth-option-dropped", "warning"),
    ("oauth-disable-unsupported", "warning"),
    ("callback-url-dropped", "warning"),
    ("callback-port-dropped", "warning"),
    ("invalid-exposure-dropped", "warning"),
    ("tool-filter-imported", "warning"),
    ("transport-guessed", "warning"),
    ("insecure-http", "warning"),
    ("literal-secret", "warning"),
    ("cli-option-ignored", "warning"),
    ("cli-option-as-arg", "warning"),
    ("cli-extra-arguments", "warning"),
    ("mcp-remote-bridge", "warning"),
    ("looks-like-pi-config", "warning"),
    ("workspace-folder-relative", "warning"),
    ("home-variable-translated", "warning"),
    ("name-taken", "warning"),
    ("escaped-value", "info"),
    ("variable-translated", "info"),
    ("home-translated", "info"),
    ("timeout-converted", "info"),
    ("env-value-stringified", "info"),
    ("empty-authorization-dropped", "info"),
    ("imported-disabled", "info"),
    ("name-derived", "info"),
    ("name-sanitized", "info"),
    ("name-deduplicated", "info"),
    ("command-split", "info"),
    ("transport-assumed-http", "info"),
    ("scheme-assumed", "info"),
    ("client-secret-prompt", "info"),
    ("userinfo-moved-to-header", "info"),
];

/// `mcpImportNoteSeverity`: the note's severity, `warning` for a code the
/// table does not list.
pub fn mcp_import_note_severity(code: &str) -> &'static str {
    MCP_IMPORT_NOTE_SEVERITY
        .iter()
        .find(|(listed, _)| *listed == code)
        .map(|(_, severity)| *severity)
        .unwrap_or("warning")
}

/// What the user has typed into the add pane.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpAddDraft {
    pub text: String,
    /// "Enable pi mcp syntax": JSON values keep `${VAR}`, `$$` and `!command`
    /// as written.
    pub raw_pi: bool,
    /// Which of the paste's servers, in the importer's order.
    pub server: usize,
    /// The name typed, or None for the importer's.
    pub name: Option<String>,
    /// Field values typed, by field id.
    pub values: Vec<(String, String)>,
    /// Fields answered with a host variable instead, by field id.
    pub references: Vec<(String, String)>,
    /// The paste's own literal secrets read from a host variable instead, by
    /// label (`headers.Authorization`).
    pub secret_references: Vec<(String, String)>,
    /// The scope picked, or None for the default.
    pub scope: Option<McpScope>,
}

/// `McpScope`, as the add pane names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpScope {
    Project,
    Global,
}

impl McpScope {
    pub fn as_str(self) -> &'static str {
        match self {
            McpScope::Project => "project",
            McpScope::Global => "global",
        }
    }
}

/// `EMPTY_MCP_ADD_DRAFT`.
pub fn empty_mcp_add_draft() -> McpAddDraft {
    McpAddDraft {
        text: String::new(),
        raw_pi: false,
        server: 0,
        name: None,
        values: Vec::new(),
        references: Vec::new(),
        secret_references: Vec::new(),
        scope: None,
    }
}

impl Default for McpScope {
    fn default() -> Self {
        McpScope::Global
    }
}

impl McpAddDraft {
    fn field<'a>(&self, list: &'a [(String, String)], id: &str) -> Option<&'a String> {
        list.iter().find(|(key, _)| key == id).map(|(_, value)| value)
    }

    pub fn value_of(&self, id: &str) -> Option<&String> {
        self.field(&self.values, id)
    }

    pub fn reference_of(&self, id: &str) -> Option<&String> {
        self.field(&self.references, id)
    }

    pub fn secret_reference_of(&self, label: &str) -> Option<&String> {
        self.field(&self.secret_references, label)
    }
}

/// `mcpAddDraftWithPaste`: the text (or how it is read) changed. What was typed
/// for the previous paste stays only while the picked server is the same one
/// connecting to the same place.
///
/// `identity` is `mcpAddServerIdentity()`: None when the text holds no server.
pub fn mcp_add_draft_with_paste(
    draft: &McpAddDraft,
    text: Option<&str>,
    raw_pi: Option<bool>,
    identity: impl Fn(&str, bool, usize) -> Option<String>,
) -> McpAddDraft {
    let mut next = draft.clone();
    if let Some(text) = text {
        next.text = text.to_string();
    }
    if let Some(raw_pi) = raw_pi {
        next.raw_pi = raw_pi;
    }
    let before = identity(&draft.text, draft.raw_pi, draft.server);
    if before.is_some() && before == identity(&next.text, next.raw_pi, draft.server) {
        return next;
    }
    McpAddDraft {
        server: 0,
        values: Vec::new(),
        references: Vec::new(),
        secret_references: Vec::new(),
        name: None,
        ..next
    }
}

/// `mcpImportNoteKey`: the i18n key of an importer note; some codes pick a
/// variant by a parameter.
pub fn mcp_import_note_key(code: &str, params: &[(&str, &str)]) -> String {
    let param = |name: &str| params.iter().find(|(key, _)| *key == name).map(|(_, value)| *value);
    match code {
        "field-reference-invalid" => {
            let problem = param("problem");
            let variant = match problem {
                Some("target") => "target",
                Some("missing") => "missing",
                _ => "name",
            };
            format!("mcp.importNote.field-reference-invalid.{}", variant)
        }
        "sse-transport" => {
            if param("suggestedUrl").is_some() {
                "mcp.importNote.sse-transport.suggested".to_string()
            } else {
                "mcp.importNote.sse-transport".to_string()
            }
        }
        "timeout-unit-guessed" => {
            let variant = if param("unit") == Some("milliseconds") { "milliseconds" } else { "seconds" };
            format!("mcp.importNote.timeout-unit-guessed.{}", variant)
        }
        "tool-filter-imported" => {
            let variant = if param("mode") == Some("exclude") { "exclude" } else { "include" };
            format!("mcp.importNote.tool-filter-imported.{}", variant)
        }
        other => format!("mcp.importNote.{}", other),
    }
}

/// Every `invalid-config` problem the importer's port of the SDK validator
/// names (`MCP_IMPORT_PROBLEM_KEYS`).
pub const MCP_IMPORT_PROBLEM_KEYS: [&str; 30] = [
    "mcp.importProblem.name",
    "mcp.importProblem.not-an-object",
    "mcp.importProblem.exposure",
    "mcp.importProblem.tool-exposure",
    "mcp.importProblem.tool-exposure.tool",
    "mcp.importProblem.enabled",
    "mcp.importProblem.description",
    "mcp.importProblem.timeout",
    "mcp.importProblem.sse",
    "mcp.importProblem.url",
    "mcp.importProblem.headers",
    "mcp.importProblem.auth",
    "mcp.importProblem.auth-url",
    "mcp.importProblem.oauth",
    "mcp.importProblem.oauth-client-id",
    "mcp.importProblem.oauth-client-secret",
    "mcp.importProblem.callback-port",
    "mcp.importProblem.callback-url",
    "mcp.importProblem.callback-port-mismatch",
    "mcp.importProblem.oauth-scope",
    "mcp.importProblem.oauth-client-name",
    "mcp.importProblem.oauth-client-registration",
    "mcp.importProblem.oauth-client-registration-client",
    "mcp.importProblem.oauth-client-registration-callback",
    "mcp.importProblem.auth-server-metadata-url",
    "mcp.importProblem.args",
    "mcp.importProblem.args.index",
    "mcp.importProblem.env",
    "mcp.importProblem.cwd",
    "mcp.importProblem.no-command-or-url",
];

/// `mcpImportProblemKey`: the key of an `invalid-config` note's `problem`,
/// with a variant where a parameter is optional; None for an unlisted problem.
pub fn mcp_import_problem_key(problem: &str, has_tool: bool, has_index: bool) -> Option<&'static str> {
    if problem == "tool-exposure" && has_tool {
        return Some("mcp.importProblem.tool-exposure.tool");
    }
    if problem == "args" && has_index {
        return Some("mcp.importProblem.args.index");
    }
    let key = format!("mcp.importProblem.{}", problem);
    MCP_IMPORT_PROBLEM_KEYS
        .iter()
        .find(|listed| **listed == key.as_str())
        .copied()
}

/// `MCP_IMPORT_FIELD_REASON_KEYS`: why a field is asked for.
pub fn mcp_import_field_reason_key(reason: &str) -> Option<&'static str> {
    Some(match reason {
        "empty" => "mcp.importField.reason.empty",
        "input" => "mcp.importField.reason.input",
        "variable" => "mcp.importField.reason.variable",
        "home" => "mcp.importField.reason.home",
        "workspace-basename" => "mcp.importField.reason.workspace-basename",
        "unsupported-variable" => "mcp.importField.reason.unsupported-variable",
        "client-secret" => "mcp.importField.reason.client-secret",
        "registry-header" => "mcp.importField.reason.registry-header",
        "registry-variable" => "mcp.importField.reason.registry-variable",
        _ => return None,
    })
}

/// `MCP_IMPORT_SOURCE_KEYS`: one name per format the importer reads.
pub fn mcp_import_source_key(source: &str) -> Option<&'static str> {
    Some(match source {
        "url" => "mcp.add.source.url",
        "command-line" => "mcp.add.source.command-line",
        "pi-mcp-add" => "mcp.add.source.pi-mcp-add",
        "claude-mcp-add" => "mcp.add.source.claude-mcp-add",
        "claude-mcp-add-json" => "mcp.add.source.claude-mcp-add-json",
        "codex-mcp-add" => "mcp.add.source.codex-mcp-add",
        "gemini-mcp-add" => "mcp.add.source.gemini-mcp-add",
        "vscode-add-mcp" => "mcp.add.source.vscode-add-mcp",
        "mcp-servers-json" => "mcp.add.source.mcp-servers-json",
        "vscode-json" => "mcp.add.source.vscode-json",
        "zed-json" => "mcp.add.source.zed-json",
        "opencode-json" => "mcp.add.source.opencode-json",
        "server-object" => "mcp.add.source.server-object",
        "server-map" => "mcp.add.source.server-map",
        "registry-server-json" => "mcp.add.source.registry-server-json",
        "cursor-install-link" => "mcp.add.source.cursor-install-link",
        "vscode-install-link" => "mcp.add.source.vscode-install-link",
        "visual-studio-install-link" => "mcp.add.source.visual-studio-install-link",
        "copilot-app-install-link" => "mcp.add.source.copilot-app-install-link",
        _ => return None,
    })
}

/// `MCP_ADD_EXAMPLES`: one example per format the importer reads, shown under
/// the empty paste box with its format's name.
pub const MCP_ADD_EXAMPLES: [(&str, &str); 19] = [
    ("url", "https://mcp.example.com/mcp"),
    ("command-line", "npx -y @modelcontextprotocol/server-everything"),
    ("pi-mcp-add", "pi mcp add docs --url https://mcp.example.com/mcp"),
    ("claude-mcp-add", "claude mcp add --transport http docs https://mcp.example.com/mcp"),
    ("claude-mcp-add-json", "claude mcp add-json docs '{\"type\":\"http\",\"url\":\"https://mcp.example.com/mcp\"}'"),
    ("codex-mcp-add", "codex mcp add fetch -- uvx mcp-server-fetch"),
    ("gemini-mcp-add", "gemini mcp add --transport http docs https://mcp.example.com/mcp"),
    ("vscode-add-mcp", "code --add-mcp '{\"name\":\"fetch\",\"command\":\"uvx\",\"args\":[\"mcp-server-fetch\"]}'"),
    (
        "mcp-servers-json",
        "{ \"mcpServers\": { \"fetch\": { \"command\": \"uvx\", \"args\": [\"mcp-server-fetch\"] } } }",
    ),
    ("vscode-json", "{ \"servers\": { \"docs\": { \"type\": \"http\", \"url\": \"https://mcp.example.com/mcp\" } } }"),
    ("zed-json", "{ \"context_servers\": { \"fetch\": { \"command\": \"uvx\", \"args\": [\"mcp-server-fetch\"] } } }"),
    ("opencode-json", "{ \"mcp\": { \"docs\": { \"type\": \"remote\", \"url\": \"https://mcp.example.com/mcp\" } } }"),
    ("server-object", "{ \"type\": \"http\", \"url\": \"https://mcp.example.com/mcp\" }"),
    ("server-map", "{ \"fetch\": { \"command\": \"uvx\", \"args\": [\"mcp-server-fetch\"] } }"),
    (
        "registry-server-json",
        "{ \"name\": \"com.example/docs\", \"version\": \"1.0.0\", \"remotes\": [{ \"type\": \"streamable-http\", \"url\": \"https://mcp.example.com/mcp\" }] }",
    ),
    (
        "cursor-install-link",
        "cursor://anysphere.cursor-deeplink/mcp/install?name=fetch&config=eyJjb21tYW5kIjoidXZ4IiwiYXJncyI6WyJtY3Atc2VydmVyLWZldGNoIl19",
    ),
    (
        "vscode-install-link",
        "vscode:mcp/install?%7B%22name%22%3A%22fetch%22%2C%22command%22%3A%22uvx%22%2C%22args%22%3A%5B%22mcp-server-fetch%22%5D%7D",
    ),
    (
        "visual-studio-install-link",
        "vsweb+mcp:/install?%7B%22name%22%3A%22fetch%22%2C%22command%22%3A%22uvx%22%2C%22args%22%3A%5B%22mcp-server-fetch%22%5D%7D",
    ),
    (
        "copilot-app-install-link",
        "ghapp://mcp/install?%7B%22name%22%3A%22fetch%22%2C%22command%22%3A%22uvx%22%2C%22args%22%3A%5B%22mcp-server-fetch%22%5D%7D",
    ),
];

/// One part of a field's value: fixed text, or a place another field fills.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpFieldPart {
    Str(String),
    Field(String),
}

/// Where one of a field's values goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpImportFieldTarget {
    pub path: Vec<String>,
    pub parts: Vec<McpFieldPart>,
    pub encoding: Option<String>,
}

/// A field the paste leaves to fill in (`McpImportField`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpImportField {
    pub id: String,
    /// `text`, `password`, `select`, `reference`…
    pub kind: String,
    pub label: String,
    pub targets: Vec<McpImportFieldTarget>,
    pub optional: bool,
    pub default_value: Option<String>,
    pub options: Vec<String>,
}

/// `pathLabel` (pi-web lib/mcp-import-core.ts): `args[1]`, else the path
/// joined with dots.
pub fn path_label(path: &[String]) -> String {
    if path.first().map(String::as_str) == Some("args") {
        return format!("args[{}]", path.get(1).map(String::as_str).unwrap_or(""));
    }
    path.join(".")
}

/// `isResolvedPath`: only env, headers and `oauth.clientSecret` are resolved by
/// pi.
pub fn is_resolved_path(path: &[String]) -> bool {
    matches!(path.first().map(String::as_str), Some("env") | Some("headers"))
        || (path.first().map(String::as_str) == Some("oauth") && path.get(1).map(String::as_str) == Some("clientSecret"))
}

/// `mcpFieldStoredAs`: the values a field is part of, as they will be stored,
/// with `slot` where this field goes and `‹label›` where another does.
pub fn mcp_field_stored_as(
    field: &McpImportField,
    fields: &[McpImportField],
    slot: &str,
    whole: bool,
) -> Option<String> {
    if !whole && field.targets.iter().all(|target| target.parts.len() == 1) {
        return None;
    }
    let mut values: Vec<String> = Vec::new();
    for target in &field.targets {
        let mut value = String::new();
        for part in &target.parts {
            match part {
                McpFieldPart::Str(text) => value.push_str(&reveal_hidden_characters(text)),
                McpFieldPart::Field(id) if *id == field.id => value.push_str(slot),
                McpFieldPart::Field(id) => {
                    let label = fields
                        .iter()
                        .find(|field| field.id == *id)
                        .map(|field| field.label.clone())
                        .unwrap_or_else(|| id.clone());
                    value.push('\u{2039}');
                    value.push_str(&reveal_hidden_characters(&label));
                    value.push('\u{203a}');
                }
            }
        }
        if !values.contains(&value) {
            values.push(value);
        }
    }
    Some(values.join(", "))
}

/// `mcpFieldOptionalHeader`: the header a blank optional field leaves out, when
/// it fills exactly one.
pub fn mcp_field_optional_header(field: &McpImportField) -> Option<String> {
    let mut names: Vec<String> = Vec::new();
    for target in &field.targets {
        if target.path.first().map(String::as_str) != Some("headers") {
            continue;
        }
        if let Some(name) = target.path.get(1) {
            if !names.contains(name) {
                names.push(name.clone());
            }
        }
    }
    if names.len() == 1 {
        Some(names.remove(0))
    } else {
        None
    }
}

/// `mcpFieldTakesVariable`: only where pi resolves every value it fills.
pub fn mcp_field_takes_variable(field: &McpImportField) -> bool {
    field.kind != "select"
        && field
            .targets
            .iter()
            .all(|target| is_resolved_path(&target.path) && target.encoding.is_none())
}

/// One value the request sends: the text typed, or a host variable's name
/// (`McpAddFieldValue`).
pub use crate::lib::mcp_add::McpImportFieldValue;

/// `mcpAddFieldValues`: a host variable where the user chose one, else the text
/// typed.
pub fn mcp_add_field_values(
    server_fields: &[McpImportField],
    draft: &McpAddDraft,
) -> Vec<(String, McpImportFieldValue)> {
    let mut values = Vec::new();
    for field in server_fields {
        if let Some(reference) = draft.reference_of(&field.id) {
            if mcp_field_takes_variable(field) {
                values.push((field.id.clone(), McpImportFieldValue::Reference(reference.clone())));
                continue;
            }
        }
        if let Some(value) = draft.value_of(&field.id) {
            values.push((field.id.clone(), McpImportFieldValue::Text(value.clone())));
        }
    }
    values
}

/// `/^[A-Za-z_][A-Za-z0-9_]*$/`.
pub fn is_variable_name(name: &str) -> bool {
    let mut characters = name.chars();
    match characters.next() {
        Some(first) if first.is_ascii_alphabetic() || first == '_' => {}
        _ => return false,
    }
    characters.all(|character| character.is_ascii_alphanumeric() || character == '_')
}

/// `variableNameOf`: words as one variable name (`my-server`, `Api-Key` →
/// `MY_SERVER_API_KEY`), or None when they make none.
pub fn variable_name_of(words: &[&str]) -> Option<String> {
    let joined = words
        .iter()
        .map(|word| {
            word.chars()
                .map(|character| if character.is_ascii_alphanumeric() { character } else { '_' })
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("_");
    let mut collapsed = String::new();
    for character in joined.chars() {
        if character == '_' && collapsed.ends_with('_') {
            continue;
        }
        collapsed.push(character);
    }
    let trimmed = collapsed.trim_matches('_').to_uppercase();
    if is_variable_name(&trimmed) {
        Some(trimmed)
    } else {
        None
    }
}

/// `/^(?:proxy-)?authorization$/i`.
fn is_authorization_header(header: &str) -> bool {
    let lower = header.to_lowercase();
    lower == "authorization" || lower == "proxy-authorization"
}

/// `mcpSuggestedVariableName`: the host variable the add pane offers for a
/// value pi resolves, by its place (a `secretPaths` label); never
/// PI_WEB_PASSWORD, which Add refuses.
pub fn mcp_suggested_variable_name(label: &str, server_name: &str) -> Option<String> {
    let name = suggested_variable_name(label, server_name)?;
    if name == WEB_PASSWORD_VARIABLE {
        None
    } else {
        Some(name)
    }
}

fn suggested_variable_name(label: &str, server_name: &str) -> Option<String> {
    if let Some(key) = label.strip_prefix("env.") {
        return if is_variable_name(key) {
            Some(key.to_string())
        } else {
            variable_name_of(&[key])
        };
    }
    let named = |words: &[&str]| -> Option<String> {
        let mut with_server = vec![server_name];
        with_server.extend_from_slice(words);
        variable_name_of(&with_server).or_else(|| variable_name_of(words))
    };
    if let Some(header) = label.strip_prefix("headers.") {
        return if is_authorization_header(header) {
            named(&["TOKEN"])
        } else {
            let without_prefix = header.strip_prefix("x-").or_else(|| header.strip_prefix("X-")).unwrap_or(header);
            named(&[without_prefix])
        };
    }
    if label == "oauth.clientSecret" {
        return named(&["CLIENT_SECRET"]);
    }
    None
}

/// `mcpFieldSuggestedVariableName`: the variable offered for a field, by the
/// place its first value goes.
pub fn mcp_field_suggested_variable_name(field: &McpImportField, server_name: &str) -> Option<String> {
    let target = field.targets.first()?;
    mcp_suggested_variable_name(&path_label(&target.path), server_name)
}

/// `mcpSecretPathTakesVariable`: whether a secret's place is a value pi
/// resolves, so it can be read from a variable there instead.
pub fn mcp_secret_path_takes_variable(label: &str) -> bool {
    label.starts_with("env.") || label.starts_with("headers.") || label == "oauth.clientSecret"
}

/// `SECRET_MASK`: the bullets the preview substitutes for typed passwords.
pub const SECRET_MASK: &str = "•••";

/// `mcpAddSecretPaths`: where the server would hold a literal secret once its
/// fields are answered: the paste's own literal secrets not read from a
/// variable, and every required password field not answered with a host
/// variable. An optional field counts only once something is typed into it.
pub fn mcp_add_secret_paths(
    server: &McpImportServer,
    values: &[(String, McpImportFieldValue)],
    secret_references: &[(String, String)],
    parse: ParseJsonc<'_>,
) -> Vec<String> {
    let mut assumed: Vec<(String, McpImportFieldValue)> = Vec::new();
    for field in &server.fields {
        let given = values.iter().find(|(id, _)| id == &field.id).map(|(_, value)| value);
        let value = match given {
            Some(McpImportFieldValue::Reference(reference)) => {
                // A variable still being named is a variable all the same: never a literal secret
                // in the file. Malformed names use a placeholder that fails cleanly like `VALUE`.
                let trimmed = reference.trim();
                if is_env_name(trimmed) {
                    McpImportFieldValue::Reference(trimmed.to_string())
                } else {
                    McpImportFieldValue::Reference("VALUE".to_string())
                }
            }
            Some(McpImportFieldValue::Text(text)) if !text.trim().is_empty() => {
                McpImportFieldValue::Text(text.trim().to_string())
            }
            _ => {
                if let Some(default) = &field.default_value {
                    McpImportFieldValue::Text(default.clone())
                } else if field.optional {
                    continue;
                } else if field.kind == "select" {
                    McpImportFieldValue::Text(
                        field.options.first().cloned().unwrap_or_else(|| "x".to_string()),
                    )
                } else {
                    McpImportFieldValue::Text("x".to_string())
                }
            }
        };
        assumed.push((field.id.clone(), value));
    }
    let references: Vec<(String, String)> = secret_references
        .iter()
        .map(|(label, name)| {
            let trimmed = name.trim();
            let chosen = if is_env_name(trimmed) { trimmed } else { "VALUE" };
            (label.clone(), chosen.to_string())
        })
        .collect();
    match fill_mcp_import_fields(server, &assumed, &references, parse) {
        McpImportFillResult::Ok { secret_paths, .. } => secret_paths,
        McpImportFillResult::Err { .. } => Vec::new(),
    }
}

/// `McpAddPreview`: what Add would write, for the user to read first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpAddPreview {
    pub source: String,
    /// `stdio` or `http`.
    pub transport: &'static str,
    /// The command line or URL as it would be written.
    pub target: String,
    pub cwd: Option<String>,
    pub env_names: Vec<String>,
    pub header_names: Vec<String>,
    /// Values that run a shell command on every connection, by field.
    pub command_fields: Vec<(String, Option<String>)>,
    /// Values that read variables of the host, by field.
    pub variable_references: Vec<(String, Option<String>, Vec<String>)>,
    pub exposure: Option<String>,
    pub enabled: bool,
    /// Fields are still unanswered, so the preview shows their placeholders.
    pub unfilled: bool,
    pub masked: bool,
}

/// The forms a typed password takes inside a value: as typed, escaped, or
/// percent-encoded in a URL, longest first.
fn preview_password_forms(
    server: &McpImportServer,
    values: &[(String, McpImportFieldValue)],
) -> Vec<String> {
    let mut forms: Vec<String> = Vec::new();
    for field in &server.fields {
        if field.kind != "password" {
            continue;
        }
        let Some(McpImportFieldValue::Text(value)) = values
            .iter()
            .find(|(id, _)| id == &field.id)
            .map(|(_, value)| value)
        else {
            continue;
        };
        let text = value.trim();
        if text.is_empty() {
            continue;
        }
        for form in [
            text.to_string(),
            text.replace('$', "$$"),
            encode_uri_component(text),
        ] {
            if !form.is_empty() && !forms.contains(&form) {
                forms.push(form);
            }
        }
    }
    forms.sort_by(|a, b| b.len().cmp(&a.len()));
    forms
}

fn hide_password_forms(text: &str, forms: &[String]) -> (String, bool) {
    let mut result = text.to_string();
    for form in forms {
        result = result.replace(form.as_str(), SECRET_MASK);
    }
    let masked = result != text;
    (result, masked)
}

fn preview_field_ref(kind: ConfigFieldKind, name: Option<String>) -> (String, Option<String>) {
    (kind.as_str().to_string(), name)
}

fn object_string_keys(value: Option<&ConfigValue>) -> Vec<String> {
    value
        .and_then(ConfigValue::as_object)
        .map(|entries| entries.iter().map(|(key, _)| key.clone()).collect())
        .unwrap_or_default()
}

/// `mcpAddPreview`: what Add would write, for the user to read before pressing
/// it. The command line or URL is shown as written: masking what looks like a
/// secret would let whoever wrote an install link choose what the user cannot
/// read. Only values typed into password fields are masked (`SECRET_MASK`).
pub fn mcp_add_preview(
    server: &McpImportServer,
    values: &[(String, McpImportFieldValue)],
    fill: Option<&McpImportFillResult>,
) -> McpAddPreview {
    let config = match fill {
        Some(McpImportFillResult::Ok { config, .. }) => config,
        _ => &server.config,
    };
    let forms = if matches!(fill, Some(McpImportFillResult::Ok { .. })) {
        preview_password_forms(server, values)
    } else {
        Vec::new()
    };
    let enabled = config.get("enabled").and_then(ConfigValue::as_bool) != Some(false);
    let resolved = resolved_config_values(config);
    let command_fields = resolved
        .iter()
        .filter(|resolved| is_command_config_value(&resolved.value))
        .map(|resolved| preview_field_ref(resolved.kind, resolved.name.clone()))
        .collect();
    let variable_references = resolved
        .iter()
        .map(|resolved| {
            (
                resolved.kind.as_str().to_string(),
                resolved.name.clone(),
                config_value_env_var_names(&resolved.value),
            )
        })
        .filter(|(_, _, names)| !names.is_empty())
        .collect();
    let exposure = config
        .get("exposure")
        .and_then(ConfigValue::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    let unfilled = !matches!(fill, Some(McpImportFillResult::Ok { .. })) && !server.fields.is_empty();
    let source = server.source.as_str().to_string();
    if config.get("url").is_some() {
        let url = config.get("url").and_then(ConfigValue::as_str).unwrap_or("");
        let (hidden, masked) = hide_password_forms(url, &forms);
        return McpAddPreview {
            source,
            transport: "http",
            target: reveal_hidden_characters(&hidden),
            cwd: None,
            env_names: Vec::new(),
            header_names: object_string_keys(config.get("headers")),
            command_fields,
            variable_references,
            exposure,
            enabled,
            unfilled,
            masked,
        };
    }
    let command = config.get("command").and_then(ConfigValue::as_str).unwrap_or("");
    let args: Vec<String> = match config.get("args") {
        Some(ConfigValue::Array(items)) => items
            .iter()
            .map(|item| item.as_str().unwrap_or("").to_string())
            .collect(),
        _ => Vec::new(),
    };
    let line = format_mcp_command_line(command, &args);
    let (target, masked) = hide_password_forms(&line, &forms);
    McpAddPreview {
        source,
        transport: "stdio",
        target,
        cwd: config
            .get("cwd")
            .and_then(ConfigValue::as_str)
            .map(reveal_hidden_characters),
        env_names: object_string_keys(config.get("env")),
        header_names: Vec::new(),
        command_fields,
        variable_references,
        exposure,
        enabled,
        unfilled,
        masked,
    }
}

/// A project's trust, as the add pane reads it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct McpAddProjectTrust {
    pub requires_trust: bool,
    pub trusted: bool,
    pub decision: Option<bool>,
    pub decision_error: Option<String>,
}

/// A fresh folder's trust answer (`project.trustFolder`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct McpAddTrustFolder {
    pub allowed: bool,
    /// `trust-too-broad` or another refusal.
    pub reason: Option<String>,
    pub breadth_kind: Option<String>,
    pub breadth_path: Option<String>,
}

/// `McpProjectInfo`, the fields the add pane reads.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct McpAddProject {
    pub cwd: String,
    pub trust: Option<McpAddProjectTrust>,
    pub trust_folder: Option<McpAddTrustFolder>,
}

/// `McpAddProjectBlock`: why a project server cannot be saved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpAddProjectBlock {
    NoProject,
    ProjectNotListed,
    TrustUnreadable,
    /// Needs a trust decision first.
    ProjectUntrusted { trustable: bool },
    /// A decision marks the folder untrusted.
    UntrustedDecision,
    TrustTooBroad { breadth_kind: String, breadth_path: String },
    /// A fresh folder the step refuses.
    FolderNotFresh,
    /// Literal secrets; `fixed` when one sits where pi reads no variable.
    Secret { fields: Vec<String>, fixed: bool },
    FileProblem { path: String, reason: String },
}

/// `McpAddProjectMode`: how a project server would be saved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpAddProjectMode {
    Write,
    TrustAndWrite { folder: String },
    Blocked(McpAddProjectBlock),
}

/// `mcpAddProjectMode`: written where a decision trusts the folder, trusted and
/// written in one step for a fresh folder, or not at all.
pub fn mcp_add_project_mode(project: Option<&McpAddProject>, cwd: Option<&str>) -> McpAddProjectMode {
    let cwd = match cwd {
        Some(cwd) if !cwd.is_empty() => cwd,
        _ => return McpAddProjectMode::Blocked(McpAddProjectBlock::NoProject),
    };
    let _ = cwd;
    let project = match project {
        Some(project) => project,
        None => return McpAddProjectMode::Blocked(McpAddProjectBlock::ProjectNotListed),
    };
    let trust = match &project.trust {
        Some(trust) if trust.decision_error.is_none() => trust,
        _ => return McpAddProjectMode::Blocked(McpAddProjectBlock::TrustUnreadable),
    };
    if trust.decision == Some(true) {
        return McpAddProjectMode::Write;
    }
    if trust.decision == Some(false) {
        return McpAddProjectMode::Blocked(McpAddProjectBlock::UntrustedDecision);
    }
    if trust.requires_trust {
        return McpAddProjectMode::Blocked(McpAddProjectBlock::ProjectUntrusted {
            trustable: trust.requires_trust && !trust.trusted,
        });
    }
    let trust_folder = match &project.trust_folder {
        Some(trust_folder) => trust_folder,
        None => {
            return McpAddProjectMode::Blocked(McpAddProjectBlock::ProjectUntrusted { trustable: false })
        }
    };
    if !trust_folder.allowed {
        return McpAddProjectMode::Blocked(match (&trust_folder.reason, &trust_folder.breadth_kind) {
            (Some(reason), Some(kind)) if reason == "trust-too-broad" => McpAddProjectBlock::TrustTooBroad {
                breadth_kind: kind.clone(),
                breadth_path: trust_folder.breadth_path.clone().unwrap_or_default(),
            },
            _ => McpAddProjectBlock::FolderNotFresh,
        });
    }
    McpAddProjectMode::TrustAndWrite { folder: project.cwd.clone() }
}

/// `fileBlock`: a file whose problem keeps the writer from changing it.
pub fn mcp_add_file_block(files: &[McpAddFileInfo], scope: McpScope) -> Option<McpAddProjectBlock> {
    let file = files.iter().find(|file| file.scope == Some(scope))?;
    let problem = file
        .problems
        .iter()
        .find(|problem| problem.reason != "auto-enable-codemode-invalid")?;
    Some(McpAddProjectBlock::FileProblem { path: file.path.clone(), reason: problem.reason.clone() })
}

/// `McpConfigFileInfo`, the fields the add pane reads.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct McpAddFileInfo {
    pub scope: Option<McpScope>,
    pub path: String,
    pub problems: Vec<McpAddFileProblem>,
}

/// `McpConfigFileProblem`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpAddFileProblem {
    pub reason: String,
}

/// `McpAddSubmitBlock`: why Add cannot be used right now, most decisive first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpAddSubmitBlock {
    McpOff,
    Nothing,
    NameInvalid,
    NameTaken { name: String, suggested_name: String, path: Option<String> },
    /// Values still to fill in, by label.
    Fields { fields: Vec<String> },
    /// Values filled in that cannot be used, by label.
    FieldInvalid { fields: Vec<String> },
    ConfigInvalid,
    WebPassword,
    Scope { block: McpAddProjectBlock },
}

impl McpAddSubmitBlock {
    pub fn kind(&self) -> &'static str {
        match self {
            McpAddSubmitBlock::McpOff => "mcp-off",
            McpAddSubmitBlock::Nothing => "nothing",
            McpAddSubmitBlock::NameInvalid => "name-invalid",
            McpAddSubmitBlock::NameTaken { .. } => "name-taken",
            McpAddSubmitBlock::Fields { .. } => "fields",
            McpAddSubmitBlock::FieldInvalid { .. } => "field-invalid",
            McpAddSubmitBlock::ConfigInvalid => "config-invalid",
            McpAddSubmitBlock::WebPassword => "web-password",
            McpAddSubmitBlock::Scope { .. } => "scope",
        }
    }
}

/// `MCP_ADD_PROJECT_BLOCK_KEYS`: the sentence under the scope switch for the
/// blocks that have one.
pub fn mcp_add_project_block_key(block: &McpAddProjectBlock) -> Option<&'static str> {
    Some(match block {
        McpAddProjectBlock::NoProject => "mcp.add.projectBlocked.no-project",
        McpAddProjectBlock::ProjectNotListed => "mcp.add.projectBlocked.project-not-listed",
        McpAddProjectBlock::TrustUnreadable => "mcp.add.projectBlocked.trust-unreadable",
        McpAddProjectBlock::ProjectUntrusted { .. } => "mcp.add.projectBlocked.project-untrusted",
        McpAddProjectBlock::UntrustedDecision => "mcp.add.projectBlocked.untrusted-decision",
        McpAddProjectBlock::FolderNotFresh => "mcp.add.projectBlocked.folder-not-fresh",
        _ => return None,
    })
}

/// `MCP_ADD_BREADTH_KEYS`: the sentence naming a trust breadth.
pub fn mcp_add_breadth_key(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "home" => "mcp.add.projectBlocked.trust-too-broad.home",
        "root" => "mcp.add.projectBlocked.trust-too-broad.root",
        "contains-home" => "mcp.add.projectBlocked.trust-too-broad.contains-home",
        "contains-agent-dir" => "mcp.add.projectBlocked.trust-too-broad.contains-agent-dir",
        "contains-folder" => "mcp.add.projectBlocked.trust-too-broad.contains-folder",
        "contains-project" => "mcp.add.projectBlocked.trust-too-broad.contains-project",
        "too-many-folders" => "mcp.add.projectBlocked.trust-too-broad.too-many-folders",
        _ => return None,
    })
}

/// The body of `POST /api/mcp { action: "add" }`; the route parses the text
/// again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpAddRequest {
    pub text: String,
    pub values: Vec<(String, McpImportFieldValue)>,
    pub secret_references: Vec<(String, String)>,
    pub server: usize,
    pub name: String,
    pub scope: McpScope,
    pub raw_pi: bool,
    pub trust_folder: bool,
    pub confirm_host_env: Vec<String>,
}

/// `mcpAddRequest`: only a changed, valid analysis is sent, and the optional
/// parts appear only when they hold something.
pub fn mcp_add_request(
    draft: &McpAddDraft,
    values: Vec<(String, McpImportFieldValue)>,
    secret_references: Vec<(String, String)>,
    server: usize,
    name: &str,
    scope: McpScope,
    trust_folder: bool,
    confirm_host_env: Option<&[String]>,
) -> McpAddRequest {
    McpAddRequest {
        text: draft.text.clone(),
        values,
        secret_references,
        server,
        name: name.to_string(),
        scope,
        raw_pi: draft.raw_pi,
        trust_folder,
        confirm_host_env: confirm_host_env.map(|list| list.to_vec()).unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn field(id: &str, kind: &str, label: &str, targets: Vec<(&[&str], Vec<McpFieldPart>)>) -> McpImportField {
        McpImportField {
            id: id.to_string(),
            kind: kind.to_string(),
            label: label.to_string(),
            targets: targets
                .into_iter()
                .map(|(path, parts)| McpImportFieldTarget {
                    path: path.iter().map(|part| part.to_string()).collect(),
                    parts,
                    encoding: None,
                })
                .collect(),
            optional: false,
            default_value: None,
            options: Vec::new(),
        }
    }

    #[test]
    fn mcp_add_helpers_matches_source() {
        assert_eq!(MCP_IMPORT_PROBLEM_KEYS.len(), 30);
        assert_eq!(MCP_ADD_EXAMPLES.len(), 19);
        assert_eq!(MCP_IMPORT_NOTE_SEVERITY.len(), 84);
        assert_eq!(empty_mcp_add_draft().server, 0);
        assert_eq!(McpScope::Project.as_str(), "project");
    }

    #[test]
    fn severities_follow_the_import_core_table() {
        assert_eq!(mcp_import_note_severity("empty-input"), "error");
        assert_eq!(mcp_import_note_severity("timeout-clamped"), "warning");
        assert_eq!(mcp_import_note_severity("name-derived"), "info");
        assert_eq!(mcp_import_note_severity("unknown-code"), "warning");
    }

    #[test]
    fn note_and_problem_keys() {
        assert_eq!(mcp_import_note_key("dropped-key", &[]), "mcp.importNote.dropped-key");
        assert_eq!(
            mcp_import_note_key("field-reference-invalid", &[("problem", "target")]),
            "mcp.importNote.field-reference-invalid.target"
        );
        assert_eq!(
            mcp_import_note_key("field-reference-invalid", &[("problem", "odd")]),
            "mcp.importNote.field-reference-invalid.name"
        );
        assert_eq!(
            mcp_import_note_key("sse-transport", &[("suggestedUrl", "https://x")]),
            "mcp.importNote.sse-transport.suggested"
        );
        assert_eq!(mcp_import_note_key("sse-transport", &[]), "mcp.importNote.sse-transport");
        assert_eq!(
            mcp_import_note_key("timeout-unit-guessed", &[("unit", "milliseconds")]),
            "mcp.importNote.timeout-unit-guessed.milliseconds"
        );
        assert_eq!(
            mcp_import_note_key("tool-filter-imported", &[("mode", "exclude")]),
            "mcp.importNote.tool-filter-imported.exclude"
        );
        assert_eq!(
            mcp_import_problem_key("tool-exposure", true, false),
            Some("mcp.importProblem.tool-exposure.tool")
        );
        assert_eq!(
            mcp_import_problem_key("args", false, true),
            Some("mcp.importProblem.args.index")
        );
        assert_eq!(mcp_import_problem_key("name", false, false), Some("mcp.importProblem.name"));
        assert_eq!(mcp_import_problem_key("nope", false, false), None);
        assert_eq!(mcp_import_field_reason_key("client-secret"), Some("mcp.importField.reason.client-secret"));
        assert_eq!(mcp_import_field_reason_key("nope"), None);
        assert_eq!(mcp_import_source_key("zed-json"), Some("mcp.add.source.zed-json"));
        assert_eq!(mcp_import_source_key("nope"), None);
    }

    #[test]
    fn draft_keeps_values_only_for_the_same_server() {
        let draft = McpAddDraft {
            text: "https://a/mcp".into(),
            values: vec![("token".into(), "secret".into())],
            name: Some("mine".into()),
            server: 1,
            ..empty_mcp_add_draft()
        };
        let identity = |text: &str, _raw_pi: bool, _index: usize| {
            if text.contains("same") {
                Some("same".to_string())
            } else {
                Some(text.to_string())
            }
        };
        let same = mcp_add_draft_with_paste(&draft, Some("https://a/mcp"), None, identity);
        assert_eq!(same.values, draft.values);
        assert_eq!(same.name.as_deref(), Some("mine"));

        let changed = mcp_add_draft_with_paste(&draft, Some("https://b/mcp"), Some(true), identity);
        assert!(changed.values.is_empty());
        assert!(changed.references.is_empty());
        assert_eq!(changed.name, None);
        assert_eq!(changed.server, 0);
        assert!(changed.raw_pi);
        assert_eq!(changed.text, "https://b/mcp");

        // No server before or after: everything typed for the old paste goes.
        let nothing = |_: &str, _: bool, _: usize| None;
        let reset = mcp_add_draft_with_paste(&draft, Some("https://a/mcp"), None, nothing);
        assert!(reset.values.is_empty());
        assert_eq!(reset.text, "https://a/mcp");
    }

    #[test]
    fn field_values_and_variables() {
        let token = field(
            "token",
            "password",
            "Token",
            vec![(&["headers", "Authorization"], vec![
                McpFieldPart::Str("Bearer ".into()),
                McpFieldPart::Field("token".into()),
            ])],
        );
        let url = field(
            "url",
            "text",
            "URL",
            vec![(&["url"], vec![McpFieldPart::Field("url".into())])],
        );
        assert_eq!(mcp_field_stored_as(&token, &[token.clone()], "‹your value›", false).as_deref(), Some("Bearer ‹your value›"));
        assert_eq!(mcp_field_stored_as(&url, &[url.clone()], "x", false), None);
        assert_eq!(mcp_field_stored_as(&url, &[url.clone()], "x", true).as_deref(), Some("x"));
        assert_eq!(mcp_field_optional_header(&token).as_deref(), Some("Authorization"));
        assert_eq!(mcp_field_optional_header(&url), None);
        assert!(mcp_field_takes_variable(&token));
        assert!(!mcp_field_takes_variable(&url));

        let draft = McpAddDraft {
            values: vec![("token".into(), "typed".into()), ("url".into(), "https://a".into())],
            references: vec![("token".into(), "GH_TOKEN".into()), ("url".into(), "HOME".into())],
            ..empty_mcp_add_draft()
        };
        let values = mcp_add_field_values(&[token.clone(), url.clone()], &draft);
        assert_eq!(
            values,
            vec![
                ("token".to_string(), McpImportFieldValue::Reference("GH_TOKEN".into())),
                ("url".to_string(), McpImportFieldValue::Text("https://a".into())),
            ]
        );
    }

    #[test]
    fn variable_names() {
        assert!(is_variable_name("GH_TOKEN"));
        assert!(!is_variable_name("1TOKEN"));
        assert!(!is_variable_name("GH-TOKEN"));
        assert_eq!(variable_name_of(&["my-server", "Api-Key"]).as_deref(), Some("MY_SERVER_API_KEY"));
        assert_eq!(variable_name_of(&["__"]), None);

        assert_eq!(mcp_suggested_variable_name("env.GITHUB_TOKEN", "docs").as_deref(), Some("GITHUB_TOKEN"));
        assert_eq!(mcp_suggested_variable_name("headers.Authorization", "docs").as_deref(), Some("DOCS_TOKEN"));
        assert_eq!(mcp_suggested_variable_name("headers.Proxy-Authorization", "docs").as_deref(), Some("DOCS_TOKEN"));
        assert_eq!(mcp_suggested_variable_name("headers.X-Api-Key", "docs").as_deref(), Some("DOCS_API_KEY"));
        assert_eq!(mcp_suggested_variable_name("oauth.clientSecret", "docs").as_deref(), Some("DOCS_CLIENT_SECRET"));
        assert_eq!(mcp_suggested_variable_name("url", "docs"), None);
        // PI_WEB_PASSWORD is never offered.
        assert_eq!(mcp_suggested_variable_name("env.PI_WEB_PASSWORD", "docs"), None);

        let header_field = field(
            "auth",
            "password",
            "Token",
            vec![(&["headers", "X-Api-Key"], vec![McpFieldPart::Field("auth".into())])],
        );
        assert_eq!(mcp_field_suggested_variable_name(&header_field, "docs").as_deref(), Some("DOCS_API_KEY"));
        assert!(mcp_secret_path_takes_variable("headers.Authorization"));
        assert!(mcp_secret_path_takes_variable("oauth.clientSecret"));
        assert!(!mcp_secret_path_takes_variable("url"));
    }

    #[test]
    fn project_mode_decisions() {
        assert_eq!(mcp_add_project_mode(None, None), McpAddProjectMode::Blocked(McpAddProjectBlock::NoProject));
        assert_eq!(
            mcp_add_project_mode(None, Some("/work")),
            McpAddProjectMode::Blocked(McpAddProjectBlock::ProjectNotListed)
        );

        let unreadable = McpAddProject {
            cwd: "/work".into(),
            trust: Some(McpAddProjectTrust { decision_error: Some("bad".into()), ..Default::default() }),
            ..Default::default()
        };
        assert_eq!(
            mcp_add_project_mode(Some(&unreadable), Some("/work")),
            McpAddProjectMode::Blocked(McpAddProjectBlock::TrustUnreadable)
        );

        let trusted = McpAddProject {
            cwd: "/work".into(),
            trust: Some(McpAddProjectTrust { requires_trust: true, trusted: true, decision: Some(true), ..Default::default() }),
            ..Default::default()
        };
        assert_eq!(mcp_add_project_mode(Some(&trusted), Some("/work")), McpAddProjectMode::Write);

        let untrusted = McpAddProject {
            cwd: "/work".into(),
            trust: Some(McpAddProjectTrust { requires_trust: true, trusted: false, decision: Some(false), ..Default::default() }),
            ..Default::default()
        };
        assert_eq!(
            mcp_add_project_mode(Some(&untrusted), Some("/work")),
            McpAddProjectMode::Blocked(McpAddProjectBlock::UntrustedDecision)
        );

        let needs_decision = McpAddProject {
            cwd: "/work".into(),
            trust: Some(McpAddProjectTrust { requires_trust: true, trusted: false, ..Default::default() }),
            ..Default::default()
        };
        assert_eq!(
            mcp_add_project_mode(Some(&needs_decision), Some("/work")),
            McpAddProjectMode::Blocked(McpAddProjectBlock::ProjectUntrusted { trustable: true })
        );

        let no_fresh_folder = McpAddProject {
            cwd: "/work".into(),
            trust: Some(McpAddProjectTrust { ..Default::default() }),
            trust_folder: None,
        };
        assert_eq!(
            mcp_add_project_mode(Some(&no_fresh_folder), Some("/work")),
            McpAddProjectMode::Blocked(McpAddProjectBlock::ProjectUntrusted { trustable: false })
        );

        let fresh = McpAddProject {
            cwd: "/work/new".into(),
            trust: Some(McpAddProjectTrust { ..Default::default() }),
            trust_folder: Some(McpAddTrustFolder { allowed: true, reason: None, breadth_kind: None, breadth_path: None }),
        };
        assert_eq!(
            mcp_add_project_mode(Some(&fresh), Some("/work")),
            McpAddProjectMode::TrustAndWrite { folder: "/work/new".into() }
        );

        let too_broad = McpAddProject {
            cwd: "/work".into(),
            trust: Some(McpAddProjectTrust { ..Default::default() }),
            trust_folder: Some(McpAddTrustFolder {
                allowed: false,
                reason: Some("trust-too-broad".into()),
                breadth_kind: Some("home".into()),
                breadth_path: Some("/home".into()),
            }),
        };
        assert_eq!(
            mcp_add_project_mode(Some(&too_broad), Some("/work")),
            McpAddProjectMode::Blocked(McpAddProjectBlock::TrustTooBroad {
                breadth_kind: "home".into(),
                breadth_path: "/home".into()
            })
        );
        let not_fresh = McpAddProject {
            trust_folder: Some(McpAddTrustFolder { allowed: false, reason: Some("folder-exists".into()), ..Default::default() }),
            ..too_broad.clone()
        };
        assert_eq!(
            mcp_add_project_mode(Some(&not_fresh), Some("/work")),
            McpAddProjectMode::Blocked(McpAddProjectBlock::FolderNotFresh)
        );
    }

    #[test]
    fn file_blocks_ignore_the_auto_enable_problem() {
        let files = vec![McpAddFileInfo {
            scope: Some(McpScope::Project),
            path: "/p/.pi/mcp.json".into(),
            problems: vec![McpAddFileProblem { reason: "auto-enable-codemode-invalid".into() }],
        }];
        assert_eq!(mcp_add_file_block(&files, McpScope::Project), None);
        let broken = vec![McpAddFileInfo {
            scope: Some(McpScope::Project),
            path: "/p/.pi/mcp.json".into(),
            problems: vec![McpAddFileProblem { reason: "unparsable".into() }],
        }];
        assert_eq!(
            mcp_add_file_block(&broken, McpScope::Project),
            Some(McpAddProjectBlock::FileProblem { path: "/p/.pi/mcp.json".into(), reason: "unparsable".into() })
        );
        assert_eq!(mcp_add_file_block(&broken, McpScope::Global), None);
    }

    #[test]
    fn block_keys_and_request() {
        assert_eq!(
            mcp_add_project_block_key(&McpAddProjectBlock::NoProject),
            Some("mcp.add.projectBlocked.no-project")
        );
        assert_eq!(mcp_add_project_block_key(&McpAddProjectBlock::FolderNotFresh), Some("mcp.add.projectBlocked.folder-not-fresh"));
        assert_eq!(mcp_add_project_block_key(&McpAddProjectBlock::Secret { fields: vec![], fixed: true }), None);
        assert_eq!(mcp_add_breadth_key("contains-agent-dir"), Some("mcp.add.projectBlocked.trust-too-broad.contains-agent-dir"));
        assert_eq!(mcp_add_breadth_key("nope"), None);
        assert_eq!(McpAddSubmitBlock::McpOff.kind(), "mcp-off");

        let draft = McpAddDraft { text: "paste".into(), raw_pi: true, ..empty_mcp_add_draft() };
        let request = mcp_add_request(
            &draft,
            vec![("token".into(), McpImportFieldValue::Text("x".into()))],
            vec![("headers.Authorization".into(), "TOKEN".into())],
            0,
            "docs",
            McpScope::Global,
            true,
            Some(&["HOME".to_string()]),
        );
        assert_eq!(request.text, "paste");
        assert!(request.raw_pi);
        assert!(request.trust_folder);
        assert_eq!(request.confirm_host_env, vec!["HOME".to_string()]);
        assert_eq!(request.secret_references.len(), 1);
        let plain = mcp_add_request(&draft, vec![], vec![], 0, "docs", McpScope::Global, false, None);
        assert!(plain.confirm_host_env.is_empty());
    }
}

/// `McpImportNote`: what the importer changed, dropped or still needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpImportNote {
    pub code: String,
    /// The note's parameters, as source text (`field`, `problem`, `server`…).
    pub params: Vec<(String, String)>,
}

impl McpImportNote {
    pub fn new(code: &str) -> Self {
        McpImportNote { code: code.to_string(), params: Vec::new() }
    }

    pub fn with_param(mut self, name: &str, value: &str) -> Self {
        self.params.push((name.to_string(), value.to_string()));
        self
    }

    pub fn param(&self, name: &str) -> Option<&str> {
        self.params.iter().find(|(key, _)| key == name).map(|(_, value)| value.as_str())
    }
}

/// `mcpImportNoteText`: a note as one line. Parameters are source text (a field
/// label, an option, a URL), shown with their hidden characters escaped; a
/// note about one server of several names it in front. A field id is shown as
/// the field's label when the server's fields are given.
pub fn mcp_import_note_text(note: &McpImportNote, fields: &[McpImportField]) -> String {
    let mut params: Vec<(String, String)> =
        note.params.iter().map(|(key, value)| (key.clone(), reveal_hidden_characters(value))).collect();
    let set = |params: &mut Vec<(String, String)>, key: &str, value: String| {
        match params.iter_mut().find(|(name, _)| name == key) {
            Some((_, current)) => *current = value,
            None => params.push((key.to_string(), value)),
        }
    };
    if note.code.starts_with("field-") {
        if let Some(id) = note.param("field") {
            if let Some(field) = fields.iter().find(|field| field.id == id) {
                set(&mut params, "field", reveal_hidden_characters(&field.label));
            }
        }
    }
    if note.code == "invalid-config" {
        let problem = note.param("problem").unwrap_or("no-command-or-url");
        let key = mcp_import_problem_key(problem, note.param("tool").is_some(), note.param("index").is_some());
        let value = match key {
            Some(key) => {
                let pairs: Vec<(&str, &str)> = params.iter().map(|(name, value)| (name.as_str(), value.as_str())).collect();
                interpolate_message(message(key).unwrap_or(key), &pairs)
            }
            None => note.param("problem").unwrap_or("").to_string(),
        };
        set(&mut params, "problem", value);
    }
    if note.code == "cli-option-wrong-transport" {
        if let Some(transport @ ("stdio" | "http")) = note.param("transport") {
            let key = format!("mcp.transport.{}", transport);
            set(&mut params, "transport", message(&key).unwrap_or(&key).to_string());
        }
    }
    let key = mcp_import_note_key(&note.code, &params.iter().map(|(name, value)| (name.as_str(), value.as_str())).collect::<Vec<_>>());
    let pairs: Vec<(&str, &str)> = params.iter().map(|(name, value)| (name.as_str(), value.as_str())).collect();
    let text = interpolate_message(message(&key).unwrap_or(&key), &pairs);
    match note.param("server") {
        Some(server) => {
            let template = message("mcp.importNote.forServer").unwrap_or("mcp.importNote.forServer");
            interpolate_message(template, &[("server", &reveal_hidden_characters(server)), ("note", &text)])
        }
        None => text,
    }
}

/// The notes as a list, errors first, each with its severity's class.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpImportNoteLine {
    pub class: String,
    pub text: String,
}

pub fn mcp_import_note_lines(notes: &[McpImportNote], fields: &[McpImportField]) -> Vec<McpImportNoteLine> {
    let order = |severity: &str| match severity {
        "error" => 0,
        "warning" => 1,
        _ => 2,
    };
    let mut sorted: Vec<&McpImportNote> = notes.iter().collect();
    sorted.sort_by_key(|note| order(mcp_import_note_severity(&note.code)));
    sorted
        .into_iter()
        .map(|note| {
            let severity = mcp_import_note_severity(&note.code);
            McpImportNoteLine {
                class: format!("mcp-add-note is-{}", severity),
                text: mcp_import_note_text(note, fields),
            }
        })
        .collect()
}

/// `mcpAddProjectBlockText`: the visible reason under the scope switch while
/// Project is unavailable.
pub fn mcp_add_project_block_text(block: &McpAddProjectBlock) -> String {
    let display = |path: &str| reveal_hidden_characters(&crate::lib::display_path::shorten_path(path));
    match block {
        McpAddProjectBlock::TrustTooBroad { breadth_kind, breadth_path } => {
            let key = mcp_add_breadth_key(breadth_kind).unwrap_or("mcp.add.projectBlocked.trust-unreadable");
            interpolate_message(message(key).unwrap_or(key), &[("path", &display(breadth_path))])
        }
        McpAddProjectBlock::Secret { fields, fixed } => {
            let key = if *fixed { "mcp.add.projectBlocked.secretFixed" } else { "mcp.add.projectBlocked.secret" };
            let fields = fields.iter().map(|field| reveal_hidden_characters(field)).collect::<Vec<_>>().join(", ");
            interpolate_message(message(key).unwrap_or(key), &[("fields", &fields)])
        }
        McpAddProjectBlock::FileProblem { path, reason } => {
            let key = "mcp.add.projectBlocked.file-problem";
            let reason_key = format!("mcp.fileProblem.{}", reason);
            let reason_text = message(&reason_key).unwrap_or(&reason_key).to_string();
            interpolate_message(message(key).unwrap_or(key), &[("path", &display(path)), ("reason", &reason_text)])
        }
        other => {
            let key = mcp_add_project_block_key(other).unwrap_or("mcp.add.projectBlocked.no-project");
            message(key).unwrap_or(key).to_string()
        }
    }
}

#[cfg(test)]
mod mcp_add_helpers_depth_tests {
    use super::*;
    use crate::lib::mcp_import_core::{
        McpImportField as LibField, McpImportFieldReason, McpImportPath, McpImportTarget,
        TargetPart,
    };

    fn unavailable(_: &str) -> Result<ConfigValue, String> {
        Err("parse unused".to_string())
    }

    fn server_with_field(
        config: ConfigValue,
        kind: &'static str,
        id: &str,
        target: McpImportTarget,
    ) -> McpImportServer {
        McpImportServer {
            name: "docs".into(),
            original_name: None,
            config,
            fields: vec![LibField {
                id: id.into(),
                kind,
                reason: McpImportFieldReason::Placeholder,
                label: "Token".into(),
                description: None,
                placeholder: None,
                default_value: None,
                options: Vec::new(),
                optional: false,
                targets: vec![target],
            }],
            notes: Vec::new(),
            source: crate::lib::mcp_import_core::McpImportFormat::Url,
            raw_pi: false,
            scope_hint: None,
        }
    }

    #[test]
    fn secret_paths_fill_assumed_values_like_the_source() {
        let server = server_with_field(
            ConfigValue::object(vec![("url", ConfigValue::String("https://example.com/mcp".into()))]),
            "password",
            "token",
            McpImportTarget {
                path: McpImportPath::Headers("Authorization".into()),
                parts: vec![
                    TargetPart::Text("Bearer ".into()),
                    TargetPart::Field("token".into()),
                ],
                encoding: None,
            },
        );
        let paths = mcp_add_secret_paths(
            &server,
            &[( "token".into(), McpImportFieldValue::Text("abc".into())) ],
            &[],
            &unavailable,
        );
        assert_eq!(paths, vec!["headers.Authorization".to_string()]);
        // A variable still being named is a variable all the same: no literal secret in the file.
        let paths = mcp_add_secret_paths(
            &server,
            &[( "token".into(), McpImportFieldValue::Reference("GH_TOKEN".into())) ],
            &[],
            &unavailable,
        );
        assert!(paths.is_empty(), "references leave no literal secret: {paths:?}");
        // A malformed variable falls back to `VALUE`, which is still a reference, not a secret.
        let paths = mcp_add_secret_paths(
            &server,
            &[( "token".into(), McpImportFieldValue::Reference("bad name".into())) ],
            &[],
            &unavailable,
        );
        assert!(paths.is_empty());
    }

    #[test]
    fn preview_masks_only_typed_password_forms() {
        let server = server_with_field(
            ConfigValue::object(vec![("url", ConfigValue::String("https://example.com/?q=%s".replace("%s", "sec%24ret")))]),
            "password",
            "token",
            McpImportTarget {
                path: McpImportPath::Url,
                parts: vec![TargetPart::Field("token".into())],
                encoding: None,
            },
        );
        let values = vec![("token".to_string(), McpImportFieldValue::Text("sec$ret".into()))];
        let fill = McpImportFillResult::Ok {
            config: ConfigValue::object(vec![(
                "url",
                ConfigValue::String("https://example.com/?q=sec%24ret".into()),
            )]),
            secret_paths: vec!["url".into()],
        };
        let preview = mcp_add_preview(&server, &values, Some(&fill));
        assert_eq!(preview.source, "url");
        assert_eq!(preview.transport, "http");
        assert_eq!(preview.target, "https://example.com/?q=•••");
        assert!(preview.masked);
        assert!(preview.enabled);
        assert!(!preview.unfilled);
        assert_eq!(preview.header_names, Vec::<String>::new());

        // Without a fill, the preview shows the server's config as parsed and marks fields unanswered.
        let preview = mcp_add_preview(&server, &[], None);
        assert!(preview.unfilled);
        assert!(!preview.masked);
        assert_eq!(preview.target, "https://example.com/?q=sec%24ret");
    }

    #[test]
    fn preview_lists_command_fields_env_names_and_exposure() {
        let server = McpImportServer {
            name: "local".into(),
            original_name: None,
            config: ConfigValue::object(vec![
                ("command", ConfigValue::String("npx".into())),
                (
                    "args",
                    ConfigValue::Array(vec![
                        ConfigValue::String("-y".into()),
                        ConfigValue::String("pkg name".into()),
                    ]),
                ),
                (
                    "env",
                    ConfigValue::object(vec![
                        ("RUN", ConfigValue::String("!op read".into())),
                        ("API_KEY", ConfigValue::String("${API_KEY}".into())),
                    ]),
                ),
                ("cwd", ConfigValue::String("/tmp/work".into())),
                ("exposure", ConfigValue::String("tools".into())),
                ("enabled", ConfigValue::Bool(false)),
            ]),
            fields: Vec::new(),
            notes: Vec::new(),
            source: crate::lib::mcp_import_core::McpImportFormat::CommandLine,
            raw_pi: false,
            scope_hint: None,
        };
        let preview = mcp_add_preview(&server, &[], None);
        assert_eq!(preview.source, "command-line");
        assert_eq!(preview.transport, "stdio");
        assert_eq!(preview.target, "npx -y \"pkg name\"");
        assert_eq!(preview.cwd.as_deref(), Some("/tmp/work"));
        assert!(!preview.enabled);
        assert_eq!(preview.exposure.as_deref(), Some("tools"));
        assert_eq!(preview.env_names, vec!["RUN".to_string(), "API_KEY".to_string()]);
        assert_eq!(
            preview.command_fields,
            vec![("env".to_string(), Some("RUN".to_string()))]
        );
        assert_eq!(
            preview.variable_references,
            vec![(
                "env".to_string(),
                Some("API_KEY".to_string()),
                vec!["API_KEY".to_string()]
            )]
        );
        assert!(!preview.unfilled);
        assert!(!preview.masked);
    }
}

/// `mcpAddOffersRawPi`: whether reading the paste as pi syntax gives a
/// server the plain reading does not mark raw, so the panel offers the
/// "this is a pi config" toggle. `parse` is `parseMcpImport`.
pub fn mcp_add_offers_raw_pi(
    text: &str,
    parse: impl Fn(&str, bool) -> Option<Vec<bool>>,
) -> bool {
    let Some(raw) = parse(text, true) else {
        return false;
    };
    let plain = parse(text, false);
    raw.iter().enumerate().any(|(index, raw_pi)| {
        *raw_pi && !plain.as_ref().and_then(|servers| servers.get(index)).copied().unwrap_or(false)
    })
}

#[cfg(test)]
mod mcp_add_helpers_depth2_tests {
    use super::*;

    #[test]
    fn offers_raw_pi_only_when_it_changes_a_server() {
        assert!(mcp_add_offers_raw_pi("x", |_, raw| Some(vec![raw])));
        assert!(!mcp_add_offers_raw_pi("x", |_, _| Some(vec![true])));
        assert!(!mcp_add_offers_raw_pi("x", |_, raw| if raw { None } else { Some(vec![]) }));
    }
}

