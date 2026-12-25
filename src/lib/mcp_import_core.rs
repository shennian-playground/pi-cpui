//! Translated from pi-web `lib/mcp-import-core.ts`: shared parts of the paste importer
//! (`lib/mcp-import.ts`).
//!
//! The result types, how a value written for another client becomes a pi value, the draft every
//! format fills in, server names, and a port of the SDK's validator. Pure, so it runs in the
//! browser preview and in the server's re-parse alike.
//!
//! `class Encoder` and `finishDraft()` are translated below: a draft's segments become a pi config,
//! the fields the user must still fill in, and notes. The source's `JSON.parse` (for the JSON
//! arguments `maskArgs()` reads) is a callback, as everywhere in this crate.
//! TODO(untranslated): the source's regular expressions (`VALUE_TOKEN`, `PLACEHOLDER_TOKEN`,
//! `WHOLE_PLACEHOLDER`, `PLACEHOLDER_PATH`, the affix patterns) — the crate has no regex engine,
//! so each is a scanner below, with the pattern it replaces in a comment.
//! TODO(untranslated): `new URL()`/`url.toString()`/`btoa()` — `parse_url()` and `url_to_string()`
//! are hand-rolled and do not normalize a URL the way the WHATWG parser does.

use crate::lib::mcp_config_values::ConfigValue;

pub const MODULE: &str = "lib/mcp-import-core.ts";

/// Where a pasted server came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum McpImportFormat {
    Url,
    CommandLine,
    PiMcpAdd,
    ClaudeMcpAdd,
    ClaudeMcpAddJson,
    CodexMcpAdd,
    GeminiMcpAdd,
    VsCodeAddMcp,
    McpServersJson,
    VsCodeJson,
    ZedJson,
    OpencodeJson,
    ServerObject,
    ServerMap,
    RegistryServerJson,
    CursorInstallLink,
    VsCodeInstallLink,
    VisualStudioInstallLink,
    CopilotAppInstallLink,
}

impl McpImportFormat {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Url => "url",
            Self::CommandLine => "command-line",
            Self::PiMcpAdd => "pi-mcp-add",
            Self::ClaudeMcpAdd => "claude-mcp-add",
            Self::ClaudeMcpAddJson => "claude-mcp-add-json",
            Self::CodexMcpAdd => "codex-mcp-add",
            Self::GeminiMcpAdd => "gemini-mcp-add",
            Self::VsCodeAddMcp => "vscode-add-mcp",
            Self::McpServersJson => "mcp-servers-json",
            Self::VsCodeJson => "vscode-json",
            Self::ZedJson => "zed-json",
            Self::OpencodeJson => "opencode-json",
            Self::ServerObject => "server-object",
            Self::ServerMap => "server-map",
            Self::RegistryServerJson => "registry-server-json",
            Self::CursorInstallLink => "cursor-install-link",
            Self::VsCodeInstallLink => "vscode-install-link",
            Self::VisualStudioInstallLink => "visual-studio-install-link",
            Self::CopilotAppInstallLink => "copilot-app-install-link",
        }
    }
}

/// Every note the importer writes, with how much it matters. Notes carry a code and parameters,
/// never a sentence; the panel renders them through i18n.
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

/// `Object.keys(MCP_IMPORT_NOTE_SEVERITY)`, in its order.
pub fn mcp_import_note_codes() -> Vec<&'static str> {
    MCP_IMPORT_NOTE_SEVERITY
        .iter()
        .map(|(code, _)| *code)
        .collect()
}

pub fn note_severity(code: &str) -> Option<&'static str> {
    MCP_IMPORT_NOTE_SEVERITY
        .iter()
        .find(|(known, _)| *known == code)
        .map(|(_, severity)| *severity)
}

/// `McpImportNote`: a code and its parameters, never a sentence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpImportNote {
    pub code: String,
    pub params: Vec<(String, String)>,
}

impl McpImportNote {
    pub fn new(code: &str) -> Self {
        Self {
            code: code.to_string(),
            params: Vec::new(),
        }
    }

    pub fn with(mut self, key: &str, value: &str) -> Self {
        self.params.push((key.to_string(), value.to_string()));
        self
    }
}

/// `McpImportPath`: a config value a field fills in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum McpImportPath {
    Command,
    Args(usize),
    Cwd,
    Url,
    Env(String),
    Headers(String),
    /// `oauth.clientId`, `oauth.clientSecret`, `oauth.clientName`, `oauth.callbackUrl`,
    /// `oauth.scope`, `oauth.authServerMetadataUrl`.
    Oauth(&'static str),
}

/// One config value built from fixed text and fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpImportTarget {
    pub path: McpImportPath,
    /// Strings are final (already escaped where pi resolves the value); `Field` is a field's
    /// value.
    pub parts: Vec<TargetPart>,
    /// Encode field values with `encodeURIComponent` (a placeholder inside a URL's query or
    /// path): `Some("uri-component")`.
    pub encoding: Option<&'static str>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TargetPart {
    Text(String),
    Field(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum McpImportFieldReason {
    Placeholder,
    PlaceholderPath,
    Empty,
    Input,
    Variable,
    Home,
    WorkspaceBasename,
    UnsupportedVariable,
    ClientSecret,
    RegistryHeader,
    RegistryVariable,
}

impl McpImportFieldReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Placeholder => "placeholder",
            Self::PlaceholderPath => "placeholder-path",
            Self::Empty => "empty",
            Self::Input => "input",
            Self::Variable => "variable",
            Self::Home => "home",
            Self::WorkspaceBasename => "workspace-basename",
            Self::UnsupportedVariable => "unsupported-variable",
            Self::ClientSecret => "client-secret",
            Self::RegistryHeader => "registry-header",
            Self::RegistryVariable => "registry-variable",
        }
    }
}

/// `SHARED_REASONS`: the reasons two fields of one id can share.
pub const SHARED_REASONS: [McpImportFieldReason; 5] = [
    McpImportFieldReason::Variable,
    McpImportFieldReason::Home,
    McpImportFieldReason::WorkspaceBasename,
    McpImportFieldReason::UnsupportedVariable,
    McpImportFieldReason::Input,
];

/// A value the paste did not supply and the user has to type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpImportField {
    /// Unique within the server; `fillMcpImportFields` takes values keyed by it.
    pub id: String,
    /// `password`, `text` or `select`.
    pub kind: &'static str,
    pub reason: McpImportFieldReason,
    /// What the value is called where it comes from: an env or header name, a variable, an input
    /// id.
    pub label: String,
    /// Text the source itself gives (a VS Code input or a registry header description), shown as
    /// is.
    pub description: Option<String>,
    /// The placeholder text found in the paste (`YOUR_GITHUB_PAT`, `${input:token}`).
    pub placeholder: Option<String>,
    pub default_value: Option<String>,
    pub options: Vec<String>,
    /// Left blank, the value it belongs to is removed (an `Authorization` header: pi then signs in
    /// with OAuth).
    pub optional: bool,
    pub targets: Vec<McpImportTarget>,
}

/// `McpImportServer`: one server a paste produced.
#[derive(Clone, Debug, PartialEq)]
pub struct McpImportServer {
    /// Sanitized to `[A-Za-z0-9_-]` and unique within the paste.
    pub name: String,
    /// The name as the source spelled it, when sanitizing changed it.
    pub original_name: Option<String>,
    /// A fresh pi config built from known keys only; fields still hold their placeholder text.
    pub config: ConfigValue,
    pub fields: Vec<McpImportField>,
    pub notes: Vec<McpImportNote>,
    pub source: McpImportFormat,
    /// True when values were taken as pi syntax (`pi mcp add`, or the "this is a pi config"
    /// toggle).
    pub raw_pi: bool,
    /// The scope the source asked for (`pi mcp add -l`, `--scope user|project`); the panel
    /// decides.
    pub scope_hint: Option<&'static str>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum McpImportResult {
    Ok {
        servers: Vec<McpImportServer>,
        notes: Vec<McpImportNote>,
    },
    Err {
        notes: Vec<McpImportNote>,
    },
}

/// `McpImportOptions`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct McpImportOptions {
    /// Treat JSON values as pi syntax: keep `${VAR}`, `$$` and `!command` as written.
    pub raw_pi: bool,
    /// Names already in use, so derived names avoid them.
    pub taken_names: Vec<String>,
}

/// Which references a source client replaces in its values.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ValueGrammar {
    /// `${NAME}`, `${NAME:-x}`, `${env:NAME}`, `${input:id}`, `${userHome}`,
    /// `${workspaceFolder}`…
    pub dollar_brace: bool,
    /// `$NAME` (Gemini).
    pub bare_dollar: bool,
    /// `%NAME%` (Gemini on Windows), read only in values pi resolves.
    pub percent: bool,
    /// `{env:NAME}` and `{file:path}` (opencode).
    pub brace_env: bool,
}

pub const LITERAL_GRAMMAR: ValueGrammar = ValueGrammar {
    dollar_brace: false,
    bare_dollar: false,
    percent: false,
    brace_env: false,
};
pub const UNION_GRAMMAR: ValueGrammar = ValueGrammar {
    dollar_brace: true,
    bare_dollar: false,
    percent: true,
    brace_env: true,
};
pub const GEMINI_GRAMMAR: ValueGrammar = ValueGrammar {
    dollar_brace: true,
    bare_dollar: true,
    percent: true,
    brace_env: true,
};
pub const OPENCODE_GRAMMAR: ValueGrammar = ValueGrammar {
    dollar_brace: false,
    bare_dollar: false,
    percent: false,
    brace_env: true,
};

/// A piece of a value as the source meant it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Segment {
    Text {
        text: String,
    },
    /// Already pi syntax, kept as written.
    Pi {
        text: String,
    },
    Env {
        name: String,
        from: String,
        fallback: Option<String>,
        shell: bool,
    },
    Input {
        id: String,
        from: String,
    },
    Home {
        from: String,
    },
    Workspace {
        from: String,
    },
    WorkspaceBasename {
        from: String,
    },
    Unsupported {
        from: String,
    },
    /// A value the source asks the user for: `--client-secret`, a registry header or URL
    /// variable.
    Prompt {
        id: String,
        reason: McpImportFieldReason,
        label: String,
        from: String,
        secret: bool,
        description: Option<String>,
        default_value: Option<String>,
        optional: bool,
        options: Vec<String>,
    },
}

impl Segment {
    /// `"text" in segment ? segment.text : segment.from`: what the source wrote.
    pub fn from(&self) -> &str {
        match self {
            Self::Text { text } | Self::Pi { text } => text,
            Self::Env { from, .. }
            | Self::Input { from, .. }
            | Self::Home { from }
            | Self::Workspace { from }
            | Self::WorkspaceBasename { from }
            | Self::Unsupported { from }
            | Self::Prompt { from, .. } => from,
        }
    }

    pub fn text(&self, text: &str) -> Self {
        Self::Text {
            text: text.to_string(),
        }
    }
}

/// `^[A-Za-z_][A-Za-z0-9_]*$`.
pub fn is_env_name(value: &str) -> bool {
    let mut chars = value.chars();
    match chars.next() {
        Some(first) if first.is_ascii_alphabetic() || first == '_' => {}
        _ => return false,
    }
    chars.all(|character| character.is_ascii_alphanumeric() || character == '_')
}

// ---------------------------------------------------------------------------
// Values
// ---------------------------------------------------------------------------

/// One token of `VALUE_TOKEN`
/// (`\$\{([^{}]*)\}|\$([A-Za-z_][A-Za-z0-9_]*)|%([A-Za-z_][A-Za-z0-9_]*)%|\{(env|file):([^{}]*)\}`),
/// at its offset.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ValueToken {
    /// `${body}`
    Brace {
        start: usize,
        end: usize,
        body: String,
    },
    /// `$NAME`
    Bare {
        start: usize,
        end: usize,
        name: String,
    },
    /// `%NAME%`
    Percent {
        start: usize,
        end: usize,
        name: String,
    },
    /// `{env:arg}` or `{file:arg}`
    BraceKind {
        start: usize,
        end: usize,
        kind: String,
        arg: String,
    },
}

impl ValueToken {
    pub fn start(&self) -> usize {
        match self {
            Self::Brace { start, .. }
            | Self::Bare { start, .. }
            | Self::Percent { start, .. }
            | Self::BraceKind { start, .. } => *start,
        }
    }

    pub fn end(&self) -> usize {
        match self {
            Self::Brace { end, .. }
            | Self::Bare { end, .. }
            | Self::Percent { end, .. }
            | Self::BraceKind { end, .. } => *end,
        }
    }
}

/// The tokens of `value`, left to right, each the first alternative that matches at its offset.
pub fn value_tokens(value: &str) -> Vec<ValueToken> {
    let chars: Vec<char> = value.chars().collect();
    let mut tokens = Vec::new();
    let mut index = 0;
    while index < chars.len() {
        match chars[index] {
            '$' => match chars.get(index + 1) {
                Some('{') => {
                    if let Some(close) = find_char(&chars, index + 2, '}') {
                        let body: String = chars[index + 2..close].iter().collect();
                        if !body.contains('{') {
                            tokens.push(ValueToken::Brace {
                                start: index,
                                end: close + 1,
                                body,
                            });
                            index = close + 1;
                            continue;
                        }
                    }
                    index += 1;
                }
                Some(character) if is_env_name(&character.to_string()) => {
                    let mut end = index + 1;
                    while chars.get(end).copied().is_some_and(|character| {
                        character.is_ascii_alphanumeric() || character == '_'
                    }) {
                        end += 1;
                    }
                    tokens.push(ValueToken::Bare {
                        start: index,
                        end,
                        name: chars[index + 1..end].iter().collect(),
                    });
                    index = end;
                }
                _ => index += 1,
            },
            '%' => {
                let mut end = index + 1;
                if !chars
                    .get(end)
                    .is_some_and(|character| character.is_ascii_alphabetic() || *character == '_')
                {
                    index += 1;
                    continue;
                }
                end += 1;
                while chars
                    .get(end)
                    .copied()
                    .is_some_and(|character| character.is_ascii_alphanumeric() || character == '_')
                {
                    end += 1;
                }
                if chars.get(end) == Some(&'%') {
                    tokens.push(ValueToken::Percent {
                        start: index,
                        end: end + 1,
                        name: chars[index + 1..end].iter().collect(),
                    });
                    index = end + 1;
                } else {
                    index += 1;
                }
            }
            '{' => {
                let rest: String = chars[index + 1..].iter().take(5).collect();
                let kind = if rest.starts_with("env:") {
                    Some("env")
                } else if rest.starts_with("file:") {
                    Some("file")
                } else {
                    None
                };
                match kind {
                    Some(kind) => {
                        let arg_start = index + 1 + kind.len() + 1;
                        match find_char(&chars, arg_start, '}') {
                            Some(close) if !chars[arg_start..close].contains(&'{') => {
                                tokens.push(ValueToken::BraceKind {
                                    start: index,
                                    end: close + 1,
                                    kind: kind.to_string(),
                                    arg: chars[arg_start..close].iter().collect(),
                                });
                                index = close + 1;
                            }
                            _ => index += 1,
                        }
                    }
                    None => index += 1,
                }
            }
            _ => index += 1,
        }
    }
    tokens
}

fn find_char(chars: &[char], from: usize, target: char) -> Option<usize> {
    (from..chars.len()).find(|index| chars[*index] == target)
}

fn push_text(segments: &mut Vec<Segment>, text: &str) {
    if text.is_empty() {
        return;
    }
    match segments.last_mut() {
        Some(Segment::Text { text: last }) => last.push_str(text),
        _ => segments.push(Segment::Text {
            text: text.to_string(),
        }),
    }
}

/// `dollarBraceSegment()`: `${…}` as the source meant it, or the text to keep as written.
pub fn dollar_brace_segment(body: &str, from: &str) -> DollarBrace {
    if let Some(name) = body.strip_prefix("env:").filter(|name| is_env_name(name)) {
        return DollarBrace::Segment(Segment::Env {
            name: name.to_string(),
            from: from.to_string(),
            fallback: None,
            shell: false,
        });
    }
    if let Some(id) = body.strip_prefix("input:").filter(|id| !id.is_empty()) {
        return DollarBrace::Segment(Segment::Input {
            id: id.to_string(),
            from: from.to_string(),
        });
    }
    match body {
        "userHome" => {
            return DollarBrace::Segment(Segment::Home {
                from: from.to_string(),
            })
        }
        "workspaceFolder" | "workspaceRoot" | "CLAUDE_PROJECT_DIR" => {
            return DollarBrace::Segment(Segment::Workspace {
                from: from.to_string(),
            })
        }
        "workspaceFolderBasename" => {
            return DollarBrace::Segment(Segment::WorkspaceBasename {
                from: from.to_string(),
            })
        }
        "pathSeparator" | "/" => return DollarBrace::Text("/".to_string()),
        "CLAUDE_PLUGIN_ROOT" | "CLAUDE_PLUGIN_DATA" => {
            return DollarBrace::Segment(Segment::Unsupported {
                from: from.to_string(),
            })
        }
        _ => {}
    }
    if is_env_name(body) {
        return DollarBrace::Segment(Segment::Env {
            name: body.to_string(),
            from: from.to_string(),
            fallback: None,
            shell: false,
        });
    }
    // `^([A-Za-z_][A-Za-z0-9_]*):?-([\s\S]*)$`
    if let Some(fallback) = split_env_fallback(body) {
        return DollarBrace::Segment(Segment::Env {
            name: fallback.0,
            from: from.to_string(),
            fallback: Some(fallback.1),
            shell: false,
        });
    }
    // `${command:…}`, `${config:…}` and the like are VS Code variables pi has no equivalent for.
    let prefix_end = body.find(':');
    if prefix_end.is_some_and(|end| {
        end > 0
            && body[..end]
                .chars()
                .all(|character| character.is_ascii_alphabetic())
    }) {
        return DollarBrace::Segment(Segment::Unsupported {
            from: from.to_string(),
        });
    }
    DollarBrace::Text(from.to_string())
}

/// What `${…}` became: a segment, or text kept as written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DollarBrace {
    Segment(Segment),
    Text(String),
}

/// `^([A-Za-z_][A-Za-z0-9_]*):?-([\s\S]*)$`: the name and the fallback after `:-` (or `-`).
fn split_env_fallback(body: &str) -> Option<(String, String)> {
    let dash = body.find('-')?;
    let head = &body[..dash];
    let head = head.strip_suffix(':').unwrap_or(head);
    if !is_env_name(head) {
        return None;
    }
    Some((head.to_string(), body[dash + 1..].to_string()))
}

/// Splits a source value into literal text and the references the source would replace.
pub fn parse_value(value: &str, grammar: ValueGrammar, resolved: bool) -> Vec<Segment> {
    let mut segments: Vec<Segment> = Vec::new();
    let chars: Vec<char> = value.chars().collect();
    let mut last = 0;
    for token in value_tokens(value) {
        let (start, end) = (token.start(), token.end());
        let from: String = chars[start..end].iter().collect();
        let segment: Option<DollarBrace> = match &token {
            ValueToken::Brace { body, .. } if grammar.dollar_brace => {
                Some(dollar_brace_segment(body, &from))
            }
            ValueToken::Bare { name, .. } if grammar.bare_dollar => {
                Some(DollarBrace::Segment(Segment::Env {
                    name: name.clone(),
                    from: from.clone(),
                    fallback: None,
                    shell: false,
                }))
            }
            ValueToken::Percent { name, .. } if grammar.percent && resolved => {
                Some(DollarBrace::Segment(Segment::Env {
                    name: name.clone(),
                    from: from.clone(),
                    fallback: None,
                    shell: false,
                }))
            }
            ValueToken::BraceKind { kind, arg, .. } if grammar.brace_env => {
                if kind == "env" && is_env_name(arg) {
                    Some(DollarBrace::Segment(Segment::Env {
                        name: arg.clone(),
                        from: from.clone(),
                        fallback: None,
                        shell: false,
                    }))
                } else {
                    Some(DollarBrace::Segment(Segment::Unsupported {
                        from: from.clone(),
                    }))
                }
            }
            // Not a reference in this grammar: the source keeps the token as written.
            ValueToken::Brace { .. } | ValueToken::Bare { .. } => {
                Some(DollarBrace::Text(from.clone()))
            }
            ValueToken::Percent { .. } | ValueToken::BraceKind { .. } => {
                // Not a reference in this grammar; a `$NAME` inside it may still be one.
                let kept: String = chars[last..start + 1].iter().collect();
                push_text(&mut segments, &kept);
                last = start + 1;
                continue;
            }
        };
        let before: String = chars[last..start].iter().collect();
        push_text(&mut segments, &before);
        if let Some(segment) = segment {
            match segment {
                DollarBrace::Segment(segment) => segments.push(segment),
                DollarBrace::Text(text) => push_text(&mut segments, &text),
            }
        }
        last = end;
    }
    let rest: String = chars[last.min(chars.len())..].iter().collect();
    push_text(&mut segments, &rest);
    segments
}

/// Literal text as pi stores it in a value it resolves: `$` doubled, a leading `!` escaped as
/// `$!`. `at_start: false` for text that follows other parts of the value (a field after a
/// prefix), where a `!` is no command. The one rule every encoder of the importer goes through.
pub fn escape_config_value(value: &str, at_start: bool) -> String {
    let doubled = value.replace('$', "$$");
    if at_start && doubled.starts_with('!') {
        format!("${doubled}")
    } else {
        doubled
    }
}

/// Whether pi runs this resolved value as a shell command (SDK `isCommandConfigValue`).
pub fn is_command_config_value(value: &str) -> bool {
    value.starts_with('!')
}

/// The environment variables a resolved value reads, as the SDK's
/// `getConfigValueEnvVarNames` finds them: `${NAME}` and `$NAME`, skipping the `$$` and `$!`
/// escapes. A `!command` reads none it declares.
pub fn config_value_env_var_names(value: &str) -> Vec<String> {
    if is_command_config_value(value) {
        return Vec::new();
    }
    let chars: Vec<char> = value.chars().collect();
    let mut names: Vec<String> = Vec::new();
    let mut index = 0;
    while index < chars.len() {
        if chars[index] != '$' {
            index += 1;
            continue;
        }
        match chars.get(index + 1) {
            Some('$') | Some('!') => {
                index += 2;
                continue;
            }
            Some('{') => {
                let Some(close) = find_char(&chars, index + 2, '}') else {
                    index += 1;
                    continue;
                };
                let name: String = chars[index + 2..close].iter().collect();
                if is_env_name(&name) && !names.contains(&name) {
                    names.push(name);
                }
                index = close + 1;
                continue;
            }
            _ => {
                let mut end = index + 1;
                if !chars
                    .get(end)
                    .is_some_and(|character| character.is_ascii_alphabetic() || *character == '_')
                {
                    index += 1;
                    continue;
                }
                end += 1;
                while chars
                    .get(end)
                    .copied()
                    .is_some_and(|character| character.is_ascii_alphanumeric() || character == '_')
                {
                    end += 1;
                }
                let name: String = chars[index + 1..end].iter().collect();
                if !names.contains(&name) {
                    names.push(name);
                }
                index = end;
            }
        }
    }
    names
}

/// A trailing `$` pi reads as a literal dollar sign, sealed so text appended after it cannot
/// start a reference.
pub fn seal_pi_text(text: &str) -> String {
    let run = text
        .chars()
        .rev()
        .take_while(|character| *character == '$')
        .count();
    if run % 2 == 1 {
        format!("{text}$")
    } else {
        text.to_string()
    }
}

// ---------------------------------------------------------------------------
// Placeholders
// ---------------------------------------------------------------------------

/// `^(?:\.\.\.|…|\*{3,}|x{3,}|TODO|FIXME|changeme|change[-_]me|replace[-_]?me|placeholder|redacted|\[[^\]]+\])$`,
/// case-insensitively.
pub fn is_whole_placeholder(text: &str) -> bool {
    let trimmed = text.trim();
    let lower = trimmed.to_ascii_lowercase();
    if matches!(trimmed, "..." | "…") {
        return true;
    }
    if trimmed.chars().count() >= 3
        && (trimmed.chars().all(|character| character == '*')
            || trimmed
                .chars()
                .all(|character| character.eq_ignore_ascii_case(&'x')))
    {
        return true;
    }
    if matches!(
        lower.as_str(),
        "todo"
            | "fixme"
            | "changeme"
            | "change-me"
            | "change_me"
            | "replaceme"
            | "replace-me"
            | "replace_me"
            | "placeholder"
            | "redacted"
    ) {
        return true;
    }
    if let Some(inner) = trimmed
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
    {
        return !inner.contains(']');
    }
    false
}

/// `^(Bearer|Basic|Token|Bot|ApiKey|Api-Key)\s+(.+)$`, case-insensitively: the scheme and what
/// follows it.
pub fn auth_scheme_value(text: &str) -> Option<(String, String)> {
    for scheme in ["bearer", "basic", "token", "bot", "apikey", "api-key"] {
        let lower = text.to_ascii_lowercase();
        if let Some(rest) = lower.strip_prefix(scheme) {
            let rest_start = text.len() - rest.len();
            let rest = &text[rest_start..];
            let trimmed = rest.trim_start_matches(char::is_whitespace);
            if trimmed.len() < rest.len() && !trimmed.is_empty() {
                return Some((text[..rest_start].to_string(), trimmed.to_string()));
            }
        }
    }
    None
}

/// A word boundary before `index` (`\b`): the previous character is not a word character.
fn word_boundary_before(chars: &[char], index: usize) -> bool {
    match index.checked_sub(1).map(|previous| chars[previous]) {
        Some(character) => !(character.is_ascii_alphanumeric() || character == '_'),
        None => true,
    }
}

/// `\b` at `index`: nothing word-like there.
fn word_boundary_after(chars: &[char], index: usize) -> bool {
    match chars.get(index) {
        Some(character) => !(character.is_ascii_alphanumeric() || *character == '_'),
        None => true,
    }
}

/// One placeholder token of `PLACEHOLDER_TOKEN` at `index`, with its end.
fn placeholder_token_at(chars: &[char], index: usize) -> Option<usize> {
    let at = |offset: usize| chars.get(index + offset).copied();
    // `<[A-Za-z][^<>\n]{0,80}>`
    if at(0) == Some('<') && at(1).is_some_and(|character| character.is_ascii_alphabetic()) {
        let mut offset = 2;
        while offset <= 81 {
            match at(offset) {
                Some('>') => return Some(index + offset + 1),
                Some('<') | Some('\n') | None => break,
                _ => offset += 1,
            }
        }
    }
    // `\{\{\s*[A-Za-z_][\w.-]*\s*\}\}`
    if at(0) == Some('{') && at(1) == Some('{') {
        let mut offset = 2;
        while at(offset).is_some_and(|character| character.is_whitespace()) {
            offset += 1;
        }
        if at(offset).is_some_and(|character| character.is_ascii_alphabetic() || character == '_') {
            let mut end = offset + 1;
            while at(end).is_some_and(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '_' | '.' | '-')
            }) {
                end += 1;
            }
            while at(end).is_some_and(|character| character.is_whitespace()) {
                end += 1;
            }
            if at(end) == Some('}') && at(end + 1) == Some('}') {
                return Some(index + end + 2);
            }
        }
    }
    if word_boundary_before(chars, index) {
        // `\b[Yy][Oo][Uu][Rr][_-][A-Za-z0-9_.-]*[A-Za-z0-9]`
        if at(0).is_some_and(|character| character.eq_ignore_ascii_case(&'y'))
            && at(1).is_some_and(|character| character.eq_ignore_ascii_case(&'o'))
            && at(2).is_some_and(|character| character.eq_ignore_ascii_case(&'u'))
            && at(3).is_some_and(|character| character.eq_ignore_ascii_case(&'r'))
            && matches!(at(4), Some('-') | Some('_'))
        {
            let mut end = 5;
            while at(end).is_some_and(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '_' | '.' | '-')
            }) {
                end += 1;
            }
            if end > 5 && at(end - 1).is_some_and(|character| character.is_ascii_alphanumeric()) {
                return Some(index + end);
            }
        }
        // `\b[A-Za-z0-9_-]{0,80}[A-Za-z0-9][_-](?:HERE|[Hh]ere)\b`
        for length in (0..=82).rev() {
            if index + length + 6 > chars.len() {
                continue;
            }
            let prefix_ok = chars[index..index + length].iter().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '_' | '-')
            });
            if !prefix_ok {
                continue;
            }
            let word = at(length).filter(|character| character.is_ascii_alphanumeric());
            let separator = at(length + 1);
            if word.is_none() || !matches!(separator, Some('_') | Some('-')) {
                continue;
            }
            let here: String = chars[index + length + 2..index + length + 6]
                .iter()
                .collect::<String>();
            if here.eq_ignore_ascii_case("here") && word_boundary_after(chars, index + length + 6) {
                return Some(index + length + 6);
            }
        }
        // `\b(?:REPLACE[_-]?ME|CHANGE[_-]?ME|PLACEHOLDER)\b`
        for word in ["replace", "change", "placeholder"] {
            let length = word.len();
            let candidate: String = chars[index..(index + length).min(chars.len())]
                .iter()
                .collect::<String>()
                .to_ascii_lowercase();
            if candidate != word {
                continue;
            }
            let mut end = index + length;
            if word != "placeholder" {
                if matches!(chars.get(end), Some('_') | Some('-')) {
                    end += 1;
                }
                let me: String = chars[end..(end + 2).min(chars.len())].iter().collect();
                if !me.eq_ignore_ascii_case("me") {
                    continue;
                }
                end += 2;
            }
            if end == chars.len() || !(chars[end].is_ascii_alphanumeric() || chars[end] == '_') {
                return Some(end);
            }
        }
        // `\bMY_[A-Z0-9_]*(?:KEY|TOKEN|SECRET|PASSWORD|PAT)\b`
        let my: String = chars[index..(index + 3).min(chars.len())].iter().collect();
        if my == "MY_" {
            let mut end = index + 3;
            while chars.get(end).is_some_and(|character| {
                character.is_ascii_uppercase() || character.is_ascii_digit() || *character == '_'
            }) {
                end += 1;
            }
            let upper: String = chars[index..end]
                .iter()
                .collect::<String>()
                .to_ascii_uppercase();
            if ["KEY", "TOKEN", "SECRET", "PASSWORD", "PAT"]
                .iter()
                .any(|suffix| upper.ends_with(suffix))
            {
                return Some(end);
            }
        }
        // `\b(?:sk|pk|ghp|gho|github_pat|glpat|xoxb|xoxp)[_-][xX*]{4,}\b`
        for prefix in [
            "sk",
            "pk",
            "ghp",
            "gho",
            "github_pat",
            "glpat",
            "xoxb",
            "xoxp",
        ] {
            let candidate: String = chars[index..(index + prefix.len()).min(chars.len())]
                .iter()
                .collect();
            if candidate != prefix {
                continue;
            }
            let mut end = index + prefix.len();
            if !matches!(chars.get(end), Some('_') | Some('-')) {
                continue;
            }
            end += 1;
            let run_start = end;
            while chars
                .get(end)
                .is_some_and(|character| character.eq_ignore_ascii_case(&'x') || *character == '*')
            {
                end += 1;
            }
            if end - run_start >= 4 {
                return Some(end);
            }
        }
        // `\b[xX]{6,}\b`
        let mut end = index;
        while chars
            .get(end)
            .is_some_and(|character| character.eq_ignore_ascii_case(&'x'))
        {
            end += 1;
        }
        if end - index >= 6 {
            return Some(end);
        }
    }
    None
}

/// Spans of placeholder text inside a literal: `YOUR_TOKEN`, `<api-key>`, `{{KEY}}`,
/// `api_key_here`…
pub fn placeholder_spans(text: &str) -> Vec<(usize, usize)> {
    let trimmed = text.trim();
    let chars: Vec<char> = text.chars().collect();
    if is_whole_placeholder(trimmed) {
        let start = text.find(trimmed).unwrap_or(0);
        let start = text[..start].chars().count();
        return vec![(start, start + trimmed.chars().count())];
    }
    if let Some((_, value)) = auth_scheme_value(trimmed) {
        if is_whole_placeholder(&value) {
            let start = text.rfind(&value).unwrap_or(0);
            let start = text[..start].chars().count();
            return vec![(start, start + value.chars().count())];
        }
    }
    let mut spans: Vec<(usize, usize)> = Vec::new();
    let mut index = 0;
    while index < chars.len() {
        match placeholder_token_at(&chars, index) {
            Some(end) => {
                // `@scope/your-thing` names a package; only an upper-case `YOUR_…` is a
                // placeholder there.
                let candidate: String = chars[index..end].iter().collect();
                let lower = candidate.to_ascii_lowercase();
                let after_scope = index > 0 && matches!(chars[index - 1], '@' | '/');
                if !(lower.starts_with("your-") || lower.starts_with("your_")) || !after_scope {
                    spans.push((index, end));
                }
                index = end;
            }
            None => index += 1,
        }
    }
    spans
}

/// Example paths from someone else's machine: `/Users/username/…`, `/path/to/…`,
/// `C:\Users\<you>\…`.
pub fn is_placeholder_path(value: &str) -> bool {
    let segments: Vec<String> = value
        .split(['/', '\\'])
        .map(|segment| segment.to_ascii_lowercase())
        .collect();
    for (index, segment) in segments.iter().enumerate() {
        let next = segments.get(index + 1);
        let matches_user = |segment: &str| {
            segment == "username"
                || segment == "yourname"
                || segment == "username"
                || segment.starts_with("your-")
                || segment.starts_with("your_")
                || segment == "user-name"
                || segment == "user_name"
                || segment == "username"
                || segment == "user"
                || (segment.starts_with('<') && segment.ends_with('>'))
        };
        match segment.as_str() {
            "path" if next.map(|next| next.as_str()) == Some("to") => return true,
            "users" | "home" if next.is_some_and(|next| matches_user(next)) => return true,
            _ => {}
        }
    }
    false
}

// ---------------------------------------------------------------------------
// Paths
// ---------------------------------------------------------------------------

/// `path.join("\u0000")`.
pub fn path_key(path: &McpImportPath) -> String {
    match path {
        McpImportPath::Command => "command".to_string(),
        McpImportPath::Args(index) => format!("args\0{index}"),
        McpImportPath::Cwd => "cwd".to_string(),
        McpImportPath::Url => "url".to_string(),
        McpImportPath::Env(name) => format!("env\0{name}"),
        McpImportPath::Headers(name) => format!("headers\0{name}"),
        McpImportPath::Oauth(field) => format!("oauth\0{field}"),
    }
}

/// `env.API_KEY`, `headers.Authorization`, `args[2]`, `oauth.clientSecret`: a technical label,
/// not prose.
pub fn path_label(path: &McpImportPath) -> String {
    match path {
        McpImportPath::Args(index) => format!("args[{index}]"),
        McpImportPath::Env(name) => format!("env.{name}"),
        McpImportPath::Headers(name) => format!("headers.{name}"),
        McpImportPath::Oauth(field) => format!("oauth.{field}"),
        McpImportPath::Command => "command".to_string(),
        McpImportPath::Cwd => "cwd".to_string(),
        McpImportPath::Url => "url".to_string(),
    }
}

/// Values the SDK resolves (`${NAME}`, `$NAME`, `!command`, `$$`, `$!`); everything else is used
/// raw.
pub fn is_resolved_path(path: &McpImportPath) -> bool {
    matches!(
        path,
        McpImportPath::Env(_) | McpImportPath::Headers(_) | McpImportPath::Oauth("clientSecret")
    )
}

/// Values in which pi expands a leading `~` to the home directory.
pub fn expands_home(path: &McpImportPath) -> bool {
    matches!(
        path,
        McpImportPath::Command | McpImportPath::Args(_) | McpImportPath::Cwd
    )
}

/// `HOME_VARIABLES`: the names pi reads as the home folder.
pub const HOME_VARIABLES: [&str; 2] = ["HOME", "USERPROFILE"];

// ---------------------------------------------------------------------------
// Draft
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DraftOAuth {
    pub client_id: Option<Vec<Segment>>,
    pub client_secret: Option<Vec<Segment>>,
    pub callback_port: Option<u16>,
    pub client_name: Option<Vec<Segment>>,
    /// pi's `oauth.clientRegistration`: `auto` (pi 1.5's default), dynamic registration, or pi's
    /// Client ID Metadata Document.
    pub client_registration: Option<&'static str>,
    pub callback_url: Option<Vec<Segment>>,
    pub scope: Option<Vec<Segment>>,
    pub auth_server_metadata_url: Option<Vec<Segment>>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VsCodeInput {
    pub id: String,
    pub kind: Option<String>,
    pub description: Option<String>,
    pub password: bool,
    pub default: Option<String>,
    pub options: Vec<String>,
}

/// One server as a format reads it. Formats fill it with source segments; `finishDraft()` encodes
/// them into a pi config, the fields the user still has to fill in, and notes.
#[derive(Clone, Debug, PartialEq)]
pub struct ServerDraft {
    pub name: Option<String>,
    pub original_name: Option<String>,
    pub scope_hint: Option<&'static str>,
    pub transport: Option<&'static str>,
    pub command: Option<Vec<Segment>>,
    pub args: Vec<Vec<Segment>>,
    pub env: Vec<(String, Vec<Segment>)>,
    pub cwd: Option<Vec<Segment>>,
    pub url: Option<Vec<Segment>>,
    pub headers: Vec<(String, Vec<Segment>)>,
    pub oauth: DraftOAuth,
    pub exposure: Option<&'static str>,
    pub tool_exposure: Option<Vec<(String, &'static str)>>,
    pub enabled: Option<bool>,
    pub timeout: Option<u64>,
    /// pi's `protocol` (pi 1.8): the MCP revision to speak.
    pub protocol: Option<&'static str>,
    /// pi's `description`, as written: pi resolves nothing in it. Read only from pi syntax, which
    /// the user writes.
    pub description: Option<String>,
    /// Input definitions of a VS Code config, by id.
    pub inputs: Option<Vec<VsCodeInput>>,
    pub source: McpImportFormat,
    pub raw_pi: bool,
    pub notes: Vec<McpImportNote>,
}

impl ServerDraft {
    pub fn new(source: McpImportFormat, raw_pi: bool) -> Self {
        Self {
            name: None,
            original_name: None,
            scope_hint: None,
            transport: None,
            command: None,
            args: Vec::new(),
            env: Vec::new(),
            cwd: None,
            url: None,
            headers: Vec::new(),
            oauth: DraftOAuth::default(),
            exposure: None,
            tool_exposure: None,
            enabled: None,
            timeout: None,
            protocol: None,
            description: None,
            inputs: None,
            source,
            raw_pi,
            notes: Vec::new(),
        }
    }

    /// Adds a note once: the code and its parameters, as `JSON.stringify([code, params])`
    /// compares them.
    pub fn note(&mut self, code: &str, params: &[(&str, String)]) {
        let key = note_key(code, params);
        if self
            .notes
            .iter()
            .any(|note| note_key(&note.code, &params_of(note)) == key)
        {
            return;
        }
        self.notes.push(McpImportNote {
            code: code.to_string(),
            params: params
                .iter()
                .map(|(name, value)| (name.to_string(), value.clone()))
                .collect(),
        });
    }

    /// `draft.note("code")`.
    pub fn note_plain(&mut self, code: &str) {
        self.note(code, &[]);
    }

    /// `sourceText(text, rawPi)`: pi syntax for a pi source, literal text otherwise.
    pub fn source_text(text: &str, raw_pi: bool) -> Vec<Segment> {
        source_text(text, raw_pi)
    }

    /// `previewText(segments)`: the value as the source wrote it.
    pub fn preview(segments: &[Segment]) -> String {
        preview_text(segments)
    }
}

fn note_key(code: &str, params: &[(&str, String)]) -> String {
    let mut key = code.to_string();
    key.push('\u{1}');
    for (name, value) in params {
        key.push_str(name);
        key.push('=');
        key.push_str(value);
        key.push('\u{1}');
    }
    key
}

fn params_of(note: &McpImportNote) -> Vec<(&str, String)> {
    note.params
        .iter()
        .map(|(name, value)| (name.as_str(), value.clone()))
        .collect()
}

/// Text as one segment: pi syntax for a pi source, literal text otherwise.
pub fn source_text(text: &str, raw_pi: bool) -> Vec<Segment> {
    if text.is_empty() {
        return Vec::new();
    }
    vec![if raw_pi {
        Segment::Pi {
            text: text.to_string(),
        }
    } else {
        Segment::Text {
            text: text.to_string(),
        }
    }]
}

/// The value as the source wrote it, for previews and context checks.
pub fn preview_text(segments: &[Segment]) -> String {
    segments.iter().map(|segment| segment.from()).collect()
}

// ---------------------------------------------------------------------------
// URLs
// ---------------------------------------------------------------------------

/// The parts of a URL this module reads (`new URL()`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedUrl {
    /// `https`, without its colon.
    pub scheme: String,
    pub username: String,
    pub password: String,
    pub hostname: String,
    /// The port as written; empty when the URL names none.
    pub port: String,
    pub pathname: String,
    pub search: String,
    pub hash: String,
}

impl ParsedUrl {
    /// `url.protocol`: `https:`.
    pub fn protocol(&self) -> String {
        format!("{}:", self.scheme)
    }
}

/// `new URL(value)`: the parts, or `None` when it does not parse.
pub fn parse_url(value: &str) -> Option<ParsedUrl> {
    let trimmed = value.trim();
    let colon = trimmed.find(':')?;
    let scheme = &trimmed[..colon];
    let mut chars = scheme.chars();
    match chars.next() {
        Some(first) if first.is_ascii_alphabetic() => {}
        _ => return None,
    }
    if !chars
        .all(|character| character.is_ascii_alphanumeric() || matches!(character, '+' | '.' | '-'))
    {
        return None;
    }
    let rest = &trimmed[colon + 1..];
    if !rest.starts_with("//") {
        return None;
    }
    let rest = &rest[2..];
    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    let rest = &rest[authority_end..];
    let (userinfo, host_port) = match authority.rfind('@') {
        Some(at) => (Some(&authority[..at]), &authority[at + 1..]),
        None => (None, authority),
    };
    let (hostname, port) = match host_port.rfind(':') {
        Some(at) if !host_port[at..].contains(']') => {
            (&host_port[..at], host_port[at + 1..].to_string())
        }
        _ => (host_port, String::new()),
    };
    if hostname.is_empty() {
        return None;
    }
    let (username, password) = match userinfo {
        Some(userinfo) => match userinfo.find(':') {
            Some(at) => (userinfo[..at].to_string(), userinfo[at + 1..].to_string()),
            None => (userinfo.to_string(), String::new()),
        },
        None => (String::new(), String::new()),
    };
    let query_end = rest.find('#').unwrap_or(rest.len());
    let before_hash = &rest[..query_end];
    let search_start = before_hash.find('?');
    let pathname = match search_start {
        Some(at) => &before_hash[..at],
        None => before_hash,
    };
    let search = match search_start {
        Some(at) => before_hash[at..].to_string(),
        None => String::new(),
    };
    let hash = &rest[query_end..];
    Some(ParsedUrl {
        scheme: scheme.to_ascii_lowercase(),
        username,
        password,
        hostname: hostname.to_ascii_lowercase(),
        port,
        pathname: if pathname.is_empty() {
            "/".to_string()
        } else {
            pathname.to_string()
        },
        search,
        hash: hash.to_string(),
    })
}

/// `url.toString()` without the userinfo, as `splitUrlUserinfo()` builds it.
pub fn url_to_string(url: &ParsedUrl) -> String {
    format!(
        "{}://{}{}{}{}{}",
        url.scheme,
        url.hostname,
        if url.port.is_empty() {
            String::new()
        } else {
            format!(":{}", url.port)
        },
        url.pathname,
        url.search,
        url.hash
    )
}

/// `btoa()`: base64 with padding.
pub fn base64(text: &str) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let bytes = text.as_bytes();
    let mut encoded = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let triple = (b0 << 16) | (b1 << 8) | b2;
        encoded.push(ALPHABET[(triple >> 18) as usize & 63] as char);
        encoded.push(ALPHABET[(triple >> 12) as usize & 63] as char);
        encoded.push(if chunk.len() > 1 {
            ALPHABET[(triple >> 6) as usize & 63] as char
        } else {
            '='
        });
        encoded.push(if chunk.len() > 2 {
            ALPHABET[triple as usize & 63] as char
        } else {
            '='
        });
    }
    encoded
}

/// pi's fetch refuses a URL with credentials in it (`https://user:pass@host`), so they move into
/// a Basic `Authorization` header. `None` for a URL without userinfo or one that does not parse.
pub fn split_url_userinfo(text: &str) -> Option<(String, String)> {
    let url = parse_url(text)?;
    if url.username.is_empty() && url.password.is_empty() {
        return None;
    }
    let username = crate::lib::safe_decode::safe_decode(&url.username);
    let password = crate::lib::safe_decode::safe_decode(&url.password);
    Some((
        url_to_string(&url),
        format!("Basic {}", base64(&format!("{username}:{password}"))),
    ))
}

/// Sets a draft's URL from literal text, moving userinfo into the Authorization header.
pub fn set_literal_url(draft: &mut ServerDraft, text: &str, has_authorization: bool) {
    let split = if has_authorization {
        None
    } else {
        split_url_userinfo(text)
    };
    let Some((url, authorization)) = split else {
        draft.url = Some(vec![Segment::Text {
            text: text.to_string(),
        }]);
        return;
    };
    draft.url = Some(vec![Segment::Text { text: url }]);
    draft.headers.push((
        "Authorization".to_string(),
        vec![Segment::Text {
            text: authorization,
        }],
    ));
    draft.note_plain("userinfo-moved-to-header");
}

// ---------------------------------------------------------------------------
// Names
// ---------------------------------------------------------------------------

/// `^[A-Za-z0-9_-]+$`.
pub fn is_valid_server_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '_' | '-'))
}

pub const MAX_NAME_LENGTH: usize = 48;

/// A name pi accepts (`[A-Za-z0-9_-]`), or `""` when nothing usable is left: NFKD, combining
/// marks dropped, anything else run into `-`, doubled `-` collapsed, ends trimmed, at most 48
/// characters.
/// The base letter `normalize("NFKD")` leaves for a Latin letter once `[\u0300-\u036f]` is
/// dropped.
///
/// TODO(untranslated): `String.prototype.normalize("NFKD")` — a Unicode decomposition table. This
/// covers the Latin-1 Supplement and the Latin Extended-A letters a server name carries; a
/// character outside it becomes a separator, as NFKD plus the ASCII filter would.
fn base_letter(character: char) -> Option<char> {
    let base = match character as u32 {
        0xC0..=0xC5 | 0xE0..=0xE5 => 'A',
        0xC6 | 0xE6 => 'A',
        0xC7 | 0xE7 => 'C',
        0xC8..=0xCB | 0xE8..=0xEB => 'E',
        0xCC..=0xCF | 0xEC..=0xEF => 'I',
        0xD0 | 0xF0 => 'D',
        0xD1 | 0xF1 => 'N',
        0xD2..=0xD6 | 0xF2..=0xF6 => 'O',
        0xD8 | 0xF8 => 'O',
        0xD9..=0xDC | 0xF9..=0xFC => 'U',
        0xDD | 0xFD | 0xFF => 'Y',
        0xDF => 'S',
        0x100..=0x105 => 'A',
        0x106..=0x10D => 'C',
        0x10E..=0x111 => 'D',
        0x112..=0x11B => 'E',
        0x11C..=0x123 => 'G',
        0x124..=0x127 => 'H',
        0x128..=0x131 => 'I',
        0x136..=0x137 => 'K',
        0x139..=0x13A => 'L',
        0x13D..=0x140 => 'L',
        0x143..=0x144 => 'N',
        0x145..=0x148 => 'N',
        0x14C..=0x151 => 'O',
        0x154..=0x159 => 'R',
        0x15A..=0x161 => 'S',
        0x162..=0x167 => 'T',
        0x168..=0x173 => 'U',
        0x174..=0x175 => 'W',
        0x176..=0x178 => 'Y',
        0x179..=0x17E => 'Z',
        _ => return None,
    };
    Some(if character.is_lowercase() {
        base.to_ascii_lowercase()
    } else {
        base
    })
}

pub fn sanitize_server_name(name: &str) -> String {
    let mut decomposed = String::with_capacity(name.len());
    for character in name.chars() {
        // The combining marks NFKD produces from `é`, `ü`… are dropped, as `[\u0300-\u036f]`.
        if ('\u{300}'..='\u{36f}').contains(&character) {
            continue;
        }
        decomposed.push(character);
    }
    let mut dashed = String::with_capacity(decomposed.len());
    let mut pending_dash = false;
    for character in decomposed.chars() {
        if !character.is_ascii() {
            // `normalize("NFKD")`: a letter keeps its base letter, anything else is a separator.
            if let Some(base) = base_letter(character) {
                pending_dash = false;
                dashed.push(base);
                continue;
            }
        }
        if character.is_ascii_alphanumeric() || character == '_' || character == '-' {
            if character == '-' {
                if pending_dash {
                    continue;
                }
                pending_dash = true;
            } else {
                pending_dash = false;
            }
            dashed.push(character);
        } else {
            pending_dash = false;
            dashed.push('-');
        }
    }
    let trimmed = dashed.trim_matches(|character| character == '-' || character == '_');
    let mut sliced: String = trimmed.chars().take(MAX_NAME_LENGTH).collect();
    while sliced.ends_with('-') || sliced.ends_with('_') {
        sliced.pop();
    }
    sliced
}

/// `name`, or `name-2`, `name-3`… whichever is not taken.
pub fn suggest_free_name(name: &str, taken: &[String]) -> String {
    if !taken.iter().any(|used| used == name) {
        return name.to_string();
    }
    let mut count = 2u64;
    loop {
        let candidate = format!("{name}-{count}");
        if !taken.iter().any(|used| *used == candidate) {
            return candidate;
        }
        count += 1;
    }
}

/// `GENERIC_NAMES`: names that say nothing about a server.
pub const GENERIC_NAMES: [&str; 13] = [
    "mcp",
    "server",
    "mcp-server",
    "mcpserver",
    "cli",
    "index",
    "main",
    "app",
    "src",
    "dist",
    "build",
    "bin",
    "lib",
];

/// `mcp-server-git` → `git`, `context7-mcp` → `context7`; never strips a name down to nothing.
/// The affixes: `^mcp[-_]server[-_]`, `^server[-_]`, `^mcp[-_]`, `[-_]mcp[-_]server$`,
/// `[-_]mcp$`, `[-_]server$`, all case-insensitively.
pub fn strip_mcp_affixes(name: &str) -> String {
    let mut result = name.to_string();
    let mut changed = true;
    while changed {
        changed = false;
        for affix in 0..6 {
            let next = strip_one_affix(&result, affix);
            if next != result && !next.is_empty() {
                result = next;
                changed = true;
            }
        }
    }
    result
}

fn strip_one_affix(name: &str, affix: usize) -> String {
    let lower = name.to_ascii_lowercase();
    let separator = |character: char| character == '-' || character == '_';
    match affix {
        0 => {
            // `^mcp[-_]server[-_]`
            if lower.starts_with("mcp") && name.len() > 11 {
                let rest = &name[3..];
                if rest.starts_with(separator) {
                    let rest = &rest[1..];
                    if rest.to_ascii_lowercase().starts_with("server") && rest.len() > 6 {
                        let rest = &rest[6..];
                        if rest.starts_with(separator) {
                            return rest[1..].to_string();
                        }
                    }
                }
            }
            name.to_string()
        }
        1 => {
            // `^server[-_]`
            if lower.starts_with("server") && name.len() > 7 {
                let rest = &name[6..];
                if rest.starts_with(separator) {
                    return rest[1..].to_string();
                }
            }
            name.to_string()
        }
        2 => {
            // `^mcp[-_]`
            if lower.starts_with("mcp") && name.len() > 4 {
                let rest = &name[3..];
                if rest.starts_with(separator) {
                    return rest[1..].to_string();
                }
            }
            name.to_string()
        }
        3 => {
            // `[-_]mcp[-_]server$`
            let lower_ends = lower.ends_with("mcp-server") || lower.ends_with("mcp_server");
            if lower_ends && name.len() > 10 {
                let cut = name.len() - 10;
                if name[..cut].ends_with(separator) {
                    return name[..cut - 1].to_string();
                }
            }
            name.to_string()
        }
        4 => {
            // `[-_]mcp$`
            if lower.ends_with("mcp") && name.len() > 4 {
                let cut = name.len() - 3;
                if name[..cut].ends_with(separator) {
                    return name[..cut - 1].to_string();
                }
            }
            name.to_string()
        }
        _ => {
            // `[-_]server$`
            if lower.ends_with("server") && name.len() > 7 {
                let cut = name.len() - 6;
                if name[..cut].ends_with(separator) {
                    return name[..cut - 1].to_string();
                }
            }
            name.to_string()
        }
    }
}

/// `@modelcontextprotocol/server-filesystem` → `filesystem`, `@playwright/mcp@latest` →
/// `playwright`.
pub fn name_from_package(spec: &str) -> String {
    let mut rest = spec.trim().to_string();
    if let Some(version_at) = rest.rfind('@') {
        if version_at > 0 {
            rest = rest[..version_at].to_string();
        }
    }
    // `==.*$|\[.*\]$`
    if let Some(at) = rest.find("==") {
        rest = rest[..at].to_string();
    }
    if let Some(open) = rest.find('[') {
        if rest.ends_with(']') {
            rest = rest[..open].to_string();
        }
    }
    let mut scope = String::new();
    if let Some(after_at) = rest.strip_prefix('@') {
        if let Some(slash) = after_at.find('/') {
            scope = after_at[..slash].to_string();
            rest = after_at[slash + 1..].to_string();
        }
    } else if rest.contains('/') {
        let segments: Vec<&str> = rest
            .split('/')
            .filter(|segment| !segment.is_empty())
            .collect();
        rest = segments
            .last()
            .map(|segment| segment.to_string())
            .unwrap_or(rest);
    }
    let stripped = strip_mcp_affixes(&rest);
    if !stripped.is_empty() && !GENERIC_NAMES.contains(&stripped.to_ascii_lowercase().as_str()) {
        return stripped;
    }
    let stripped_scope = strip_mcp_affixes(&scope);
    if !stripped_scope.is_empty() {
        return stripped_scope;
    }
    if !scope.is_empty() {
        return scope;
    }
    if !stripped.is_empty() {
        return stripped;
    }
    rest
}

/// `URL_NOISE_LABELS`: labels that say nothing about a server.
pub const URL_NOISE_LABELS: [&str; 8] = [
    "mcp", "www", "api", "app", "server", "servers", "remote", "gateway",
];

/// `https://mcp.notion.com/mcp` → `notion`; loopback hosts → `local`.
pub fn name_from_url(url: &str) -> String {
    let Some(parsed) = parse_url(url) else {
        return String::new();
    };
    let host = parsed.hostname;
    if matches!(host.as_str(), "localhost" | "127.0.0.1" | "[::1]" | "::1") {
        return "local".to_string();
    }
    // `^\d+(?:\.\d+){3}$`
    let ipv4 = host.split('.').count() == 4
        && host.split('.').all(|part| {
            !part.is_empty() && part.chars().all(|character| character.is_ascii_digit())
        });
    if ipv4 {
        return String::new();
    }
    let mut labels: Vec<String> = host
        .split('.')
        .filter(|label| !label.is_empty())
        .map(|label| label.to_string())
        .collect();
    if labels.len() > 1 {
        labels.pop();
    }
    if labels.len() > 1
        && matches!(
            labels.last().map(|label| label.as_str()),
            Some("co") | Some("com") | Some("org") | Some("net") | Some("ac") | Some("gov")
        )
    {
        labels.pop();
    }
    let meaningful: Vec<&String> = labels
        .iter()
        .filter(|label| !URL_NOISE_LABELS.contains(&label.to_ascii_lowercase().as_str()))
        .collect();
    meaningful
        .last()
        .map(|label| (*label).clone())
        .or_else(|| labels.last().cloned())
        .unwrap_or_default()
}

/// Options of `docker run` that take a value, so the image can be found after them.
pub const DOCKER_VALUE_OPTIONS: [&str; 45] = [
    "-e",
    "--env",
    "--env-file",
    "-v",
    "--volume",
    "-p",
    "--publish",
    "--name",
    "--network",
    "--net",
    "-w",
    "--workdir",
    "-u",
    "--user",
    "--mount",
    "--entrypoint",
    "-l",
    "--label",
    "--platform",
    "--pull",
    "-h",
    "--hostname",
    "--add-host",
    "--cpus",
    "-m",
    "--memory",
    "--restart",
    "--runtime",
    "--cap-add",
    "--cap-drop",
    "--device",
    "--dns",
    "--ipc",
    "--pid",
    "--security-opt",
    "--tmpfs",
    "--ulimit",
    "--log-driver",
    "--log-opt",
    "--gpus",
    "-e",
    "--env",
    "-v",
    "--volume",
    "-p",
];

/// The first operand of an argument list, skipping flags and the values of those that take one.
pub fn first_operand(args: &[String], value_options: &[&str]) -> Option<String> {
    let mut index = 0;
    while index < args.len() {
        let arg = &args[index];
        if arg == "--" {
            return args.get(index + 1).cloned();
        }
        if arg.starts_with('-') {
            if !arg.contains('=') && value_options.contains(&arg.as_str()) {
                index += 1;
            }
            index += 1;
            continue;
        }
        return Some(arg.clone());
    }
    None
}

/// A name for a stdio server from its command line; `""` when nothing fits.
pub fn name_from_command(command: &str, args: &[String]) -> String {
    let base = command
        .split(['/', '\\'])
        .next_back()
        .map(|name| name.to_string())
        .unwrap_or_default();
    let base = strip_script_extension(&base).to_ascii_lowercase();
    let operand = |options: &[&str]| first_operand(args, options);
    match base.as_str() {
        "npx" | "bunx" | "pnpx" => match operand(&["-p", "--package", "-c", "--call"]) {
            Some(package) => name_from_package(&package),
            None => String::new(),
        },
        "pnpm" | "yarn" | "bun" | "npm" => {
            let start = args
                .iter()
                .position(|arg| matches!(arg.as_str(), "dlx" | "exec" | "x"));
            match start.and_then(|start| first_operand(&args[start + 1..], &["-p", "--package"])) {
                Some(package) => name_from_package(&package),
                None => String::new(),
            }
        }
        "uvx" | "pipx" => {
            let rest = if base == "pipx" && args.first().map(|arg| arg.as_str()) == Some("run") {
                &args[1..]
            } else {
                args
            };
            match first_operand(
                rest,
                &[
                    "--from",
                    "--with",
                    "--python",
                    "-p",
                    "--index-url",
                    "--spec",
                ],
            ) {
                Some(package) => name_from_package(&package),
                None => String::new(),
            }
        }
        "uv" => {
            let start = args.iter().position(|arg| arg == "run");
            match start.and_then(|start| {
                first_operand(
                    &args[start + 1..],
                    &[
                        "--with",
                        "--directory",
                        "--python",
                        "-p",
                        "--from",
                        "--project",
                    ],
                )
            }) {
                Some(package) => name_from_script(&package),
                None => String::new(),
            }
        }
        "docker" | "podman" => {
            let start = args.iter().position(|arg| arg == "run");
            let Some(image) =
                start.and_then(|start| first_operand(&args[start + 1..], &DOCKER_VALUE_OPTIONS))
            else {
                return String::new();
            };
            let last = image.split('/').next_back().unwrap_or_default().to_string();
            let last = match last.find([':', '@']) {
                Some(at) => last[..at].to_string(),
                None => last,
            };
            let stripped = strip_mcp_affixes(&last);
            if stripped.is_empty() {
                last
            } else {
                stripped
            }
        }
        "python" | "python3" | "py" => {
            if let Some(module_flag) = args.iter().position(|arg| arg == "-m") {
                if let Some(module) = args.get(module_flag + 1) {
                    return name_from_package(&module.replace('_', "-"));
                }
            }
            match operand(&["-X", "-W"]) {
                Some(script) => name_from_script(&script),
                None => String::new(),
            }
        }
        "node" | "deno" | "tsx" | "ts-node" => {
            let rest = if base == "deno" && args.first().map(|arg| arg.as_str()) == Some("run") {
                &args[1..]
            } else {
                args
            };
            match first_operand(rest, &["-r", "--require", "--import", "--loader"]) {
                Some(script) => name_from_script(&script),
                None => String::new(),
            }
        }
        _ => {
            let dashed = base.replace('_', "-");
            let stripped = strip_mcp_affixes(&dashed);
            if stripped.is_empty() {
                base
            } else {
                stripped
            }
        }
    }
}

/// `\.(?:cmd|exe|bat|ps1)$`, case-insensitively.
fn strip_script_extension(name: &str) -> String {
    let lower = name.to_ascii_lowercase();
    for extension in [".cmd", ".exe", ".bat", ".ps1"] {
        if lower.ends_with(extension) {
            return name[..name.len() - extension.len()].to_string();
        }
    }
    name.to_string()
}

/// `/opt/weather/build/index.js` → `weather`, `server.py` → `server`.
pub fn name_from_script(path: &str) -> String {
    let segments: Vec<&str> = path
        .split(['/', '\\'])
        .filter(|segment| !segment.is_empty())
        .collect();
    for segment in segments.iter().rev() {
        let segment = match segment.rfind('.') {
            Some(dot)
                if segment[dot + 1..]
                    .chars()
                    .all(|character| character.is_ascii_alphanumeric())
                    && dot + 1 < segment.len() =>
            {
                &segment[..dot]
            }
            _ => segment,
        };
        if !GENERIC_NAMES.contains(&segment.to_ascii_lowercase().as_str())
            && segment != "."
            && segment != ".."
        {
            let dashed = segment.replace('_', "-");
            let stripped = strip_mcp_affixes(&dashed);
            return if stripped.is_empty() {
                segment.to_string()
            } else {
                stripped
            };
        }
    }
    String::new()
}

// ---------------------------------------------------------------------------
// Timeouts
// ---------------------------------------------------------------------------

pub const MAX_TIMEOUT_SECONDS: u64 = 3600;

/// Sets a timeout given in milliseconds as pi's seconds, rounded up and clamped; notes one it
/// cannot use.
pub fn timeout_from_milliseconds(draft: &mut ServerDraft, value: Option<f64>) {
    let Some(value) = usable_timeout(draft, value) else {
        return;
    };
    set_timeout_seconds(draft, value / 1000.0, Some(value));
}

/// Sets a timeout given in seconds (Cline's), clamped to pi's range.
pub fn timeout_from_seconds(draft: &mut ServerDraft, value: Option<f64>) {
    let Some(value) = usable_timeout(draft, value) else {
        return;
    };
    set_timeout_seconds(draft, value, None);
}

/// Sets a timeout whose unit the source does not say: Gemini uses milliseconds, Cline seconds,
/// and the entry carried neither's keys. At least 1000 reads as milliseconds, below as seconds,
/// and the guess is noted.
pub fn timeout_guessing_unit(draft: &mut ServerDraft, value: Option<f64>) {
    let Some(value) = usable_timeout(draft, value) else {
        return;
    };
    let milliseconds = value >= 1000.0;
    draft.note(
        "timeout-unit-guessed",
        &[
            ("value", format_number(value)),
            (
                "unit",
                if milliseconds {
                    "milliseconds".to_string()
                } else {
                    "seconds".to_string()
                },
            ),
        ],
    );
    if milliseconds {
        set_timeout_seconds(draft, value / 1000.0, Some(value));
    } else {
        set_timeout_seconds(draft, value, None);
    }
}

/// A positive finite number, else a `timeout-dropped` note.
pub fn usable_timeout(draft: &mut ServerDraft, value: Option<f64>) -> Option<f64> {
    if let Some(value) = value {
        if value.is_finite() && value > 0.0 {
            return Some(value);
        }
        draft.note("timeout-dropped", &[("value", format_number(value))]);
    }
    None
}

pub fn format_number(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 1e21 {
        format!("{}", value as i64)
    } else {
        format!("{value}")
    }
}

fn set_timeout_seconds(draft: &mut ServerDraft, seconds: f64, milliseconds: Option<f64>) {
    let rounded = seconds.ceil();
    let clamped = rounded.max(1.0).min(MAX_TIMEOUT_SECONDS as f64);
    if let Some(milliseconds) = milliseconds {
        draft.note(
            "timeout-converted",
            &[
                ("from", format_number(milliseconds)),
                ("to", format_number(clamped)),
            ],
        );
    }
    if clamped != rounded {
        draft.note(
            "timeout-clamped",
            &[
                ("from", format_number(rounded)),
                ("to", format_number(clamped)),
            ],
        );
    }
    draft.timeout = Some(clamped as u64);
}

// ---------------------------------------------------------------------------
// Validation: a port of the SDK's `validateMcpServerConfig` with typed codes.
// ---------------------------------------------------------------------------

pub const MCP_EXPOSURES: [&str; 4] = ["codemode", "deferred", "direct", "hidden"];
/// Old exposure names pi still accepts, and the exposure each now means (SDK
/// `resolveExposureAlias()`).
pub const MCP_EXPOSURE_ALIASES: [(&str, &str); 1] = [("codemode-deferred", "codemode")];
pub const LOOPBACK_HOSTS: [&str; 3] = ["localhost", "127.0.0.1", "[::1]"];

pub fn is_mcp_exposure(value: Option<&str>) -> bool {
    value.is_some_and(|value| MCP_EXPOSURES.contains(&value))
}

/// The exposure `value` names, an alias read as what it now means; `None` for anything else.
pub fn resolve_mcp_exposure(value: Option<&str>) -> Option<&'static str> {
    let value = value?;
    if let Some(known) = MCP_EXPOSURES.iter().find(|known| **known == value) {
        return Some(*known);
    }
    MCP_EXPOSURE_ALIASES
        .iter()
        .find(|(alias, _)| *alias == value)
        .map(|(_, exposure)| *exposure)
}

/// SDK `validateOAuth`'s rule for `oauth.authServerMetadataUrl`: https, or http on a loopback host.
pub fn is_metadata_url(value: Option<&str>) -> bool {
    let Some(url) = value.and_then(parse_url) else {
        return false;
    };
    url.scheme == "https"
        || (url.scheme == "http" && LOOPBACK_HOSTS.contains(&url.hostname.as_str()))
}

/// SDK `isLoopbackRedirectUri`.
pub fn is_loopback_redirect_uri(value: &str) -> bool {
    match parse_url(value) {
        Some(url) => {
            url.scheme == "http"
                && LOOPBACK_HOSTS.contains(&url.hostname.as_str())
                && url.search.is_empty()
                && url.hash.is_empty()
        }
        None => false,
    }
}

/// A record whose values are all strings.
fn is_string_record(value: &ConfigValue) -> bool {
    match value.as_object() {
        Some(entries) => entries
            .iter()
            .all(|(_, value)| matches!(value, ConfigValue::String(_))),
        None => false,
    }
}

/// A validation problem: its code and the parameters that go with it.
pub type ValidationProblem = (String, Vec<(String, String)>);

fn problem(code: &str) -> ValidationProblem {
    (code.to_string(), Vec::new())
}

fn problem_with(code: &str, key: &str, value: &str) -> ValidationProblem {
    (code.to_string(), vec![(key.to_string(), value.to_string())])
}

/// SDK `validateOAuth`: why `oauth` would be refused, as a problem code.
pub fn oauth_validation_problem(oauth: Option<&ConfigValue>) -> Option<ValidationProblem> {
    let oauth = oauth?;
    if oauth.as_object().is_none() {
        return Some(problem("oauth"));
    }
    let text = |key: &str| oauth.get(key).and_then(|value| value.as_str());
    if oauth.has("clientId") && text("clientId").is_none() {
        return Some(problem("oauth-client-id"));
    }
    if oauth.has("clientSecret") && text("clientSecret").is_none() {
        return Some(problem("oauth-client-secret"));
    }
    let port = oauth.get("callbackPort").and_then(|value| match value {
        ConfigValue::Number(number) => Some(*number),
        _ => None,
    });
    if oauth.has("callbackPort") {
        let valid = port.is_some_and(|port| port.fract() == 0.0 && (1.0..=65535.0).contains(&port));
        if !valid {
            return Some(problem_with(
                "callback-port",
                "value",
                &oauth
                    .get("callbackPort")
                    .map(number_text)
                    .unwrap_or_default(),
            ));
        }
    }
    if oauth.has("callbackUrl") {
        let Some(callback_url) = text("callbackUrl") else {
            return Some(problem_with(
                "callback-url",
                "value",
                &oauth
                    .get("callbackUrl")
                    .map(number_text)
                    .unwrap_or_default(),
            ));
        };
        if !is_loopback_redirect_uri(callback_url) {
            return Some(problem_with("callback-url", "value", callback_url));
        }
        if let Some(url) = parse_url(callback_url) {
            if !url.port.is_empty()
                && port.is_some_and(|port| url.port.parse::<f64>().ok() != Some(port))
            {
                return Some(problem_with("callback-port-mismatch", "value", &url.port));
            }
        }
    }
    if oauth.has("scope") && text("scope").is_none() {
        return Some(problem("oauth-scope"));
    }
    if oauth.has("clientName") {
        let name = text("clientName");
        if name.is_none_or(|name| name.trim().is_empty()) {
            return Some(problem("oauth-client-name"));
        }
    }
    if let Some(registration) = oauth.get("clientRegistration") {
        let registration = registration.as_str();
        if !matches!(registration, Some("auto") | Some("dcr") | Some("cimd")) {
            return Some(problem_with(
                "oauth-client-registration",
                "value",
                &registration
                    .map(|value| value.to_string())
                    .unwrap_or_else(|| number_text(registration_value(oauth))),
            ));
        }
        if registration == Some("cimd") {
            if oauth.has("clientId") || oauth.has("clientName") {
                return Some(problem("oauth-client-registration-client"));
            }
            // pi's Client ID Metadata Document lists only the default callback path, on
            // localhost or 127.0.0.1.
            if let Some(callback) = text("callbackUrl").and_then(parse_url) {
                if callback.hostname == "[::1]" || callback.pathname != "/callback" {
                    return Some(problem("oauth-client-registration-callback"));
                }
            }
        }
    }
    if oauth.has("authServerMetadataUrl") && !is_metadata_url(text("authServerMetadataUrl")) {
        return Some(problem_with(
            "auth-server-metadata-url",
            "value",
            text("authServerMetadataUrl").unwrap_or_default(),
        ));
    }
    None
}

fn registration_value(oauth: &ConfigValue) -> &ConfigValue {
    oauth
        .get("clientRegistration")
        .unwrap_or(&ConfigValue::Undefined)
}

/// `String(value)`, for the parameters a problem carries.
fn number_text(value: &ConfigValue) -> String {
    match value {
        ConfigValue::String(text) => text.clone(),
        ConfigValue::Number(number) => format_number(*number),
        ConfigValue::Bool(true) => "true".to_string(),
        ConfigValue::Bool(false) => "false".to_string(),
        ConfigValue::Null => "null".to_string(),
        ConfigValue::Undefined => "undefined".to_string(),
        _ => "[object Object]".to_string(),
    }
}

/// Why `validateMcpServerConfig(name, config)` would refuse the config, as an `invalid-config`
/// problem code.
pub fn validation_problem(name: &str, config: &ConfigValue) -> Option<ValidationProblem> {
    if !is_valid_server_name(name) {
        return Some(problem_with("name", "name", name));
    }
    if config.as_object().is_none() {
        return Some(problem("not-an-object"));
    }
    let kind = config.get("type").and_then(|value| value.as_str());
    if let Some(exposure) = config.get("exposure") {
        if resolve_mcp_exposure(exposure.as_str()).is_none() {
            return Some(problem_with("exposure", "value", &number_text(exposure)));
        }
    }
    if let Some(tool_exposure) = config.get("toolExposure") {
        let Some(entries) = tool_exposure.as_object() else {
            return Some(problem("tool-exposure"));
        };
        for (tool, value) in entries {
            if resolve_mcp_exposure(value.as_str()).is_none() {
                return Some(problem_with("tool-exposure", "tool", tool));
            }
        }
    }
    if let Some(enabled) = config.get("enabled") {
        if enabled.as_bool().is_none() {
            return Some(problem("enabled"));
        }
    }
    if config.has("description")
        && config
            .get("description")
            .and_then(|value| value.as_str())
            .is_none()
    {
        return Some(problem("description"));
    }
    if let Some(timeout) = config.get("timeout") {
        let valid = matches!(timeout, ConfigValue::Number(number) if *number > 0.0);
        if !valid {
            return Some(problem_with("timeout", "value", &number_text(timeout)));
        }
    }
    if kind == Some("sse") {
        return Some(problem("sse"));
    }
    if let Some(url_text) = config.get("url").and_then(|value| value.as_str()) {
        if matches!(kind, None | Some("http") | Some("streamable-http")) {
            let Some(url) = parse_url(url_text) else {
                return Some(problem_with("url", "url", url_text));
            };
            if url.scheme != "https" && url.scheme != "http" {
                return Some(problem_with("url", "url", url_text));
            }
            if let Some(headers) = config.get("headers") {
                if !is_string_record(headers) {
                    return Some(problem("headers"));
                }
            }
            if let Some(oauth_problem) = oauth_validation_problem(config.get("oauth")) {
                return Some(oauth_problem);
            }
            if let Some(auth) = config.get("auth") {
                let provider = auth.get("provider").and_then(|provider| provider.as_str());
                if auth.as_object().is_none() || provider.is_none_or(|provider| provider.is_empty())
                {
                    return Some(problem("auth"));
                }
                if url.scheme != "https" && !LOOPBACK_HOSTS.contains(&url.hostname.as_str()) {
                    return Some(problem("auth-url"));
                }
            }
            return None;
        }
    }
    if let Some(command) = config.get("command").and_then(|value| value.as_str()) {
        let _ = command;
        if matches!(kind, None | Some("stdio")) {
            if let Some(args) = config.get("args") {
                let valid = matches!(args, ConfigValue::Array(items) if items.iter().all(|item| matches!(item, ConfigValue::String(_))));
                if !valid {
                    return Some(problem("args"));
                }
            }
            if let Some(env) = config.get("env") {
                if !is_string_record(env) {
                    return Some(problem("env"));
                }
            }
            if config.has("cwd") && config.get("cwd").and_then(|value| value.as_str()).is_none() {
                return Some(problem("cwd"));
            }
            return None;
        }
    }
    Some(problem("no-command-or-url"))
}


// ---------------------------------------------------------------------------
// The encoder: a draft's segments as a config, with the fields the user fills in

/// `/^\$([A-Za-z_][A-Za-z0-9_]*)/`: the name of a bare `$NAME` in literal text.
pub fn bare_dollar_name(text: &str) -> Option<String> {
    let at = text.find('$')?;
    let rest = &text[at + 1..];
    let mut chars = rest.chars();
    match chars.next() {
        Some(first) if first.is_ascii_alphabetic() || first == '_' => {}
        _ => return None,
    }
    Some(
        rest.chars()
            .take_while(|character| character.is_ascii_alphanumeric() || *character == '_')
            .collect(),
    )
}

/// `PI_REFERENCE` (`/\$\{[^{}]*\}/g`) as spans.
pub fn pi_reference_spans(text: &str) -> Vec<(usize, usize)> {
    let chars: Vec<char> = text.chars().collect();
    let mut spans: Vec<(usize, usize)> = Vec::new();
    let mut index = 0;
    while index + 1 < chars.len() {
        if chars[index] == '$' && chars[index + 1] == '{' {
            let mut end = index + 2;
            let mut closed = None;
            while end < chars.len() {
                if chars[end] == '}' {
                    closed = Some(end + 1);
                    break;
                }
                if chars[end] == '{' {
                    break;
                }
                end += 1;
            }
            if let Some(closed) = closed {
                spans.push((index, closed));
                index = closed;
                continue;
            }
        }
        index += 1;
    }
    spans
}

/// `(?:--?[A-Za-z][A-Za-z0-9_.-]*|[A-Za-z_][A-Za-z0-9_]*)=`: the prefix of `--root=/path/to/dir`.
pub fn argument_assignment_prefix(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut index = 0;
    let mut dashes = 0;
    while index < chars.len() && chars[index] == '-' && dashes < 2 {
        index += 1;
        dashes += 1;
    }
    if index > 0 {
        match chars.get(index) {
            Some(first) if first.is_ascii_alphabetic() => {}
            _ => return String::new(),
        }
    } else {
        match chars.first() {
            Some(first) if first.is_ascii_alphabetic() || *first == '_' => {}
            _ => return String::new(),
        }
    }
    let name_start = index;
    while index < chars.len() {
        let rest = chars[index];
        let allowed = if dashes > 0 {
            rest.is_ascii_alphanumeric() || matches!(rest, '_' | '.' | '-')
        } else {
            rest.is_ascii_alphanumeric() || rest == '_'
        };
        if !allowed {
            break;
        }
        index += 1;
    }
    if index == name_start {
        return String::new();
    }
    if chars.get(index) == Some(&'=') {
        chars[..=index].iter().collect()
    } else {
        String::new()
    }
}

/// Whether `offset` in a URL falls after its authority, in the path, query or fragment.
pub fn is_in_url_component(url: &str, offset: usize) -> bool {
    let scheme = url.find("//");
    let start = match scheme {
        Some(at) => at + 2,
        None => 0,
    };
    let tail = &url[start..];
    match tail.find(['/', '?', '#']) {
        Some(authority_end) => offset >= start + authority_end,
        None => false,
    }
}

/// Whether the argument after `flag` is a credential (`--token X`, `-k X`), as `mask_args()`
/// reads it.
pub fn flag_takes_secret(flag: &str, parse: &dyn Fn(&str) -> Result<ConfigValue, String>) -> bool {
    let args = vec![flag.to_string(), "x".to_string()];
    crate::lib::mcp_secrets::mask_args(&args, parse).0[1] == crate::lib::mcp_secrets::SECRET_MASK
}

/// Whether a query parameter of this name carries a credential (`key`, `token`, `sig`…), as
/// `mask_url()` reads it.
pub fn is_secret_query_parameter(name: &str) -> bool {
    crate::lib::mcp_secrets::mask_url(&format!("https://host.invalid/?{name}=x")).masked
}

/// The label of a placeholder: the env or header name, else the placeholder without its brackets.
pub fn placeholder_label(path: &McpImportPath, placeholder: &str) -> String {
    if let McpImportPath::Env(name) | McpImportPath::Headers(name) = path {
        return name.clone();
    }
    let trimmed = placeholder
        .trim_start_matches(['<', '{', ' ', '\t'])
        .trim_end_matches(['>', '}', ' ', '\t']);
    if trimmed.is_empty() {
        path_label(path)
    } else {
        trimmed.to_string()
    }
}

fn at_start(parts: &[TargetPart]) -> bool {
    parts
        .iter()
        .all(|part| matches!(part, TargetPart::Text(text) if text.is_empty()))
}

/// `Encoder`: turns one draft's segments into config values, recording the fields the user has to
/// fill in. The source's `JSON.parse` is `parse` here, for the JSON arguments `mask_args()` reads.
pub struct Encoder<'a> {
    pub draft: &'a mut ServerDraft,
    pub fields: Vec<McpImportField>,
    arg_texts: Vec<String>,
    url_text: String,
    parse: &'a dyn Fn(&str) -> Result<ConfigValue, String>,
}

impl<'a> Encoder<'a> {
    pub fn new(
        draft: &'a mut ServerDraft,
        parse: &'a dyn Fn(&str) -> Result<ConfigValue, String>,
    ) -> Self {
        let arg_texts: Vec<String> = draft
            .args
            .iter()
            .map(|segments| preview_text(segments))
            .collect();
        let url_text = preview_text(draft.url.as_deref().unwrap_or(&[]));
        Self {
            draft,
            fields: Vec::new(),
            arg_texts,
            url_text,
            parse,
        }
    }

    fn find_field(&self, id: &str) -> Option<&McpImportField> {
        self.fields.iter().find(|field| field.id == id)
    }

    fn find_field_mut(&mut self, id: &str) -> Option<&mut McpImportField> {
        self.fields.iter_mut().find(|field| field.id == id)
    }

    /// Encodes one value: records its fields and returns the preview string the config holds.
    pub fn encode(&mut self, path: &McpImportPath, segments: &[Segment]) -> String {
        let resolved = is_resolved_path(path);
        let label = path_label(path);
        let whole = preview_text(segments);
        let mut parts: Vec<TargetPart> = Vec::new();
        let mut encoding: Option<&'static str> = None;
        let mut escaped = false;

        // `--root=/path/to/dir` and `ROOT=/path/to/dir` keep their prefix; only the path is asked
        // for.
        if !resolved && expands_home(path) && segments.len() == 1 {
            if let Segment::Text { .. } = &segments[0] {
                if is_placeholder_path(&whole) {
                    let prefix = if matches!(path, McpImportPath::Args(_)) {
                        argument_assignment_prefix(&whole)
                    } else {
                        String::new()
                    };
                    let example = &whole[prefix.len()..];
                    if is_placeholder_path(example) {
                        if !prefix.is_empty() {
                            parts.push(TargetPart::Text(prefix));
                        }
                        let id = self.field(
                            path,
                            McpImportFieldReason::PlaceholderPath,
                            example,
                            Some(example),
                            Some("text"),
                            None,
                        );
                        parts.push(TargetPart::Field(id));
                        return self.target(path, &parts, None);
                    }
                }
            }
        }

        let mut offset = 0;
        for (index, segment) in segments.iter().enumerate() {
            let next = segments.get(index + 1);
            let followed_by_separator = match next {
                None => true,
                Some(Segment::Text { text }) => text.starts_with('\\') || text.starts_with('/'),
                Some(_) => false,
            };
            match segment {
                Segment::Text { text } => {
                    self.placeholders(
                        path,
                        &whole,
                        offset,
                        text,
                        &[],
                        false,
                        &mut parts,
                        &mut encoding,
                        &mut escaped,
                        resolved,
                    );
                }
                Segment::Pi { text } => {
                    let text = if next.is_some() {
                        seal_pi_text(text)
                    } else {
                        text.clone()
                    };
                    if resolved && at_start(&parts) && is_command_config_value(&text) {
                        self.draft
                            .note("shell-command-value", &[("field", label.clone())]);
                        parts.push(TargetPart::Text(text));
                    } else {
                        let references = pi_reference_spans(&text);
                        self.placeholders(
                            path,
                            &whole,
                            offset,
                            &text,
                            &references,
                            true,
                            &mut parts,
                            &mut encoding,
                            &mut escaped,
                            resolved,
                        );
                    }
                }
                Segment::Env {
                    name,
                    from,
                    fallback,
                    shell,
                } => {
                    if resolved {
                        parts.push(TargetPart::Text(format!("${{{name}}}")));
                        if let Some(fallback) = fallback {
                            self.draft.note(
                                "variable-fallback-dropped",
                                &[
                                    ("field", label.clone()),
                                    ("name", name.clone()),
                                    ("fallback", fallback.clone()),
                                ],
                            );
                        }
                        if *shell {
                            self.draft.note(
                                "shell-variable",
                                &[("field", label.clone()), ("name", name.clone())],
                            );
                        } else if from != &format!("${{{name}}}") {
                            self.draft.note(
                                "variable-translated",
                                &[
                                    ("field", label.clone()),
                                    ("from", from.clone()),
                                    ("to", format!("${{{name}}}")),
                                ],
                            );
                        }
                    } else if expands_home(path)
                        && at_start(&parts)
                        && HOME_VARIABLES.contains(&name.as_str())
                        && followed_by_separator
                    {
                        parts.push(TargetPart::Text("~".to_string()));
                        self.draft
                            .note("home-translated", &[("field", label.clone()), ("from", from.clone())]);
                    } else {
                        let id = self.field(
                            path,
                            McpImportFieldReason::Variable,
                            name,
                            Some(from),
                            None,
                            fallback.clone(),
                        );
                        parts.push(TargetPart::Field(id));
                        self.draft.note(
                            if *shell {
                                "shell-variable"
                            } else {
                                "variable-unsupported-here"
                            },
                            &[("field", label.clone()), ("name", name.clone())],
                        );
                    }
                }
                Segment::Input { id, from } => {
                    let id = self.input_field(path, id, from);
                    parts.push(TargetPart::Field(id));
                }
                Segment::Home { from } => {
                    if resolved {
                        // pi reads `${HOME}`, which Windows does not set by default: the
                        // connection then fails to resolve it.
                        parts.push(TargetPart::Text("${HOME}".to_string()));
                        self.draft.note(
                            "home-variable-translated",
                            &[
                                ("field", label.clone()),
                                ("from", from.clone()),
                                ("to", "${HOME}".to_string()),
                            ],
                        );
                    } else if expands_home(path) && at_start(&parts) && followed_by_separator {
                        parts.push(TargetPart::Text("~".to_string()));
                        self.draft
                            .note("home-translated", &[("field", label.clone()), ("from", from.clone())]);
                    } else {
                        let id = self.field(
                            path,
                            McpImportFieldReason::Home,
                            "userHome",
                            Some(from),
                            Some("text"),
                            None,
                        );
                        parts.push(TargetPart::Field(id));
                    }
                }
                Segment::Workspace { from } => {
                    if matches!(path, McpImportPath::Url) || matches!(path, McpImportPath::Oauth(_)) {
                        let id = self.field(
                            path,
                            McpImportFieldReason::Variable,
                            "workspaceFolder",
                            Some(from),
                            Some("text"),
                            None,
                        );
                        parts.push(TargetPart::Field(id));
                    } else {
                        parts.push(TargetPart::Text(".".to_string()));
                        self.draft.note(
                            "workspace-folder-relative",
                            &[("field", label.clone()), ("from", from.clone())],
                        );
                    }
                }
                Segment::WorkspaceBasename { from } => {
                    let id = self.field(
                        path,
                        McpImportFieldReason::WorkspaceBasename,
                        "workspaceFolderBasename",
                        Some(from),
                        Some("text"),
                        None,
                    );
                    parts.push(TargetPart::Field(id));
                }
                Segment::Unsupported { from } => {
                    let id = self.field(
                        path,
                        McpImportFieldReason::UnsupportedVariable,
                        from,
                        Some(from),
                        None,
                        None,
                    );
                    parts.push(TargetPart::Field(id));
                    self.draft.note(
                        "unsupported-variable",
                        &[("field", label.clone()), ("variable", from.clone())],
                    );
                }
                Segment::Prompt {
                    id,
                    reason,
                    label: prompt_label,
                    from,
                    secret,
                    description,
                    default_value,
                    optional,
                    options,
                } => {
                    if matches!(path, McpImportPath::Url) && is_in_url_component(&whole, offset) {
                        encoding = Some("uri-component");
                    }
                    let field_id = self.prompt_field(
                        path,
                        id,
                        *reason,
                        prompt_label,
                        from,
                        *secret,
                        description.clone(),
                        default_value.clone(),
                        *optional,
                        options.clone(),
                    );
                    parts.push(TargetPart::Field(field_id));
                }
            }
            offset += preview_text(std::slice::from_ref(segment)).chars().count();
        }
        if escaped {
            self.draft.note("escaped-value", &[("field", label)]);
        }
        self.target(path, &parts, encoding)
    }

    /// The placeholders of one text: literal text is escaped (`raw` false), pi syntax is kept.
    #[allow(clippy::too_many_arguments)]
    fn placeholders(
        &mut self,
        path: &McpImportPath,
        whole: &str,
        offset: usize,
        text: &str,
        skip: &[(usize, usize)],
        raw: bool,
        parts: &mut Vec<TargetPart>,
        encoding: &mut Option<&'static str>,
        escaped: &mut bool,
        resolved: bool,
    ) {
        let chars: Vec<char> = text.chars().collect();
        let mut last = 0;
        for (start, end) in placeholder_spans(text) {
            if skip
                .iter()
                .any(|(from, to)| start < *to && end > *from)
            {
                continue;
            }
            if start > last {
                self.literal_or_raw(
                    &chars[last..start].iter().collect::<String>(),
                    raw,
                    parts,
                    escaped,
                    resolved,
                );
            }
            if matches!(path, McpImportPath::Url) && is_in_url_component(whole, offset + start) {
                *encoding = Some("uri-component");
            }
            let placeholder: String = chars[start..end].iter().collect();
            let id = self.field(
                path,
                McpImportFieldReason::Placeholder,
                &placeholder_label(path, &placeholder),
                Some(&placeholder),
                None,
                None,
            );
            parts.push(TargetPart::Field(id));
            last = end;
        }
        if last < chars.len() {
            self.literal_or_raw(
                &chars[last..].iter().collect::<String>(),
                raw,
                parts,
                escaped,
                resolved,
            );
        }
    }

    /// One run of text: escaped where pi resolves the value, as written for pi syntax.
    fn literal_or_raw(
        &mut self,
        text: &str,
        raw: bool,
        parts: &mut Vec<TargetPart>,
        escaped: &mut bool,
        resolved: bool,
    ) {
        if raw || !resolved {
            parts.push(TargetPart::Text(text.to_string()));
            return;
        }
        // The source passes `$NAME` on as text; pi would have read it as a variable.
        if let Some(name) = bare_dollar_name(text) {
            self.draft.note("bare-dollar-literal", &[("name", name)]);
        }
        let value = escape_config_value(text, at_start(parts));
        if value != text {
            *escaped = true;
        }
        parts.push(TargetPart::Text(value));
    }

    /// Records the value at `path` as a target of its fields; returns the preview string.
    fn target(
        &mut self,
        path: &McpImportPath,
        parts: &[TargetPart],
        encoding: Option<&'static str>,
    ) -> String {
        let compact: Vec<TargetPart> = parts
            .iter()
            .filter(|part| !matches!(part, TargetPart::Text(text) if text.is_empty()))
            .cloned()
            .collect();
        let mut ids: Vec<String> = Vec::new();
        for part in &compact {
            if let TargetPart::Field(id) = part {
                if !ids.contains(id) {
                    ids.push(id.clone());
                }
            }
        }
        let key = path_key(path);
        for id in ids {
            if let Some(field) = self.find_field_mut(&id) {
                if !field.targets.iter().any(|target| path_key(&target.path) == key) {
                    field.targets.push(McpImportTarget {
                        path: path.clone(),
                        parts: compact.clone(),
                        encoding,
                    });
                }
            }
        }
        compact
            .iter()
            .map(|part| match part {
                TargetPart::Text(text) => text.clone(),
                TargetPart::Field(id) => self
                    .find_field(id)
                    .and_then(|field| field.placeholder.clone())
                    .unwrap_or_default(),
            })
            .collect()
    }

    /// A field for `path`; variables and the like are shared by every value that uses them.
    fn field(
        &mut self,
        path: &McpImportPath,
        reason: McpImportFieldReason,
        label: &str,
        placeholder: Option<&str>,
        kind: Option<&'static str>,
        default_value: Option<String>,
    ) -> String {
        let label = label.to_string();
        let shared = SHARED_REASONS.contains(&reason);
        let mut id = if shared {
            format!("{}.{}", reason.as_str(), label)
        } else {
            path_label(path)
        };
        if !shared {
            let base = id.clone();
            let mut count = 2;
            while self.find_field(&id).is_some() {
                id = format!("{base}#{count}");
                count += 1;
            }
        } else if self.find_field(&id).is_some() {
            return id;
        }
        let placeholder = placeholder.map(|placeholder| placeholder.to_string());
        let secret = self.is_secret_context(path, placeholder.as_deref().unwrap_or(""))
            || crate::lib::mcp_secrets::is_secret_name(&label);
        let authorization = match path {
            McpImportPath::Headers(name) => name.to_ascii_lowercase() == "authorization",
            _ => false,
        };
        let field = McpImportField {
            id: id.clone(),
            kind: kind.unwrap_or(if secret { "password" } else { "text" }),
            reason,
            label,
            description: None,
            placeholder,
            default_value,
            options: Vec::new(),
            // Left blank, the header is removed and pi signs in with OAuth instead.
            optional: reason == McpImportFieldReason::Placeholder && authorization,
            targets: Vec::new(),
        };
        self.fields.push(field);
        id
    }

    fn input_field(&mut self, path: &McpImportPath, id: &str, from: &str) -> String {
        let field_id = format!("input.{id}");
        if self.find_field(&field_id).is_some() {
            return field_id;
        }
        let input = self
            .draft
            .inputs
            .as_ref()
            .and_then(|inputs| inputs.iter().find(|input| input.id == id))
            .cloned();
        if input.is_none() {
            self.draft.note("input-undefined", &[("id", id.to_string())]);
        } else if input.as_ref().is_some_and(|input| input.kind.as_deref() == Some("command")) {
            self.draft
                .note("input-command-unsupported", &[("id", id.to_string())]);
        }
        let options: Vec<String> = match &input {
            Some(input)
                if input.kind.as_deref() == Some("pickString") && !input.options.is_empty() =>
            {
                input.options.clone()
            }
            _ => Vec::new(),
        };
        let secret = input.as_ref().is_some_and(|input| input.password)
            || self.is_secret_context(path, from);
        let field = McpImportField {
            id: field_id.clone(),
            kind: if options.is_empty() {
                if secret {
                    "password"
                } else {
                    "text"
                }
            } else {
                "select"
            },
            reason: McpImportFieldReason::Input,
            label: id.to_string(),
            description: input.as_ref().and_then(|input| input.description.clone()),
            placeholder: Some(from.to_string()),
            default_value: input.as_ref().and_then(|input| input.default.clone()),
            options,
            optional: false,
            targets: Vec::new(),
        };
        self.fields.push(field);
        field_id
    }

    /// The field of a prompt the source itself asks for (`--client-secret`, a registry header).
    #[allow(clippy::too_many_arguments)]
    fn prompt_field(
        &mut self,
        path: &McpImportPath,
        id: &str,
        reason: McpImportFieldReason,
        label: &str,
        from: &str,
        secret: bool,
        description: Option<String>,
        default_value: Option<String>,
        optional: bool,
        options: Vec<String>,
    ) -> String {
        if self.find_field(id).is_some() {
            return id.to_string();
        }
        let field = McpImportField {
            id: id.to_string(),
            kind: if !options.is_empty() {
                "select"
            } else if secret || self.is_secret_context(path, from) {
                "password"
            } else {
                "text"
            },
            reason,
            label: label.to_string(),
            description,
            placeholder: Some(from.to_string()),
            default_value,
            options,
            optional,
            targets: Vec::new(),
        };
        self.fields.push(field);
        id.to_string()
    }

    /// Whether the value at `path` is a credential by where it sits, by the rules of
    /// `lib/mcp-secrets.ts`.
    fn is_secret_context(&self, path: &McpImportPath, placeholder: &str) -> bool {
        match path {
            McpImportPath::Env(name) | McpImportPath::Headers(name) => {
                crate::lib::mcp_secrets::is_secret_name(name)
            }
            McpImportPath::Oauth(field) => *field == "clientSecret",
            McpImportPath::Args(index) => {
                // `--token=…`, `TOKEN=…`, `Authorization: Bearer …` as one argument, or the value
                // after `--token`.
                let text = self.arg_texts.get(*index).cloned().unwrap_or_default();
                if crate::lib::mcp_secrets::mask_args(&[text], self.parse).1 {
                    return true;
                }
                match index.checked_sub(1).and_then(|previous| self.arg_texts.get(previous)) {
                    Some(previous) => flag_takes_secret(previous, self.parse),
                    None => false,
                }
            }
            McpImportPath::Url => {
                let at = self.url_text.find(placeholder);
                let param = at.and_then(|at| secret_query_parameter(&self.url_text[..at]));
                param.is_some_and(|param| is_secret_query_parameter(&param))
            }
            _ => false,
        }
    }
}

/// `/[?&]([^=&?#]+)=[^&#]*$/` on the text before a placeholder: the parameter it is the value of.
pub fn secret_query_parameter(before: &str) -> Option<String> {
    // `[^&#]*$`: the value runs from the last `=` to the end, and cannot hold `&` or `#`.
    let equals = before.rfind('=')?;
    if before[equals + 1..].contains(['&', '#']) {
        return None;
    }
    // The name runs back to the `?` or `&` that starts the parameter.
    let prefix = &before[..equals];
    let start = prefix.rfind(['?', '&'])? + 1;
    let name = &prefix[start..];
    if name.is_empty() || name.contains(['=', '#', '?']) {
        return None;
    }
    Some(name.to_string())
}

/// Encodes a draft into a server, or the note that says why it cannot be one.
pub fn finish_draft(
    mut draft: ServerDraft,
    parse: &dyn Fn(&str) -> Result<ConfigValue, String>,
) -> Result<McpImportServer, McpImportNote> {
    let name = draft.name.clone();
    let source = draft.source;
    let raw_pi = draft.raw_pi;
    let scope_hint = draft.scope_hint;
    let transport = draft.transport;
    let command_segments = draft.command.clone();
    let arg_segments = draft.args.clone();
    let env_segments = draft.env.clone();
    let cwd_segments = draft.cwd.clone();
    let url_segments = draft.url.clone();
    let header_segments = draft.headers.clone();
    let oauth = draft.oauth.clone();
    let exposure = draft.exposure;
    let tool_exposure = draft.tool_exposure.clone();
    let enabled = draft.enabled;
    let timeout = draft.timeout;
    let protocol = draft.protocol;
    let description = draft.description.clone();
    let mut encoder = Encoder::new(&mut draft, parse);
    let mut config: Vec<(String, ConfigValue)> = Vec::new();
    let stdio = transport == Some("stdio")
        && command_segments
            .as_ref()
            .is_some_and(|command| !preview_text(command).is_empty());
    let http = transport == Some("http")
        && url_segments
            .as_ref()
            .is_some_and(|url| !preview_text(url).is_empty());
    if stdio {
        let command = encoder.encode(
            &McpImportPath::Command,
            command_segments.as_deref().unwrap_or(&[]),
        );
        config.push(("command".to_string(), ConfigValue::String(command)));
        let mut args: Vec<ConfigValue> = Vec::new();
        for (index, segments) in arg_segments.iter().enumerate() {
            let value = encoder.encode(&McpImportPath::Args(index), segments);
            args.push(ConfigValue::String(value));
        }
        if !args.is_empty() {
            config.push(("args".to_string(), ConfigValue::Array(args)));
        }
        let mut env: Vec<(String, ConfigValue)> = Vec::new();
        for (key, segments) in &env_segments {
            let value = encoder.encode(&McpImportPath::Env(key.clone()), segments);
            env.push((key.clone(), ConfigValue::String(value)));
        }
        if !env.is_empty() {
            config.push(("env".to_string(), ConfigValue::Object(env)));
        }
        if let Some(cwd) = &cwd_segments {
            let value = encoder.encode(&McpImportPath::Cwd, cwd);
            config.push(("cwd".to_string(), ConfigValue::String(value)));
        }
    } else if http {
        let url = encoder.encode(&McpImportPath::Url, url_segments.as_deref().unwrap_or(&[]));
        config.push(("url".to_string(), ConfigValue::String(url)));
        let mut headers: Vec<(String, ConfigValue)> = Vec::new();
        for (key, segments) in &header_segments {
            let value = encoder.encode(&McpImportPath::Headers(key.clone()), segments);
            headers.push((key.clone(), ConfigValue::String(value)));
        }
        if !headers.is_empty() {
            config.push(("headers".to_string(), ConfigValue::Object(headers)));
        }
        let oauth = &oauth;
        let mut oauth_entries: Vec<(String, ConfigValue)> = Vec::new();
        for (field, segments) in [
            ("clientId", oauth.client_id.as_ref()),
            ("clientSecret", oauth.client_secret.as_ref()),
            ("clientName", oauth.client_name.as_ref()),
            ("callbackUrl", oauth.callback_url.as_ref()),
            ("scope", oauth.scope.as_ref()),
            (
                "authServerMetadataUrl",
                oauth.auth_server_metadata_url.as_ref(),
            ),
        ] {
            if let Some(segments) = segments {
                let value = encoder.encode(&McpImportPath::Oauth(oauth_field(field)), segments);
                oauth_entries.push((field.to_string(), ConfigValue::String(value)));
            }
        }
        if let Some(port) = oauth.callback_port {
            oauth_entries.push((
                "callbackPort".to_string(),
                ConfigValue::Number(port as f64),
            ));
        }
        if let Some(registration) = oauth.client_registration {
            oauth_entries.push((
                "clientRegistration".to_string(),
                ConfigValue::String(registration.to_string()),
            ));
        }
        if !oauth_entries.is_empty() {
            config.push(("oauth".to_string(), ConfigValue::Object(oauth_entries)));
        }
    } else {
        let mut note = McpImportNote::new("no-command-or-url");
        if let Some(name) = &name {
            note.params.push(("server".to_string(), name.clone()));
        }
        return Err(note);
    }
    if let Some(exposure) = exposure {
        config.push(("exposure".to_string(), ConfigValue::String(exposure.to_string())));
    }
    if let Some(tool_exposure) = &tool_exposure {
        config.push((
            "toolExposure".to_string(),
            ConfigValue::Object(
                tool_exposure
                    .iter()
                    .map(|(tool, exposure)| (tool.clone(), ConfigValue::String(exposure.to_string())))
                    .collect(),
            ),
        ));
    }
    if enabled == Some(false) {
        config.push(("enabled".to_string(), ConfigValue::Bool(false)));
    }
    if let Some(timeout) = timeout {
        config.push(("timeout".to_string(), ConfigValue::Number(timeout as f64)));
    }
    if let Some(protocol) = protocol {
        config.push(("protocol".to_string(), ConfigValue::String(protocol.to_string())));
    }
    if let Some(description) = &description {
        config.push(("description".to_string(), ConfigValue::String(description.clone())));
    }
    Ok(McpImportServer {
        name: name.unwrap_or_default(),
        original_name: encoder.draft.original_name.clone(),
        config: ConfigValue::Object(config),
        fields: std::mem::take(&mut encoder.fields),
        notes: encoder.draft.notes.clone(),
        source,
        raw_pi,
        scope_hint,
    })
}

/// The `oauth.*` key a field's value is written to.
fn oauth_field(name: &str) -> &'static str {
    match name {
        "clientId" => "clientId",
        "clientSecret" => "clientSecret",
        "clientName" => "clientName",
        "callbackUrl" => "callbackUrl",
        "scope" => "scope",
        "authServerMetadataUrl" => "authServerMetadataUrl",
        _ => "clientSecret",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cv(value: &str) -> ConfigValue {
        ConfigValue::String(value.to_string())
    }

    /// `Segment::cv()` is a method; the tests want the value.
    fn text_seg(text: &str) -> Segment {
        Segment::Text {
            text: text.to_string(),
        }
    }

    #[test]
    fn every_note_has_a_severity() {
        assert_eq!(MCP_IMPORT_NOTE_SEVERITY.len(), 84);
        assert_eq!(mcp_import_note_codes().len(), 84);
        assert_eq!(note_severity("empty-input"), Some("error"));
        assert_eq!(note_severity("no-command-or-url"), Some("error"));
        assert_eq!(note_severity("dropped-key"), Some("warning"));
        assert_eq!(note_severity("userinfo-moved-to-header"), Some("info"));
        assert_eq!(note_severity("no-such-note"), None);
        assert_eq!(mcp_import_note_codes()[0], "empty-input");
        assert_eq!(
            mcp_import_note_codes().last().copied(),
            Some("userinfo-moved-to-header")
        );
    }

    #[test]
    fn the_formats_are_the_sources() {
        assert_eq!(McpImportFormat::Url.as_str(), "url");
        assert_eq!(
            McpImportFormat::ClaudeMcpAddJson.as_str(),
            "claude-mcp-add-json"
        );
        assert_eq!(
            McpImportFormat::CopilotAppInstallLink.as_str(),
            "copilot-app-install-link"
        );
        assert_eq!(
            McpImportFieldReason::PlaceholderPath.as_str(),
            "placeholder-path"
        );
        assert_eq!(
            McpImportFieldReason::RegistryVariable.as_str(),
            "registry-variable"
        );
        assert_eq!(SHARED_REASONS.len(), 5);
    }

    #[test]
    fn a_value_is_split_as_the_source_meant_it() {
        let segments = parse_value("Bearer ${TOKEN}", UNION_GRAMMAR, true);
        assert_eq!(
            segments,
            vec![
                text_seg("Bearer "),
                Segment::Env {
                    name: "TOKEN".to_string(),
                    from: "${TOKEN}".to_string(),
                    fallback: None,
                    shell: false
                }
            ]
        );
        // A literal grammar keeps `${…}` as written.
        assert_eq!(
            parse_value("${TOKEN}", LITERAL_GRAMMAR, true),
            vec![text_seg("${TOKEN}")]
        );
        // `${NAME:-fallback}` carries the fallback.
        assert_eq!(
            parse_value("${TOKEN:-x}", UNION_GRAMMAR, true),
            vec![Segment::Env {
                name: "TOKEN".to_string(),
                from: "${TOKEN:-x}".to_string(),
                fallback: Some("x".to_string()),
                shell: false
            }]
        );
        // `$NAME` only in Gemini's grammar.
        assert_eq!(
            parse_value("$TOKEN", GEMINI_GRAMMAR, true),
            vec![Segment::Env {
                name: "TOKEN".to_string(),
                from: "$TOKEN".to_string(),
                fallback: None,
                shell: false
            }]
        );
        assert_eq!(
            parse_value("$TOKEN", UNION_GRAMMAR, true),
            vec![text_seg("$TOKEN")]
        );
        // `%NAME%` only where pi resolves the value.
        assert_eq!(
            parse_value("%TOKEN%", UNION_GRAMMAR, true),
            vec![Segment::Env {
                name: "TOKEN".to_string(),
                from: "%TOKEN%".to_string(),
                fallback: None,
                shell: false
            }]
        );
        assert_eq!(
            parse_value("%TOKEN%", UNION_GRAMMAR, false),
            vec![text_seg("%TOKEN%")]
        );
        // `{env:NAME}` and `{file:path}` (opencode).
        assert_eq!(
            parse_value("{env:TOKEN}", OPENCODE_GRAMMAR, true),
            vec![Segment::Env {
                name: "TOKEN".to_string(),
                from: "{env:TOKEN}".to_string(),
                fallback: None,
                shell: false
            }]
        );
        assert_eq!(
            parse_value("{file:/etc/key}", OPENCODE_GRAMMAR, true),
            vec![Segment::Unsupported {
                from: "{file:/etc/key}".to_string()
            }]
        );
        // VS Code's inputs and folders.
        assert_eq!(
            parse_value("${input:token}", UNION_GRAMMAR, true),
            vec![Segment::Input {
                id: "token".to_string(),
                from: "${input:token}".to_string()
            }]
        );
        assert_eq!(
            parse_value("${userHome}/x", UNION_GRAMMAR, false),
            vec![
                Segment::Home {
                    from: "${userHome}".to_string()
                },
                text_seg("/x")
            ]
        );
        assert_eq!(
            parse_value("${workspaceFolder}", UNION_GRAMMAR, false),
            vec![Segment::Workspace {
                from: "${workspaceFolder}".to_string()
            }]
        );
        assert_eq!(
            parse_value("a${pathSeparator}b", UNION_GRAMMAR, false),
            vec![text_seg("a/b")]
        );
        assert_eq!(
            parse_value("${command:pickFile}", UNION_GRAMMAR, false),
            vec![Segment::Unsupported {
                from: "${command:pickFile}".to_string()
            }]
        );
    }

    #[test]
    fn literal_text_is_escaped_as_pi_stores_it() {
        assert_eq!(escape_config_value("a$b", true), "a$$b");
        assert_eq!(escape_config_value("!date", true), "$!date");
        assert_eq!(escape_config_value("!date", false), "!date");
        assert_eq!(escape_config_value("plain", true), "plain");
        assert!(is_command_config_value("!date"));
        assert!(!is_command_config_value("date"));
        assert_eq!(seal_pi_text("a$"), "a$$");
        assert_eq!(seal_pi_text("a$$"), "a$$");
        assert_eq!(seal_pi_text("a"), "a");
    }

    #[test]
    fn the_variables_of_a_resolved_value_are_the_sdks() {
        assert_eq!(
            config_value_env_var_names("${A}-$B"),
            vec!["A".to_string(), "B".to_string()]
        );
        assert_eq!(config_value_env_var_names("$$A"), Vec::<String>::new());
        assert_eq!(config_value_env_var_names("$!A"), Vec::<String>::new());
        assert_eq!(config_value_env_var_names("!${A}"), Vec::<String>::new());
        assert_eq!(
            config_value_env_var_names("${A}${A}"),
            vec!["A".to_string()]
        );
        assert_eq!(config_value_env_var_names("${1BAD}"), Vec::<String>::new());
    }

    #[test]
    fn placeholders_are_found_in_a_literal() {
        assert!(is_whole_placeholder("..."));
        assert!(is_whole_placeholder("xxx"));
        assert!(is_whole_placeholder("[your key]"));
        assert!(is_whole_placeholder("changeme"));
        assert!(!is_whole_placeholder("your-token"));
        assert_eq!(placeholder_spans("YOUR_TOKEN"), vec![(0, 10)]);
        assert_eq!(placeholder_spans("api_key_here"), vec![(0, 12)]);
        assert_eq!(placeholder_spans("<api-key>"), vec![(0, 9)]);
        assert_eq!(placeholder_spans("{{KEY}}"), vec![(0, 7)]);
        assert_eq!(placeholder_spans("MY_GITHUB_PAT"), vec![(0, 13)]);
        assert_eq!(placeholder_spans("ghp_xxxxx"), vec![(0, 9)]);
        assert_eq!(placeholder_spans("xxxxxx"), vec![(0, 6)]);
        assert_eq!(placeholder_spans("Bearer YOUR_TOKEN"), vec![(7, 17)]);
        let mut draft = ServerDraft::new(McpImportFormat::McpServersJson, false);
        draft.transport = Some("http");
        draft.url = Some(vec![Segment::Text { text: "https://x.invalid/mcp".to_string() }]);
        let parse = |_: &str| Err("no JSON".to_string());
        let mut encoder = Encoder::new(&mut draft, &parse);
        let value = encoder.encode(
            &McpImportPath::Headers("X-Key".to_string()),
            &[Segment::Text { text: "Bearer YOUR_TOKEN".to_string() }],
        );
        println!("value={value:?} fields={:?}", encoder.fields);
        assert!(!encoder.fields.is_empty());
        assert!(placeholder_spans("plain-value").is_empty());
        assert!(
            placeholder_spans("@scope/your-thing").is_empty(),
            "a package scope is not a placeholder"
        );
        assert!(is_placeholder_path("/path/to/dir"));
        assert!(is_placeholder_path("C:\\Users\\username\\mcp"));
        assert!(is_placeholder_path("/home/your-name/x"));
        assert!(!is_placeholder_path("/home/me/x"));
        assert!(!is_placeholder_path("/usr/local/bin"));
    }

    #[test]
    fn a_path_has_a_key_a_label_and_a_rule() {
        assert_eq!(path_key(&McpImportPath::Env("A".to_string())), "env\0A");
        assert_eq!(path_key(&McpImportPath::Args(2)), "args\02");
        assert_eq!(path_label(&McpImportPath::Args(2)), "args[2]");
        assert_eq!(
            path_label(&McpImportPath::Headers("Authorization".to_string())),
            "headers.Authorization"
        );
        assert_eq!(
            path_label(&McpImportPath::Oauth("clientSecret")),
            "oauth.clientSecret"
        );
        assert!(is_resolved_path(&McpImportPath::Env("A".to_string())));
        assert!(is_resolved_path(&McpImportPath::Oauth("clientSecret")));
        assert!(!is_resolved_path(&McpImportPath::Oauth("scope")));
        assert!(!is_resolved_path(&McpImportPath::Url));
        assert!(expands_home(&McpImportPath::Cwd));
        assert!(!expands_home(&McpImportPath::Url));
        assert_eq!(HOME_VARIABLES, ["HOME", "USERPROFILE"]);
    }

    #[test]
    fn a_draft_notes_a_code_once() {
        let mut draft = ServerDraft::new(McpImportFormat::Url, false);
        draft.note_plain("insecure-http");
        draft.note_plain("insecure-http");
        assert_eq!(draft.notes.len(), 1);
        draft.note("dropped-key", &[("key", "transport".to_string())]);
        draft.note("dropped-key", &[("key", "transport".to_string())]);
        assert_eq!(draft.notes.len(), 2);
        draft.note("dropped-key", &[("key", "other".to_string())]);
        assert_eq!(draft.notes.len(), 3);
        assert_eq!(
            draft.notes[1],
            McpImportNote::new("dropped-key").with("key", "transport")
        );
        assert_eq!(preview_text(&source_text("npx x", false)), "npx x");
        assert_eq!(source_text("", true), Vec::<Segment>::new());
        assert_eq!(
            source_text("${A}", true),
            vec![Segment::Pi {
                text: "${A}".to_string()
            }]
        );
    }

    #[test]
    fn userinfo_moves_into_an_authorization_header() {
        assert_eq!(
            split_url_userinfo("https://user:pass@example.com/mcp"),
            Some((
                "https://example.com/mcp".to_string(),
                format!("Basic {}", base64("user:pass"))
            ))
        );
        assert_eq!(split_url_userinfo("https://example.com/mcp"), None);
        assert_eq!(split_url_userinfo("not a url"), None);
        assert_eq!(base64("user:pass"), "dXNlcjpwYXNz");
        let mut draft = ServerDraft::new(McpImportFormat::Url, false);
        set_literal_url(&mut draft, "https://user:pass@example.com/mcp", false);
        assert_eq!(
            preview_text(draft.url.as_ref().unwrap()),
            "https://example.com/mcp"
        );
        assert_eq!(draft.headers[0].0, "Authorization");
        assert_eq!(draft.notes[0].code, "userinfo-moved-to-header");
        let mut plain = ServerDraft::new(McpImportFormat::Url, false);
        set_literal_url(&mut plain, "https://user:pass@example.com/mcp", true);
        assert_eq!(
            preview_text(plain.url.as_ref().unwrap()),
            "https://user:pass@example.com/mcp",
            "an Authorization header already there keeps the URL as written"
        );
    }

    #[test]
    fn a_server_name_is_sanitized_and_made_unique() {
        assert_eq!(sanitize_server_name("My Server!"), "My-Server");
        assert_eq!(sanitize_server_name("  --a--b--  "), "a-b");
        assert_eq!(sanitize_server_name("ünïcode"), "unicode");
        assert_eq!(sanitize_server_name("!!!"), "");
        assert_eq!(sanitize_server_name(&"a".repeat(60)).len(), 48);
        assert!(is_valid_server_name("a-b_c"));
        assert!(!is_valid_server_name("a b"));
        assert!(!is_valid_server_name(""));
        assert_eq!(suggest_free_name("docs", &[]), "docs");
        assert_eq!(suggest_free_name("docs", &["docs".to_string()]), "docs-2");
        assert_eq!(
            suggest_free_name("docs", &["docs".to_string(), "docs-2".to_string()]),
            "docs-3"
        );
    }

    #[test]
    fn a_name_is_derived_from_the_package_or_the_url() {
        assert_eq!(
            name_from_package("@modelcontextprotocol/server-filesystem"),
            "filesystem"
        );
        assert_eq!(name_from_package("@playwright/mcp@latest"), "playwright");
        assert_eq!(name_from_package("mcp-server-git"), "git");
        assert_eq!(name_from_package("context7-mcp"), "context7");
        assert_eq!(name_from_package("@scope/mcp-server"), "scope");
        assert_eq!(name_from_url("https://mcp.notion.com/mcp"), "notion");
        assert_eq!(name_from_url("https://api.example.com/x"), "example");
        assert_eq!(name_from_url("http://localhost:3000/mcp"), "local");
        assert_eq!(name_from_url("http://127.0.0.1/mcp"), "local");
        assert_eq!(name_from_url("https://192.168.0.1/mcp"), "");
        assert_eq!(name_from_url("nope"), "");
        assert_eq!(
            name_from_command(
                "npx",
                &[
                    "-y".to_string(),
                    "@modelcontextprotocol/server-git".to_string()
                ]
            ),
            "git"
        );
        assert_eq!(
            name_from_command("uvx", &["mcp-server-time".to_string()]),
            "time"
        );
        assert_eq!(
            name_from_command(
                "docker",
                &[
                    "run".to_string(),
                    "-i".to_string(),
                    "--rm".to_string(),
                    "ghcr.io/x/weather-mcp:1".to_string()
                ]
            ),
            "weather"
        );
        assert_eq!(
            name_from_command("python", &["-m".to_string(), "mcp_server_git".to_string()]),
            "git"
        );
        assert_eq!(
            name_from_command("node", &["/opt/weather/build/index.js".to_string()]),
            "weather"
        );
        assert_eq!(
            name_from_command("node", &["server.py".to_string()]),
            "",
            "`server` says nothing about the server"
        );
        assert_eq!(name_from_command("/usr/bin/my_server", &[]), "my");
        assert_eq!(
            first_operand(&["-x".to_string(), "y".to_string()], &[]),
            Some("y".to_string())
        );
        assert_eq!(
            first_operand(
                &["-e".to_string(), "K=V".to_string(), "img".to_string()],
                &["-e"]
            ),
            Some("img".to_string())
        );
    }

    #[test]
    fn a_timeout_is_rounded_clamped_and_noted() {
        let mut draft = ServerDraft::new(McpImportFormat::Url, false);
        timeout_from_milliseconds(&mut draft, Some(1500.0));
        assert_eq!(draft.timeout, Some(2));
        assert_eq!(draft.notes[0].code, "timeout-converted");
        let mut draft = ServerDraft::new(McpImportFormat::Url, false);
        timeout_from_seconds(&mut draft, Some(90.0));
        assert_eq!(draft.timeout, Some(90));
        let mut draft = ServerDraft::new(McpImportFormat::Url, false);
        timeout_from_seconds(&mut draft, Some(9000.0));
        assert_eq!(draft.timeout, Some(3600));
        assert_eq!(draft.notes[0].code, "timeout-clamped");
        let mut draft = ServerDraft::new(McpImportFormat::Url, false);
        timeout_from_seconds(&mut draft, Some(0.0));
        assert_eq!(draft.timeout, None);
        assert_eq!(draft.notes[0].code, "timeout-dropped");
        let mut draft = ServerDraft::new(McpImportFormat::Url, false);
        timeout_guessing_unit(&mut draft, Some(5000.0));
        assert_eq!(draft.timeout, Some(5));
        assert_eq!(draft.notes[0].code, "timeout-unit-guessed");
        let mut draft = ServerDraft::new(McpImportFormat::Url, false);
        timeout_guessing_unit(&mut draft, Some(30.0));
        assert_eq!(draft.timeout, Some(30));
    }

    #[test]
    fn an_exposure_and_its_alias() {
        assert_eq!(MCP_EXPOSURES.len(), 4);
        assert!(is_mcp_exposure(Some("direct")));
        assert!(!is_mcp_exposure(Some("codemode-deferred")));
        assert_eq!(
            resolve_mcp_exposure(Some("codemode-deferred")),
            Some("codemode")
        );
        assert_eq!(resolve_mcp_exposure(Some("hidden")), Some("hidden"));
        assert_eq!(resolve_mcp_exposure(Some("other")), None);
        assert!(is_loopback_redirect_uri("http://localhost:3000/callback"));
        assert!(!is_loopback_redirect_uri(
            "http://localhost:3000/callback?x=1"
        ));
        assert!(!is_loopback_redirect_uri("https://example.com/callback"));
        assert!(is_metadata_url(Some("https://example.com/.well-known/x")));
        assert!(is_metadata_url(Some("http://127.0.0.1:3000/meta")));
        assert!(!is_metadata_url(Some("http://example.com/meta")));
    }

    #[test]
    fn the_validator_refuses_what_the_sdk_refuses() {
        let stdio = ConfigValue::object(vec![
            ("command", cv("npx")),
            ("args", ConfigValue::Array(vec![cv("-y")])),
        ]);
        assert_eq!(validation_problem("docs", &stdio), None);
        assert_eq!(
            validation_problem("bad name", &stdio),
            Some((
                "name".to_string(),
                vec![("name".to_string(), "bad name".to_string())]
            ))
        );
        assert_eq!(
            validation_problem("docs", &ConfigValue::Array(vec![])),
            Some(("not-an-object".to_string(), Vec::new()))
        );
        let sse = ConfigValue::object(vec![("type", cv("sse")), ("url", cv("https://x"))]);
        assert_eq!(
            validation_problem("docs", &sse).map(|problem| problem.0),
            Some("sse".to_string())
        );
        let bad_url = ConfigValue::object(vec![("url", cv("ftp://x"))]);
        assert_eq!(
            validation_problem("docs", &bad_url).map(|problem| problem.0),
            Some("url".to_string())
        );
        let empty = ConfigValue::Object(vec![]);
        assert_eq!(
            validation_problem("docs", &empty).map(|problem| problem.0),
            Some("no-command-or-url".to_string())
        );
        let bad_exposure =
            ConfigValue::object(vec![("url", cv("https://x")), ("exposure", cv("nope"))]);
        assert_eq!(
            validation_problem("docs", &bad_exposure).map(|problem| problem.0),
            Some("exposure".to_string())
        );
        let bad_auth = ConfigValue::object(vec![
            ("url", cv("http://example.com/mcp")),
            (
                "auth",
                ConfigValue::object(vec![("provider", cv("openai"))]),
            ),
        ]);
        assert_eq!(
            validation_problem("docs", &bad_auth).map(|problem| problem.0),
            Some("auth-url".to_string())
        );
        let bad_args = ConfigValue::object(vec![
            ("command", cv("npx")),
            ("args", ConfigValue::Array(vec![ConfigValue::Number(1.0)])),
        ]);
        assert_eq!(
            validation_problem("docs", &bad_args).map(|problem| problem.0),
            Some("args".to_string())
        );
        let oauth = ConfigValue::object(vec![
            ("url", cv("https://x")),
            (
                "oauth",
                ConfigValue::object(vec![("callbackPort", ConfigValue::Number(0.0))]),
            ),
        ]);
        assert_eq!(
            validation_problem("docs", &oauth),
            Some((
                "callback-port".to_string(),
                vec![("value".to_string(), "0".to_string())]
            ))
        );
        let cimd = ConfigValue::object(vec![
            ("url", cv("https://x")),
            (
                "oauth",
                ConfigValue::object(vec![
                    ("clientRegistration", cv("cimd")),
                    ("clientId", cv("abc")),
                ]),
            ),
        ]);
        assert_eq!(
            validation_problem("docs", &cimd).map(|problem| problem.0),
            Some("oauth-client-registration-client".to_string())
        );
    }
}

#[cfg(test)]
mod encoder_tests {
    use super::*;

    fn text(value: &str) -> Segment {
        Segment::Text {
            text: value.to_string(),
        }
    }

    fn env(name: &str) -> Segment {
        Segment::Env {
            name: name.to_string(),
            from: format!("${{{name}}}"),
            fallback: None,
            shell: false,
        }
    }

    /// `JSON.parse` of the source: no JSON here, so a JSON argument is never a secret.
    fn no_json(_text: &str) -> Result<ConfigValue, String> {
        Err("no JSON".to_string())
    }

    fn field<'a>(server: &'a McpImportServer, id: &str) -> &'a McpImportField {
        server
            .fields
            .iter()
            .find(|field| field.id == id)
            .unwrap_or_else(|| panic!("no field {id} in {:?}", server.fields))
    }

    fn config_value<'a>(config: &'a ConfigValue, path: &[&str]) -> &'a ConfigValue {
        let mut current = config;
        for key in path {
            current = current
                .get(key)
                .unwrap_or_else(|| panic!("no {key} in {config:?}"));
        }
        current
    }

    #[test]
    fn a_stdio_draft_becomes_a_config_in_its_own_order() {
        let mut draft = ServerDraft::new(McpImportFormat::CommandLine, false);
        draft.name = Some("git".to_string());
        draft.transport = Some("stdio");
        draft.command = Some(vec![text("npx")]);
        draft.args = vec![vec![text("-y")], vec![text("@scope/server-git")]];
        draft.env = vec![("TOKEN".to_string(), vec![env("TOKEN")])];
        draft.cwd = Some(vec![text("/repo")]);
        let server = finish_draft(draft, &no_json).unwrap();
        assert_eq!(server.name, "git");
        assert_eq!(server.source, McpImportFormat::CommandLine);
        let keys: Vec<String> = server.config.entries().into_iter().map(|(key, _)| key).collect();
        assert_eq!(keys, ["command", "args", "env", "cwd"]);
        assert_eq!(
            config_value(&server.config, &["command"]).as_str(),
            Some("npx")
        );
        assert_eq!(
            config_value(&server.config, &["env", "TOKEN"]).as_str(),
            Some("${TOKEN}")
        );
        assert!(server.fields.is_empty(), "nothing left to fill in");
    }

    #[test]
    fn a_literal_in_a_resolved_value_is_escaped() {
        let mut draft = ServerDraft::new(McpImportFormat::McpServersJson, false);
        draft.name = Some("docs".to_string());
        draft.transport = Some("http");
        draft.url = Some(vec![text("https://example.com/mcp")]);
        draft.headers = vec![("X-Key".to_string(), vec![text("a$b")])];
        let server = finish_draft(draft, &no_json).unwrap();
        assert_eq!(
            config_value(&server.config, &["headers", "X-Key"]).as_str(),
            Some("a$$b"),
            "pi would have read `$b` as a variable"
        );
        let codes: Vec<String> = server.notes.iter().map(|note| note.code.clone()).collect();
        assert_eq!(codes, ["bare-dollar-literal", "escaped-value"]);
        assert_eq!(
            server.notes[1].params,
            vec![("field".to_string(), "headers.X-Key".to_string())]
        );
    }

    #[test]
    fn a_placeholder_becomes_a_field_the_user_fills_in() {
        let mut draft = ServerDraft::new(McpImportFormat::McpServersJson, false);
        draft.name = Some("docs".to_string());
        draft.transport = Some("http");
        draft.url = Some(vec![text("https://example.com/mcp")]);
        draft.headers = vec![(
            "X-Key".to_string(),
            vec![text("Bearer YOUR_TOKEN")],
        )];
        let server = finish_draft(draft, &no_json).unwrap();
        assert_eq!(
            config_value(&server.config, &["headers", "X-Key"]).as_str(),
            Some("Bearer YOUR_TOKEN"),
            "the preview holds the placeholder"
        );
        let key = field(&server, "headers.X-Key");
        assert_eq!(key.kind, "password", "a header named X-Key holds a credential");
        assert_eq!(key.reason, McpImportFieldReason::Placeholder);
        assert_eq!(key.placeholder.as_deref(), Some("YOUR_TOKEN"));
        assert_eq!(key.label, "X-Key");
        assert_eq!(
            key.targets[0].parts,
            vec![
                TargetPart::Text("Bearer ".to_string()),
                TargetPart::Field("headers.X-Key".to_string())
            ]
        );
    }

    #[test]
    fn a_placeholder_path_keeps_its_prefix() {
        let mut draft = ServerDraft::new(McpImportFormat::CommandLine, false);
        draft.name = Some("fs".to_string());
        draft.transport = Some("stdio");
        draft.command = Some(vec![text("npx")]);
        draft.args = vec![vec![text("--root=/path/to/dir")]];
        let server = finish_draft(draft, &no_json).unwrap();
        match config_value(&server.config, &["args"]) {
            ConfigValue::Array(args) => assert_eq!(args.len(), 1, "one argument"),
            other => panic!("args is {other:?}"),
        }
        let argument = field(&server, "args[0]");
        assert_eq!(argument.reason, McpImportFieldReason::PlaceholderPath);
        assert_eq!(argument.placeholder.as_deref(), Some("/path/to/dir"));
        assert_eq!(
            argument.targets[0].parts,
            vec![
                TargetPart::Text("--root=".to_string()),
                TargetPart::Field("args[0]".to_string())
            ]
        );
    }

    #[test]
    fn a_url_placeholder_is_encoded_for_the_url() {
        let mut draft = ServerDraft::new(McpImportFormat::McpServersJson, false);
        draft.name = Some("docs".to_string());
        draft.transport = Some("http");
        draft.url = Some(vec![text("https://example.com/mcp?key=<your key>")]);
        let server = finish_draft(draft, &no_json).unwrap();
        let url = field(&server, "url");
        assert_eq!(
            url.targets[0].encoding,
            Some("uri-component"),
            "the placeholder is in the URL's query"
        );
        assert_eq!(url.placeholder.as_deref(), Some("<your key>"));
    }

    #[test]
    fn a_pi_command_value_is_kept_as_a_command() {
        let mut draft = ServerDraft::new(McpImportFormat::PiMcpAdd, true);
        draft.name = Some("clock".to_string());
        draft.transport = Some("http");
        draft.url = Some(vec![text("https://example.com/mcp")]);
        draft.headers = vec![("X-Now".to_string(), vec![Segment::Pi {
            text: "!date".to_string(),
        }])];
        let server = finish_draft(draft, &no_json).unwrap();
        assert_eq!(
            config_value(&server.config, &["headers", "X-Now"]).as_str(),
            Some("!date"),
            "pi runs it at every connection"
        );
        assert_eq!(server.notes[0].code, "shell-command-value");
        assert_eq!(server.raw_pi, true);
    }

    #[test]
    fn the_options_both_transports_share_are_written() {
        let mut draft = ServerDraft::new(McpImportFormat::McpServersJson, false);
        draft.name = Some("docs".to_string());
        draft.transport = Some("http");
        draft.url = Some(vec![text("https://example.com/mcp")]);
        draft.exposure = Some("hidden");
        draft.tool_exposure = Some(vec![("search".to_string(), "direct")]);
        draft.enabled = Some(false);
        draft.timeout = Some(30);
        draft.protocol = Some("2026-07-28");
        draft.description = Some("the docs".to_string());
        draft.oauth.callback_port = Some(8080);
        draft.oauth.client_registration = Some("cimd");
        let server = finish_draft(draft, &no_json).unwrap();
        let keys: Vec<String> = server.config.entries().into_iter().map(|(key, _)| key).collect();
        assert_eq!(
            keys,
            [
                "url",
                "oauth",
                "exposure",
                "toolExposure",
                "enabled",
                "timeout",
                "protocol",
                "description"
            ]
        );
        assert_eq!(
            config_value(&server.config, &["enabled"]),
            &ConfigValue::Bool(false)
        );
        assert_eq!(
            config_value(&server.config, &["timeout"]),
            &ConfigValue::Number(30.0)
        );
        assert_eq!(
            config_value(&server.config, &["oauth", "callbackPort"]),
            &ConfigValue::Number(8080.0)
        );
        assert_eq!(
            config_value(&server.config, &["oauth", "clientRegistration"]).as_str(),
            Some("cimd")
        );
        assert_eq!(
            config_value(&server.config, &["toolExposure", "search"]).as_str(),
            Some("direct")
        );
    }

    #[test]
    fn a_draft_without_a_command_or_url_is_a_note() {
        let mut draft = ServerDraft::new(McpImportFormat::Url, false);
        draft.name = Some("docs".to_string());
        draft.transport = Some("stdio");
        let note = finish_draft(draft, &no_json).unwrap_err();
        assert_eq!(note.code, "no-command-or-url");
        assert_eq!(note.params, vec![("server".to_string(), "docs".to_string())]);
        let draft = ServerDraft::new(McpImportFormat::Url, false);
        let note = finish_draft(draft, &no_json).unwrap_err();
        assert_eq!(note.code, "no-command-or-url");
        assert!(note.params.is_empty(), "an unnamed draft names no server");
    }

    #[test]
    fn a_bare_dollar_in_literal_text_is_noted() {
        let mut draft = ServerDraft::new(McpImportFormat::McpServersJson, false);
        draft.name = Some("docs".to_string());
        draft.transport = Some("stdio");
        draft.command = Some(vec![text("npx")]);
        draft.env = vec![("MODE".to_string(), vec![text("a$MODE")])];
        let server = finish_draft(draft, &no_json).unwrap();
        let codes: Vec<String> = server.notes.iter().map(|note| note.code.clone()).collect();
        assert_eq!(codes, ["bare-dollar-literal", "escaped-value"]);
        assert_eq!(
            config_value(&server.config, &["env", "MODE"]).as_str(),
            Some("a$$MODE")
        );
    }

    #[test]
    fn the_url_helpers_read_their_components() {
        assert_eq!(
            argument_assignment_prefix("--root=/x"),
            "--root=".to_string()
        );
        assert_eq!(argument_assignment_prefix("ROOT=/x"), "ROOT=".to_string());
        assert_eq!(argument_assignment_prefix("--root"), String::new());
        assert_eq!(argument_assignment_prefix("a=b"), "a=".to_string());
        assert_eq!(argument_assignment_prefix("a.b=c"), String::new());
        assert!(is_in_url_component("https://example.com/mcp", 22));
        assert!(!is_in_url_component("https://example.com/mcp", 8));
        assert!(is_secret_query_parameter("token"));
        assert!(!is_secret_query_parameter("page"));
        assert!(flag_takes_secret("--token", &no_json));
        assert!(!flag_takes_secret("--limit", &no_json));
        assert_eq!(bare_dollar_name("a$MODE"), Some("MODE".to_string()));
        assert_eq!(bare_dollar_name("a$$MODE"), None);
        assert_eq!(
            pi_reference_spans("x${A}y${B:-c}"),
            vec![(1, 5), (6, 13)]
        );
        assert_eq!(
            placeholder_label(&McpImportPath::Env("KEY".to_string()), "YOUR_KEY"),
            "KEY"
        );
        assert_eq!(
            placeholder_label(&McpImportPath::Url, "<your host>"),
            "your host"
        );
        assert_eq!(
            secret_query_parameter("https://h.invalid/?key="),
            Some("key".to_string())
        );
        assert_eq!(secret_query_parameter("https://h.invalid/"), None);
    }
}


#[cfg(test)]
mod mcp_import_core_depth_tests {
    use super::*;

    #[test]
    fn values_keep_pi_references_for_the_selected_grammar() {
        let segments = parse_value("Bearer ${TOKEN}", LITERAL_GRAMMAR, true);
        assert_eq!(preview_text(&segments), "Bearer ${TOKEN}");
        let union = parse_value("${TOKEN}", UNION_GRAMMAR, true);
        assert_eq!(preview_text(&union), "${TOKEN}");
        let gemini = parse_value("$TOKEN", GEMINI_GRAMMAR, true);
        assert_eq!(preview_text(&gemini), "$TOKEN");
        assert_eq!(preview_text(&parse_value("$TOKEN", UNION_GRAMMAR, true)), "$TOKEN");
    }

    #[test]
    fn literal_escaping_prevents_accidental_shell_and_references() {
        assert_eq!(escape_config_value("a$b", false), "a$$b");
        assert_eq!(escape_config_value("!run", true), "$!run");
        assert_eq!(escape_config_value("!run", false), "!run");
        assert!(is_command_config_value("!run"));
        assert!(!is_command_config_value("$!run"));
        assert_eq!(seal_pi_text("cost$"), "cost$$");
        assert_eq!(seal_pi_text("cost$$"), "cost$$");
        assert_eq!(
            config_value_env_var_names("Bearer ${TOKEN} and $OTHER"),
            vec!["TOKEN".to_string(), "OTHER".to_string()]
        );
    }

    #[test]
    fn placeholders_and_authorization_schemes_follow_the_source() {
        assert!(is_whole_placeholder("TODO"));
        assert!(is_whole_placeholder("****"));
        assert!(is_whole_placeholder("[your-key]"));
        assert!(!is_whole_placeholder("hello"));
        assert_eq!(
            auth_scheme_value("Bearer   abc"),
            Some(("Bearer".to_string(), "abc".to_string()))
        );
        assert_eq!(
            auth_scheme_value("api-key: x"),
            None
        );
        assert_eq!(placeholder_spans("a <b> c"), vec![(2, 5)]);
        assert!(!is_placeholder_path("normal"));
    }

    #[test]
    fn names_are_validated_sanitized_and_made_unique() {
        assert!(is_valid_server_name("docs-1_ok"));
        assert!(!is_valid_server_name("bad name"));
        assert!(!is_valid_server_name(""));
        assert_eq!(sanitize_server_name(" My Server! "), "My-Server");
        assert_eq!(sanitize_server_name("café mcp"), "cafe-mcp");
        assert_eq!(
            suggest_free_name("docs", &["docs".to_string(), "docs-2".to_string()]),
            "docs-3"
        );
        assert_eq!(suggest_free_name("docs", &[]), "docs");
    }

    #[test]
    fn numbers_urls_and_name_helpers_match_the_source() {
        assert_eq!(format_number(2.0), "2");
        assert_eq!(format_number(1.5), "1.5");
        let parsed = parse_url("https://example.test:8443/a?b=1#x").unwrap();
        assert_eq!(parsed.scheme, "https");
        assert_eq!(parsed.hostname, "example.test");
        assert_eq!(parsed.port, "8443");
        assert_eq!(parsed.pathname, "/a");
        assert_eq!(parsed.search, "?b=1");
        assert_eq!(parsed.hash, "#x");
        assert_eq!(url_to_string(&parsed), "https://example.test:8443/a?b=1#x");
        assert_eq!(name_from_package("@scope/pkg"), "pkg");
        assert_eq!(name_from_script("/tmp/run-server.js"), "run-server");
    }
}
