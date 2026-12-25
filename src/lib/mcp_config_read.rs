//! Translated from pi-web `lib/mcp-config-read.ts`: what Settings › MCP and the trust dialog
//! list (ADR 0006) — the entries of the global `mcp.json` and of a project's `.pi/mcp.json`,
//! read from the files only.
//!
//! Nothing here spawns a process, opens a connection, or resolves a value — no `${VAR}` is
//! expanded and no `!command` runs — so it never calls the SDK's transport, its value
//! resolvers, `oauthSettings()`, or its OAuth credential store, which creates `mcp-auth.json`
//! and a lock just to read it.
//!
//! The SDK's `loadMcpConfig()` cannot serve: it reads the project file only once the project
//! is trusted, and merges by name, so a project entry hides the global one it replaces. Each
//! file is read and parsed here as the SDK reads it, and each entry checked with the SDK's own
//! validator. A project entry without `command`, `url` or `type` is an override of the global
//! server of its name (pi 1.0.1), listed as the global server with its changes.
//!
//! TODO(untranslated): `node:fs` (`openSync`/`fstatSync`/`readSync`/`realpathSync`/`lstatSync`)
//! — the file system arrives as metadata and callbacks (`FileMeta`, `FileSystem`).
//! TODO(untranslated): `JSON.parse` — the crate has no JSON parser, so the parsed document is
//! passed in (`parse_config_text` takes the parse).
//! TODO(untranslated): `lib/codemode-settings.ts`, `lib/mcp-status.ts`, `lib/mcp-sign-out.ts`
//! and `lib/mcp-secrets.ts` — the Code mode block of the overview, the recorded statuses, the
//! OAuth store keys and the masking rules come in as inputs (`McpCodemodeInput`,
//! `auth_state`, `maskers`).

use crate::lib::builtin_extensions::{is_mcp_disabled_by_operator, MCP_DISABLE_VARIABLE};
use crate::lib::mcp_config_key::{canonical_json_at_root, mcp_entry_config_key};
use crate::lib::mcp_config_values::{
    find_web_password_field, resolved_config_values, ConfigValue, McpConfigFieldRef,
    McpConfigValueParsers, WEB_PASSWORD_VARIABLE,
};
use crate::lib::mcp_override::{is_mcp_override_entry, mcp_override_refusal, MCP_OVERRIDE_KEYS};
use crate::lib::mcp_status::McpServerStatus;

pub const MODULE: &str = "lib/mcp-config-read.ts";

/// The SDK's `CONFIG_DIR_NAME`: a project's files live in `.pi/`.
pub const CONFIG_DIR_NAME: &str = ".pi";

/// The largest project file that is parsed; it comes from a repository nobody may have trusted.
pub const PROJECT_MCP_CONFIG_MAX_BYTES: u64 = 1024 * 1024;

/// The most servers a project file may declare to be listed. A repository's file of 1 MiB
/// holds tens of thousands of names, each of which would be validated, hashed and sent to the
/// panel (tens of megabytes) and to the trust dialog; past this the file is reported as a
/// problem instead, as one over 1 MiB is.
pub const MCP_PROJECT_MAX_SERVERS: usize = 200;

pub fn global_mcp_config_path(agent_dir: &str) -> String {
    format!("{}/mcp.json", agent_dir.trim_end_matches('/'))
}

pub fn project_mcp_config_path(cwd: &str) -> String {
    format!("{}/{}/mcp.json", cwd.trim_end_matches('/'), CONFIG_DIR_NAME)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum McpScope {
    Global,
    Project,
}

impl McpScope {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Global => "global",
            Self::Project => "project",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileProblemReason {
    NotAFile,
    TooLarge,
    Unreadable,
    LinkDangling,
    LinkOutside,
    Unparsable,
    InvalidShape,
    TooManyServers,
    AutoEnableCodemodeInvalid,
    /// Not a file problem: the file does not define the server a route named.
    ServerMissing,
}

impl FileProblemReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NotAFile => "not-a-file",
            Self::TooLarge => "too-large",
            Self::Unreadable => "unreadable",
            Self::LinkDangling => "link-dangling",
            Self::LinkOutside => "link-outside",
            Self::Unparsable => "unparsable",
            Self::InvalidShape => "invalid-shape",
            Self::TooManyServers => "too-many-servers",
            Self::AutoEnableCodemodeInvalid => "auto-enable-codemode-invalid",
            Self::ServerMissing => "server-missing",
        }
    }

    /// A problem other than `auto-enable-codemode-invalid` means no server of the file is
    /// listed.
    pub fn blocks_listing(self) -> bool {
        self != Self::AutoEnableCodemodeInvalid
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpConfigFileProblem {
    pub reason: FileProblemReason,
    pub error: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpConfigFileInfo {
    pub scope: McpScope,
    /// `<agent-dir>/mcp.json` or `<cwd>/.pi/mcp.json`, as the SDK names it.
    pub path: String,
    /// Where the path leads when it, or a folder above it, is a symbolic link.
    pub real_path: Option<String>,
    pub exists: bool,
    pub problems: Vec<McpConfigFileProblem>,
    pub auto_enable_codemode: Option<bool>,
}

impl McpConfigFileInfo {
    pub fn new(scope: McpScope, path: String) -> Self {
        Self {
            scope,
            path,
            real_path: None,
            exists: false,
            problems: Vec::new(),
            auto_enable_codemode: None,
        }
    }

    fn problem(&mut self, reason: FileProblemReason, error: &str) {
        self.problems.push(McpConfigFileProblem {
            reason,
            error: error.to_string(),
        });
    }

    pub fn blocks_listing(&self) -> bool {
        self.problems
            .iter()
            .any(|problem| problem.reason.blocks_listing())
    }
}

/// What reading a resolved path gave: the text and the file's permission bits, or why it was
/// not read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResolvedConfigFileRead {
    Ok {
        text: String,
        mode: u32,
    },
    Err {
        reason: FileProblemReason,
        error: String,
        code: Option<String>,
    },
}

/// What the file system said about a resolved path before it was read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileMeta {
    pub is_file: bool,
    pub size: u64,
    pub mode: u32,
}

/// Read the file at `real_path`, which has no link left in it: opened once without following a
/// link swapped in since and without blocking on a FIFO, then checked through what was opened.
/// A FIFO or a device is never read. The `mcp.json` writer reads through this too.
///
/// `read` gets a byte count and returns at most that many bytes, `None` when the read failed.
pub fn read_resolved_config_file(
    meta: &FileMeta,
    max_bytes: Option<u64>,
    read: impl FnOnce(u64) -> Option<Vec<u8>>,
) -> ResolvedConfigFileRead {
    let mode = meta.mode & 0o777;
    if !meta.is_file {
        return ResolvedConfigFileRead::Err {
            reason: FileProblemReason::NotAFile,
            error: "not a regular file".to_string(),
            code: None,
        };
    }
    match max_bytes {
        None => match read(meta.size) {
            Some(bytes) => ResolvedConfigFileRead::Ok {
                text: String::from_utf8_lossy(&bytes).into_owned(),
                mode,
            },
            None => ResolvedConfigFileRead::Err {
                reason: FileProblemReason::Unreadable,
                error: "read failed".to_string(),
                code: None,
            },
        },
        Some(max) => {
            if meta.size > max {
                return ResolvedConfigFileRead::Err {
                    reason: FileProblemReason::TooLarge,
                    error: format!("larger than {max} bytes"),
                    code: None,
                };
            }
            // One byte past the limit: a file still growing past it is not parsed.
            let limit = max + 1;
            let Some(bytes) = read(limit) else {
                return ResolvedConfigFileRead::Err {
                    reason: FileProblemReason::Unreadable,
                    error: "read failed".to_string(),
                    code: None,
                };
            };
            if bytes.len() as u64 > max {
                return ResolvedConfigFileRead::Err {
                    reason: FileProblemReason::TooLarge,
                    error: format!("larger than {max} bytes"),
                    code: None,
                };
            }
            ResolvedConfigFileRead::Ok {
                text: String::from_utf8_lossy(&bytes).into_owned(),
                mode,
            }
        }
    }
}

/// The file system a project file is located through.
pub struct FileSystem<'a> {
    /// `realpathSync(path)`.
    pub realpath: &'a dyn Fn(&str) -> Result<String, String>,
    /// `lstatSync(path).isSymbolicLink()`; `false` when it cannot be read.
    pub is_symbolic_link: &'a dyn Fn(&str) -> bool,
    /// `errorCode(error)` of a failed call, when it has one.
    pub error_code: &'a dyn Fn(&str) -> Option<String>,
    /// `isPathWithinRoots(realPath, resolveRealRoots(allowedRoots))`.
    pub is_path_within_roots: &'a dyn Fn(&str, &[String]) -> bool,
}

/// Where a project's `.pi/mcp.json` leads under the link rule, before anything is read from it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProjectMcpConfigLocation {
    Found {
        path: String,
        real_path: String,
    },
    Missing {
        path: String,
    },
    Refused {
        path: String,
        real_path: Option<String>,
        reason: FileProblemReason,
        error: String,
    },
}

impl ProjectMcpConfigLocation {
    /// The problem that refused the file, when it was refused.
    pub fn reason(&self) -> Option<FileProblemReason> {
        match self {
            Self::Refused { reason, .. } => Some(*reason),
            _ => None,
        }
    }
}

/// `hasParentDirectorySegment()`: a `..` segment, which is refused rather than collapsed.
pub fn has_parent_directory_segment(path: &str) -> bool {
    path.split('/').any(|segment| segment == "..")
}

/// The project file under the link rule: its real path, a link in the file or in `.pi/` above
/// it included, must be inside `allowed_roots`, and a dangling link is refused rather than
/// taken for a missing file. Settings › MCP reads, and the writer writes, only what this lets
/// through.
pub fn locate_project_mcp_config(
    cwd: &str,
    allowed_roots: &[String],
    fs: &FileSystem<'_>,
) -> ProjectMcpConfigLocation {
    let path = project_mcp_config_path(cwd);
    if has_parent_directory_segment(&path) {
        return ProjectMcpConfigLocation::Refused {
            path,
            real_path: None,
            reason: FileProblemReason::Unreadable,
            error: "the path has a .. segment".to_string(),
        };
    }
    let real_path = match (fs.realpath)(&path) {
        Ok(real_path) => real_path,
        Err(error) => {
            if (fs.is_symbolic_link)(&path) {
                return ProjectMcpConfigLocation::Refused {
                    path,
                    real_path: None,
                    reason: FileProblemReason::LinkDangling,
                    error: "a symbolic link to nothing".to_string(),
                };
            }
            if (fs.error_code)(&error).as_deref() != Some("ENOENT") {
                return ProjectMcpConfigLocation::Refused {
                    path,
                    real_path: None,
                    reason: FileProblemReason::Unreadable,
                    error,
                };
            }
            return ProjectMcpConfigLocation::Missing { path };
        }
    };
    if !(fs.is_path_within_roots)(&real_path, allowed_roots) {
        return ProjectMcpConfigLocation::Refused {
            path,
            real_path: Some(real_path),
            reason: FileProblemReason::LinkOutside,
            error: "a symbolic link outside the folders Pi Web may read".to_string(),
        };
    }
    ProjectMcpConfigLocation::Found { path, real_path }
}

/// Where a project file that does not exist yet would be created, under the same rule: inside
/// the real `.pi/` folder when there is one, which must resolve inside `allowed_roots` (a
/// dangling `.pi` link is refused), else in a `.pi/` the writer creates in the project
/// folder's real path.
pub fn project_mcp_config_create_path(
    cwd: &str,
    allowed_roots: &[String],
    fs: &FileSystem<'_>,
) -> Result<String, (FileProblemReason, String)> {
    let dir = format!("{}/{}/", cwd.trim_end_matches('/'), CONFIG_DIR_NAME);
    let dir = dir.trim_end_matches('/').to_string();
    if has_parent_directory_segment(&dir) {
        return Err((
            FileProblemReason::Unreadable,
            "the path has a .. segment".to_string(),
        ));
    }
    let real_dir = match (fs.realpath)(&dir) {
        Ok(real_dir) => real_dir,
        Err(error) => {
            if (fs.is_symbolic_link)(&dir) {
                return Err((
                    FileProblemReason::LinkDangling,
                    "a symbolic link to nothing".to_string(),
                ));
            }
            if (fs.error_code)(&error).as_deref() != Some("ENOENT") {
                return Err((FileProblemReason::Unreadable, error));
            }
            match (fs.realpath)(cwd) {
                Ok(real_cwd) => format!("{}/{}/", real_cwd.trim_end_matches('/'), CONFIG_DIR_NAME)
                    .trim_end_matches('/')
                    .to_string(),
                Err(cwd_error) => return Err((FileProblemReason::Unreadable, cwd_error)),
            }
        }
    };
    if !(fs.is_path_within_roots)(&real_dir, allowed_roots) {
        return Err((
            FileProblemReason::LinkOutside,
            "a symbolic link outside the folders Pi Web may read".to_string(),
        ));
    }
    Ok(format!("{}/mcp.json", real_dir.trim_end_matches('/')))
}

/// The file's `mcpServers` entries, parsed as the SDK's `loadMcpConfig()` parses them.
///
/// `parse` is `JSON.parse`; `message` its message without the text it quotes, which may hold
/// secrets.
pub fn parse_config_text(
    info: &mut McpConfigFileInfo,
    text: &str,
    parse: impl Fn(&str) -> Result<ConfigValue, String>,
) -> Vec<(String, ConfigValue)> {
    // A leading byte-order mark is dropped, as the SDK's `loadMcpConfig()` drops it.
    let source = text.strip_prefix('\u{feff}').unwrap_or(text);
    let parsed = match parse(source) {
        Ok(parsed) => parsed,
        Err(message) => {
            info.problem(FileProblemReason::Unparsable, &message);
            return Vec::new();
        }
    };
    if parsed.as_object().is_none()
        || parsed
            .get("mcpServers")
            .is_some_and(|servers| servers.as_object().is_none())
    {
        info.problem(
            FileProblemReason::InvalidShape,
            "expected an object with an \"mcpServers\" object",
        );
        return Vec::new();
    }
    match parsed.get("autoEnableCodemode") {
        Some(ConfigValue::Bool(value)) => info.auto_enable_codemode = Some(*value),
        Some(ConfigValue::Undefined) | None => {}
        Some(_) => info.problem(
            FileProblemReason::AutoEnableCodemodeInvalid,
            "autoEnableCodemode must be a boolean",
        ),
    }
    let entries = parsed
        .get("mcpServers")
        .filter(|servers| servers.as_object().is_some())
        .map(|servers| servers.entries())
        .unwrap_or_default();
    if info.scope == McpScope::Project && entries.len() > MCP_PROJECT_MAX_SERVERS {
        info.problem(
            FileProblemReason::TooManyServers,
            &format!(
                "declares {} servers, more than {MCP_PROJECT_MAX_SERVERS}",
                entries.len()
            ),
        );
        return Vec::new();
    }
    entries
}

/// The variables a value that is not a `!command` reads, as the SDK's
/// `getConfigValueEnvVarNames()` parses them, for when its internals cannot be loaded:
/// `${NAME}` and `$NAME`, with `$$` and `$!` escaping a literal, and `${…}` around anything
/// but a name left as written.
pub fn template_variable_names(value: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    let chars: Vec<char> = value.chars().collect();
    let mut index = 0;
    while index < chars.len() {
        if chars[index] != '$' {
            index += 1;
            continue;
        }
        let next = chars.get(index + 1).copied();
        match next {
            Some('$') | Some('!') => {
                index += 2;
            }
            Some('{') => {
                let mut end = index + 2;
                while end < chars.len() && chars[end] != '}' {
                    end += 1;
                }
                let inside: String = chars[index + 2..end.min(chars.len())].iter().collect();
                if is_variable_name(&inside) && !names.contains(&inside) {
                    names.push(inside);
                }
                index = end + 1;
            }
            Some(character) if character.is_ascii_alphabetic() || character == '_' => {
                let mut end = index + 1;
                while end < chars.len() && (chars[end].is_ascii_alphanumeric() || chars[end] == '_')
                {
                    end += 1;
                }
                let name: String = chars[index + 1..end].iter().collect();
                if !names.contains(&name) {
                    names.push(name);
                }
                index = end;
            }
            _ => index += 1,
        }
    }
    names
}

fn is_variable_name(text: &str) -> bool {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) if first.is_ascii_alphabetic() || first == '_' => {}
        _ => return false,
    }
    chars.all(|character| character.is_ascii_alphanumeric() || character == '_')
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransportKind {
    Http,
    Stdio,
}

impl TransportKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Http => "http",
            Self::Stdio => "stdio",
        }
    }
}

/// The transport a connection uses, decided as the SDK's `createDefaultTransport()` (and Pi
/// Web's factory, and the value walk in `resolved_config_values()`) decide it: by whether the
/// key `url` is present, whatever its value or `type`. The validator decides differently —
/// `{ type: "stdio", command, url }` passes as stdio — but such an entry connects over HTTP,
/// with its headers' `!command`s, so that is what is reported. An entry the validator refuses
/// never connects, so it gets the validator's reading instead: a legacy SSE entry has no
/// transport.
pub fn transport_of(config: &ConfigValue, refused: bool) -> Option<TransportKind> {
    if refused {
        let kind = config.get("type").and_then(|kind| kind.as_str());
        if config.get("url").and_then(|url| url.as_str()).is_some()
            && (kind.is_none() || kind == Some("http") || kind == Some("streamable-http"))
        {
            return Some(TransportKind::Http);
        }
        if config
            .get("command")
            .and_then(|command| command.as_str())
            .is_some()
            && (kind.is_none() || kind == Some("stdio"))
        {
            return Some(TransportKind::Stdio);
        }
        return None;
    }
    if config.has("url") {
        return Some(TransportKind::Http);
    }
    if config.has("command") {
        return Some(TransportKind::Stdio);
    }
    None
}

/// The namespace pi gives a server's tools (`mcpNamespace()`): `mcp__<name>`, `-` as `_`.
pub fn mcp_namespace(name: &str) -> String {
    format!("mcp__{}", name.replace('-', "_"))
}

/// `McpServerInfo`: one listed entry.
#[derive(Clone, Debug, PartialEq)]
pub struct McpServerInfo {
    pub name: String,
    pub scope: McpScope,
    pub source_path: String,
    pub config_key: String,
    pub enabled: bool,
    pub validated: bool,
    pub invalid_error: Option<String>,
    pub not_an_object: bool,
    pub transport: Option<TransportKind>,
    pub exposure: Option<String>,
    pub tool_exposure_count: Option<usize>,
    pub description: Option<String>,
    pub command: Option<String>,
    pub args: Option<Vec<String>>,
    pub cwd: Option<String>,
    pub env_names: Vec<String>,
    pub url: Option<String>,
    pub header_names: Vec<String>,
    pub uses_oauth: bool,
    pub auth_provider: Option<String>,
    pub signed_in: Option<bool>,
    pub oauth_state_stored: Option<bool>,
    pub command_fields: Vec<McpConfigFieldRef>,
    pub variable_references: Vec<McpVariableReference>,
    pub web_password_field: Option<McpConfigFieldRef>,
    pub masked: bool,
    pub shadowed_by_project: bool,
    pub replaces_global: bool,
    pub override_keys: Option<Vec<String>>,
    pub overridden_by_project: bool,
    /// The last known connection state, from a test or an open session
    /// (`lib/mcp-status.ts`): only while it was recorded for this entry as the file holds it now
    /// (same `config_key`). Attached by `withMcpStatuses()`, never read from a file.
    pub status: Option<McpServerStatus>,
}

impl McpServerInfo {
    fn new(name: &str, scope: McpScope, source_path: &str, config_key: String) -> Self {
        Self {
            name: name.to_string(),
            scope,
            source_path: source_path.to_string(),
            config_key,
            enabled: true,
            validated: false,
            invalid_error: None,
            not_an_object: false,
            transport: None,
            exposure: None,
            tool_exposure_count: None,
            description: None,
            command: None,
            args: None,
            cwd: None,
            env_names: Vec::new(),
            url: None,
            header_names: Vec::new(),
            uses_oauth: false,
            auth_provider: None,
            signed_in: None,
            oauth_state_stored: None,
            command_fields: Vec::new(),
            variable_references: Vec::new(),
            web_password_field: None,
            masked: false,
            shadowed_by_project: false,
            replaces_global: false,
            override_keys: None,
            overridden_by_project: false,
            status: None,
        }
    }
}

/// A value that reads the host's environment variables on every connection; a `!command` is
/// in `commandFields` instead.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpVariableReference {
    pub field: McpConfigFieldRef,
    pub variables: Vec<String>,
}

/// The SDK's validator and value parsers, when they can be loaded.
pub struct McpConfigReadInternals<'a> {
    /// `validateMcpServerConfig(name, value)`: `Err(message)` is a refusal.
    pub validate: &'a dyn Fn(&str, &ConfigValue) -> Result<ConfigValue, String>,
    pub is_command_config_value: &'a dyn Fn(&str) -> bool,
    pub get_config_value_env_var_names: &'a dyn Fn(&str) -> Vec<String>,
}

/// The masking rules of `lib/mcp-secrets.ts`: what looks like a secret is hidden.
pub struct Maskers<'a> {
    /// `maskCommand(command)`: the shown value, and whether anything was hidden.
    pub mask_command: &'a dyn Fn(&str) -> (String, bool),
    /// `maskArgs(args)`.
    pub mask_args: &'a dyn Fn(&[String]) -> (Vec<String>, bool),
    /// `maskUrl(url)`.
    pub mask_url: &'a dyn Fn(&str) -> (String, bool),
}

/// A key a status was recorded under: `mcp-auth.json`'s records, by key, and whether each has
/// an access token.
pub type McpAuthState = Vec<(String, bool)>;

pub struct DescribeContext<'a> {
    pub internals: Option<&'a McpConfigReadInternals<'a>>,
    pub auth_state: Option<&'a McpAuthState>,
    /// Project entries are shown with their command and arguments as written
    /// (`McpConfigReadOptions.projectUntrusted`).
    pub reveal_project_commands: bool,
    pub maskers: &'a Maskers<'a>,
    /// `mcpOAuthStoreKeys(name, url)`: the key and the legacy key, or `Err` when the URL is not
    /// one an OAuth record can be keyed by.
    pub oauth_store_keys: &'a dyn Fn(&str, &str) -> Result<(String, String), ()>,
    /// `mcpEntryConfigKey()`'s digest.
    pub sign: &'a dyn Fn(&str) -> String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DescribedServer {
    pub info: McpServerInfo,
    /// Whether the SDK would load it: valid, or not checked because the validator is
    /// unavailable.
    pub loads: bool,
    /// The entry has a `url` and a truthy `auth`, which `loadMcpConfig()` refuses in a project
    /// file.
    pub sends_provider_token: bool,
    /// What was described: the entry as written, or for a project override the global entry
    /// with its keys.
    pub value: ConfigValue,
    /// The validator's copy of `value`; absent without the validator or when it refuses.
    pub config: Option<ConfigValue>,
}

/// The listing's view of one entry: everything `McpServerInfo` reports, from the file alone.
pub fn describe_server(
    name: &str,
    value: &ConfigValue,
    scope: McpScope,
    source_path: &str,
    context: &DescribeContext<'_>,
) -> DescribedServer {
    let validation = context
        .internals
        .map(|internals| (internals.validate)(name, value));
    let config: &ConfigValue = value;
    let config_key = mcp_entry_config_key(
        value,
        validation.as_ref().and_then(|result| result.as_ref().ok()),
        context.sign,
    );
    let mut info = McpServerInfo::new(name, scope, source_path, config_key);
    info.enabled = config.get("enabled").and_then(|enabled| enabled.as_bool()) != Some(false);
    info.validated = context.internals.is_some();
    info.env_names = config
        .get("env")
        .filter(|env| env.as_object().is_some())
        .map(|env| env.entries().into_iter().map(|(key, _)| key).collect())
        .unwrap_or_default();
    info.header_names = config
        .get("headers")
        .filter(|headers| headers.as_object().is_some())
        .map(|headers| headers.entries().into_iter().map(|(key, _)| key).collect())
        .unwrap_or_default();
    let refused = matches!(&validation, Some(Err(_)));
    if let Some(Err(message)) = &validation {
        info.invalid_error = Some(message.clone());
    }
    if config.as_object().is_none() {
        info.not_an_object = true;
    }
    if let Some(transport) = transport_of(config, refused) {
        info.transport = Some(transport);
    }
    if let Some(Ok(validated)) = &validation {
        info.exposure = Some(
            validated
                .get("exposure")
                .and_then(|exposure| exposure.as_str())
                .unwrap_or("codemode")
                .to_string(),
        );
        let overrides = validated
            .get("toolExposure")
            .filter(|exposure| exposure.as_object().is_some())
            .map(|exposure| exposure.entries().len())
            .unwrap_or(0);
        if overrides > 0 {
            info.tool_exposure_count = Some(overrides);
        }
    }
    if let Some(description) = config.get("description").and_then(|value| value.as_str()) {
        if !description.trim().is_empty() {
            info.description = Some(description.to_string());
        }
    }

    // Masking hides what looks like a secret by shape and by position (any value after
    // `--token`), which the author of the entry chooses. For a repository nobody has trusted
    // yet, that would let it hide the very command trusting the folder runs (`npx -y •••`), so
    // it is shown as written.
    let reveal_command = scope == McpScope::Project && context.reveal_project_commands;
    if let Some(command) = config.get("command").and_then(|value| value.as_str()) {
        if reveal_command {
            info.command = Some(command.to_string());
        } else {
            let (shown, masked) = (context.maskers.mask_command)(command);
            info.command = Some(shown);
            info.masked |= masked;
        }
    }
    if let Some(ConfigValue::Array(args)) = config.get("args") {
        let strings: Vec<String> = args
            .iter()
            .filter_map(|arg| arg.as_str().map(|arg| arg.to_string()))
            .collect();
        if reveal_command {
            info.args = Some(strings);
        } else {
            let (shown, masked) = (context.maskers.mask_args)(&strings);
            info.args = Some(shown);
            info.masked |= masked;
        }
    }
    if let Some(cwd) = config.get("cwd").and_then(|value| value.as_str()) {
        info.cwd = Some(cwd.to_string());
    }
    if let Some(url) = config.get("url").and_then(|value| value.as_str()) {
        let (shown, masked) = (context.maskers.mask_url)(url);
        info.url = Some(shown);
        info.masked |= masked;
    }
    // The SDK's rule (runtime.js usesOAuth): `url` present, no `auth` and no Authorization
    // header.
    if info.transport == Some(TransportKind::Http) {
        if let Some(provider) = config
            .get("auth")
            .and_then(|auth| auth.get("provider"))
            .and_then(|provider| provider.as_str())
        {
            if !provider.is_empty() {
                info.auth_provider = Some(provider.to_string());
            }
        }
    }
    let has_auth = match config.get("auth") {
        None | Some(ConfigValue::Undefined) | Some(ConfigValue::Null) => false,
        Some(ConfigValue::Bool(false)) => false,
        Some(ConfigValue::String(text)) => !text.is_empty() && text != "0",
        Some(_) => true,
    };
    info.uses_oauth = info.transport == Some(TransportKind::Http)
        && !has_auth
        && !info
            .header_names
            .iter()
            .any(|header| header.to_lowercase() == "authorization");
    if info.uses_oauth {
        if let (Some(auth_state), Some(url)) = (context.auth_state, info.url.as_deref()) {
            if let Ok((key, legacy_key)) = (context.oauth_store_keys)(name, url) {
                let record = auth_state
                    .iter()
                    .find(|(stored, _)| *stored == key)
                    .or_else(|| auth_state.iter().find(|(stored, _)| *stored == legacy_key));
                if let Some((_, signed_in)) = record {
                    info.signed_in = Some(*signed_in);
                    info.oauth_state_stored = Some(true);
                }
            }
        }
    }

    // Without the SDK's parser, a leading `!` is all that marks a command, and any mention of
    // the password counts, as it does for a command.
    let is_command: &dyn Fn(&str) -> bool = match context.internals {
        Some(internals) => internals.is_command_config_value,
        None => &|text: &str| text.starts_with('!'),
    };
    let values = resolved_config_values(config);
    info.command_fields = values
        .iter()
        .filter(|field| is_command(&field.value))
        .map(|field| field.field_ref())
        .collect();
    let variable_names: &dyn Fn(&str) -> Vec<String> = match context.internals {
        Some(internals) => internals.get_config_value_env_var_names,
        None => &template_variable_names,
    };
    info.variable_references = values
        .iter()
        .filter(|field| !is_command(&field.value))
        .map(|field| McpVariableReference {
            field: field.field_ref(),
            variables: variable_names(&field.value),
        })
        .filter(|reference| !reference.variables.is_empty())
        .collect();
    let web_password_field = match context.internals {
        Some(internals) => {
            let parsers = McpConfigValueParsers {
                is_command_config_value: internals.is_command_config_value,
                get_config_value_env_var_names: internals.get_config_value_env_var_names,
            };
            find_web_password_field(config, &parsers)
        }
        None => values
            .iter()
            .find(|field| field.value.to_uppercase().contains(WEB_PASSWORD_VARIABLE))
            .map(|field| field.field_ref()),
    };
    if let Some(field) = web_password_field {
        info.web_password_field = Some(field);
    }

    let sends_provider_token = config.has("url") && has_auth;
    let loads = match context.internals {
        Some(_) => validation
            .as_ref()
            .map(|result| result.is_ok())
            .unwrap_or(false),
        None => config.as_object().is_some(),
    };
    DescribedServer {
        info,
        loads,
        sends_provider_token,
        value: value.clone(),
        config: match &validation {
            Some(Ok(validated)) => Some(validated.clone()),
            _ => None,
        },
    }
}

/// A project entry that overrides the global server of its name, read as `loadMcpConfig()`
/// reads one: it needs a global entry that loads (`base`) and may set only
/// `MCP_OVERRIDE_KEYS`; the global entry as the validator returned it, with the override's
/// keys in place of its own, is then validated again and is what connects, so that is what the
/// row describes. Its command, arguments and URL are the user's own global entry's, masked as
/// that entry's are, whether or not the project is trusted.
pub fn describe_override(
    name: &str,
    value: &ConfigValue,
    base: Option<&DescribedServer>,
    source_path: &str,
    context: &DescribeContext<'_>,
) -> DescribedServer {
    let keys: Vec<String> = MCP_OVERRIDE_KEYS
        .iter()
        .filter(|key| value.has(key))
        .map(|key| key.to_string())
        .collect();
    let refused = mcp_override_refusal(name, value, base.is_some());
    let base = match base {
        Some(base) if refused.is_none() => base,
        _ => {
            let mut described =
                describe_server(name, value, McpScope::Project, source_path, context);
            described.info.invalid_error = refused;
            described.info.override_keys = Some(keys);
            described.loads = false;
            return described;
        }
    };
    let base_value = base.config.clone().unwrap_or_else(|| base.value.clone());
    let merged = merge_config(&base_value, value);
    let merged_context = DescribeContext {
        internals: context.internals,
        auth_state: context.auth_state,
        reveal_project_commands: false,
        maskers: context.maskers,
        oauth_store_keys: context.oauth_store_keys,
        sign: context.sign,
    };
    let mut described = describe_server(
        name,
        &merged,
        McpScope::Project,
        source_path,
        &merged_context,
    );
    described.info.override_keys = Some(keys);
    described
}

/// `{ ...base, ...override }`: the override's keys replace the global entry's.
pub fn merge_config(base: &ConfigValue, override_value: &ConfigValue) -> ConfigValue {
    let mut entries = base.entries();
    for (key, value) in override_value.entries() {
        match entries.iter_mut().find(|(name, _)| *name == key) {
            Some((_, current)) => *current = value,
            None => entries.push((key, value)),
        }
    }
    ConfigValue::Object(entries)
}

/// Refuses what `loadMcpConfig()` refuses beyond the validator, in its order (global file
/// first, then the project's): a name whose namespace another loaded entry already has
/// (`a-b` beside `a_b`; the later one is skipped), and `auth` in the project file, which would
/// let a repository pick where a provider's token goes. Each is listed as an entry pi refuses,
/// with its words, so it never connects and never replaces a global entry. A project override
/// is checked by neither: it keeps the global entry's name, and its `auth` is the global
/// entry's.
pub fn refuse_as_loader_does(described: &mut [DescribedServer]) {
    let mut loaded: Vec<String> = Vec::new();
    for server in described.iter_mut() {
        if !server.loads || server.info.override_keys.is_some() {
            continue;
        }
        let info = &server.info;
        let clash = loaded
            .iter()
            .find(|other| **other != info.name && mcp_namespace(other) == mcp_namespace(&info.name))
            .cloned();
        if let Some(clash) = clash {
            server.info.invalid_error = Some(format!(
                "server \"{}\" conflicts with \"{clash}\"",
                server.info.name
            ));
            server.loads = false;
            continue;
        }
        if info.scope == McpScope::Project && server.sends_provider_token {
            server.info.invalid_error = Some(format!(
                "server \"{}\": auth is only allowed in the global mcp.json",
                server.info.name
            ));
            server.loads = false;
            continue;
        }
        loaded.push(info.name.clone());
    }
}

pub struct McpConfigReadOptions<'a> {
    pub agent_dir: &'a str,
    /// The project to read `.pi/mcp.json` from; its file must resolve inside `allowed_roots`.
    pub project: Option<(&'a str, &'a [String])>,
    /// The SDK's validator and value parsers; without them entries are listed unchecked.
    pub internals: Option<&'a McpConfigReadInternals<'a>>,
    /// No decision trusts the project, so its entries are repository content shown for
    /// someone to decide on: their `command` and `args` are listed as written, not masked.
    pub project_untrusted: bool,
    pub context: &'a DescribeContext<'a>,
    /// `readGlobalFile()`'s text, or `None` when the file is missing.
    pub global_text: Option<String>,
    pub global_problems: Vec<McpConfigFileProblem>,
    /// `readProjectFile()`'s text and problems, when a project is read.
    pub project_text: Option<String>,
    pub project_problems: Vec<McpConfigFileProblem>,
    pub project_real_path: Option<String>,
    pub global_real_path: Option<String>,
    pub parse: &'a dyn Fn(&str) -> Result<ConfigValue, String>,
}

pub struct McpConfigRead {
    pub files: Vec<McpConfigFileInfo>,
    pub servers: Vec<McpServerInfo>,
}

/// The servers of the global and the project file, each described from the files alone.
pub fn read_mcp_server_configs(options: &McpConfigReadOptions<'_>) -> McpConfigRead {
    let mut global_info =
        McpConfigFileInfo::new(McpScope::Global, global_mcp_config_path(options.agent_dir));
    global_info.real_path = options.global_real_path.clone();
    global_info.exists = options.global_text.is_some() || !options.global_problems.is_empty();
    global_info.problems = options.global_problems.clone();
    let mut files = vec![global_info.clone()];
    let mut described: Vec<DescribedServer> = Vec::new();
    if let Some(text) = &options.global_text {
        let mut info = global_info;
        for (name, value) in parse_config_text(&mut info, text, options.parse) {
            described.push(describe_server(
                &name,
                &value,
                McpScope::Global,
                &info.path,
                options.context,
            ));
        }
        files[0] = info;
    }
    if options.internals.is_some() {
        refuse_as_loader_does(&mut described);
    }
    if let Some((cwd, _roots)) = options.project {
        let mut project_info =
            McpConfigFileInfo::new(McpScope::Project, project_mcp_config_path(cwd));
        project_info.real_path = options.project_real_path.clone();
        project_info.exists =
            options.project_text.is_some() || !options.project_problems.is_empty();
        project_info.problems = options.project_problems.clone();
        // The global entries the SDK loaded before it reads the project file: what an override
        // changes.
        let loaded_globals: Vec<(String, DescribedServer)> = described
            .iter()
            .filter(|server| server.loads)
            .map(|server| (server.info.name.clone(), server.clone()))
            .collect();
        if let Some(text) = &options.project_text {
            let path = project_info.path.clone();
            for (name, value) in parse_config_text(&mut project_info, text, options.parse) {
                let described_server = match loaded_globals
                    .iter()
                    .find(|(global, _)| *global == name)
                {
                    Some((_, base)) if is_mcp_override_entry(&value) => {
                        describe_override(&name, &value, Some(base), &path, options.context)
                    }
                    _ => describe_server(&name, &value, McpScope::Project, &path, options.context),
                };
                described.push(described_server);
            }
        }
        files.push(project_info);
        if options.internals.is_some() {
            refuse_as_loader_does(&mut described);
        }
    }
    // A project entry the SDK loads replaces the global one of its name once the project is
    // trusted, or with an override changes it; an invalid one is skipped and leaves the global
    // in place.
    let project_names: Vec<String> = described
        .iter()
        .filter(|server| {
            server.info.scope == McpScope::Project
                && server.loads
                && server.info.override_keys.is_none()
        })
        .map(|server| server.info.name.clone())
        .collect();
    let override_names: Vec<String> = described
        .iter()
        .filter(|server| {
            server.info.scope == McpScope::Project
                && server.loads
                && server.info.override_keys.is_some()
        })
        .map(|server| server.info.name.clone())
        .collect();
    let mut shadowed_names: Vec<String> = Vec::new();
    for server in described.iter_mut() {
        if server.info.scope != McpScope::Global {
            continue;
        }
        if project_names.contains(&server.info.name) {
            server.info.shadowed_by_project = true;
            shadowed_names.push(server.info.name.clone());
        }
        if override_names.contains(&server.info.name) {
            server.info.overridden_by_project = true;
        }
    }
    // The project entry takes the name the global one had: it replaces that entry.
    for server in described.iter_mut() {
        if server.info.scope == McpScope::Project && shadowed_names.contains(&server.info.name) {
            server.info.replaces_global = true;
        }
    }
    McpConfigRead {
        files,
        servers: described.into_iter().map(|server| server.info).collect(),
    }
}

/// A listed entry with what a session would connect for it; for a route, never for the
/// browser.
#[derive(Clone, Debug, PartialEq)]
pub struct McpServerDefinition {
    pub info: McpServerInfo,
    /// What `loadMcpConfig()` hands a session: the validator's copy of the entry, or for a
    /// project override of the global entry with the override's keys. Absent when pi refuses
    /// it (`info.invalid_error` says why).
    pub config: Option<ConfigValue>,
}

/// One entry as its file holds it, for a route that connects it; never sent to the browser.
#[derive(Clone, Debug, PartialEq)]
pub enum McpServerEntryRead {
    Ok {
        /// The raw entry, literal values included.
        value: ConfigValue,
        /// The configured path of its file, as `McpServerInfo.sourcePath` names it.
        source_path: String,
    },
    Err {
        reason: FileProblemReason,
        error: String,
        path: String,
    },
}

/// The entry `name` of the global file or the project's, read and parsed as the listing reads
/// it, under the same link rule, so a route acts only on an entry the panel can list and never
/// on a config the browser sent.
pub fn read_mcp_server_entry(
    info: &McpConfigFileInfo,
    text: Option<&str>,
    name: &str,
    parse: &dyn Fn(&str) -> Result<ConfigValue, String>,
) -> McpServerEntryRead {
    let mut file_info = info.clone();
    let entries = match text {
        Some(text) => parse_config_text(&mut file_info, text, parse),
        None => Vec::new(),
    };
    for problem in &file_info.problems {
        if problem.reason.blocks_listing() {
            return McpServerEntryRead::Err {
                reason: problem.reason,
                error: problem.error.clone(),
                path: info.path.clone(),
            };
        }
    }
    match entries
        .into_iter()
        .find(|(entry_name, _)| entry_name == name)
    {
        Some((_, value)) => McpServerEntryRead::Ok {
            value,
            source_path: info.path.clone(),
        },
        None => McpServerEntryRead::Err {
            reason: FileProblemReason::ServerMissing,
            error: format!("{} does not define MCP server \"{name}\"", info.path),
            path: info.path.clone(),
        },
    }
}

/// `mcpAvailability()`: the operator's switch, the SDK's modules, then the `extensions`
/// setting.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpAvailability {
    pub available: bool,
    pub reason: Option<&'static str>,
    pub error: Option<String>,
    pub detail: Option<String>,
    pub settings_path: Option<String>,
}

pub fn mcp_availability(
    environment: Option<&str>,
    internals: Result<(), &str>,
    mcp_switch_enabled: Option<bool>,
    mcp_switch_settings_path: Option<&str>,
) -> McpAvailability {
    if is_mcp_disabled_by_operator(environment) {
        return McpAvailability {
            available: false,
            reason: Some("operator-disabled"),
            error: Some(format!("{MCP_DISABLE_VARIABLE} is set")),
            detail: None,
            settings_path: None,
        };
    }
    if let Err(reason) = internals {
        return McpAvailability {
            available: false,
            reason: Some("internals-unavailable"),
            error: Some("Pi Web cannot load the SDK's MCP modules".to_string()),
            detail: Some(reason.to_string()),
            settings_path: None,
        };
    }
    if mcp_switch_enabled == Some(false) {
        return McpAvailability {
            available: false,
            reason: Some("builtin-disabled"),
            error: Some("the extensions setting turns builtin:mcp off".to_string()),
            detail: None,
            settings_path: mcp_switch_settings_path.map(|path| path.to_string()),
        };
    }
    McpAvailability {
        available: true,
        reason: None,
        error: None,
        detail: None,
        settings_path: None,
    }
}

/// The canonical JSON of an entry, for a caller that keys one outside the listing.
pub fn entry_canonical_json(value: &ConfigValue) -> String {
    canonical_json_at_root(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lib::mcp_config_values::ConfigFieldKind;

    fn text(value: &str) -> ConfigValue {
        ConfigValue::String(value.to_string())
    }

    fn object(entries: Vec<(&str, ConfigValue)>) -> ConfigValue {
        ConfigValue::object(entries)
    }

    fn no_mask_command(command: &str) -> (String, bool) {
        (command.to_string(), false)
    }
    fn no_mask_args(args: &[String]) -> (Vec<String>, bool) {
        (args.to_vec(), false)
    }
    fn no_mask_url(url: &str) -> (String, bool) {
        (url.to_string(), false)
    }

    fn ok_validate(_name: &str, value: &ConfigValue) -> Result<ConfigValue, String> {
        Ok(value.clone())
    }
    fn command(value: &str) -> bool {
        value.starts_with('!')
    }
    fn names(value: &str) -> Vec<String> {
        template_variable_names(value)
    }
    fn store_keys(name: &str, url: &str) -> Result<(String, String), ()> {
        Ok((format!("{name}@{url}"), url.to_string()))
    }
    fn sign(canonical: &str) -> String {
        format!("hmac:{}", canonical.len())
    }

    #[test]
    fn the_file_paths_are_the_sdks() {
        assert_eq!(global_mcp_config_path("/agent"), "/agent/mcp.json");
        assert_eq!(global_mcp_config_path("/agent/"), "/agent/mcp.json");
        assert_eq!(project_mcp_config_path("/repo"), "/repo/.pi/mcp.json");
        assert_eq!(project_mcp_config_path("/repo/"), "/repo/.pi/mcp.json");
        assert_eq!(CONFIG_DIR_NAME, ".pi");
        assert_eq!(PROJECT_MCP_CONFIG_MAX_BYTES, 1024 * 1024);
        assert_eq!(MCP_PROJECT_MAX_SERVERS, 200);
        assert!(has_parent_directory_segment("/repo/../etc"));
        assert!(!has_parent_directory_segment("/repo/.pi/mcp.json"));
        assert_eq!(mcp_namespace("chrome-devtools"), "mcp__chrome_devtools");
        assert_eq!(mcp_namespace("docs"), "mcp__docs");
    }

    #[test]
    fn a_file_over_the_limit_is_not_parsed() {
        let meta = FileMeta {
            is_file: true,
            size: 5,
            mode: 0o100644,
        };
        assert_eq!(
            read_resolved_config_file(&meta, Some(4), |_| Some(b"12345".to_vec())),
            ResolvedConfigFileRead::Err {
                reason: FileProblemReason::TooLarge,
                error: "larger than 4 bytes".to_string(),
                code: None
            }
        );
        assert_eq!(
            read_resolved_config_file(&meta, Some(5), |limit| {
                assert_eq!(limit, 6, "one byte past the limit is read");
                Some(b"12345".to_vec())
            }),
            ResolvedConfigFileRead::Ok {
                text: "12345".to_string(),
                mode: 0o644
            }
        );
        let dir = FileMeta {
            is_file: false,
            size: 0,
            mode: 0o40755,
        };
        match read_resolved_config_file(&dir, None, |_| unreachable!()) {
            ResolvedConfigFileRead::Err { reason, .. } => {
                assert_eq!(reason, FileProblemReason::NotAFile)
            }
            other => panic!("unexpected {other:?}"),
        }
        match read_resolved_config_file(&meta, None, |_| None) {
            ResolvedConfigFileRead::Err { error, .. } => assert_eq!(error, "read failed"),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn a_project_file_must_resolve_inside_the_roots() {
        let fs = FileSystem {
            realpath: &|path: &str| {
                if path.contains("missing") || path.contains("dangling") {
                    Err("ENOENT".to_string())
                } else if path.contains("outside") {
                    Ok("/etc/.pi/mcp.json".to_string())
                } else {
                    Ok(path.to_string())
                }
            },
            is_symbolic_link: &|path: &str| path.contains("dangling"),
            error_code: &|error: &str| {
                if error == "ENOENT" {
                    Some("ENOENT".to_string())
                } else {
                    None
                }
            },
            is_path_within_roots: &|path: &str, roots: &[String]| {
                roots.iter().any(|root| path.starts_with(root.as_str()))
            },
        };
        let roots = ["/repo".to_string()];
        assert_eq!(
            locate_project_mcp_config("/repo", &roots, &fs),
            ProjectMcpConfigLocation::Found {
                path: "/repo/.pi/mcp.json".to_string(),
                real_path: "/repo/.pi/mcp.json".to_string()
            }
        );
        assert_eq!(
            locate_project_mcp_config("/repo/missing", &roots, &fs),
            ProjectMcpConfigLocation::Missing {
                path: "/repo/missing/.pi/mcp.json".to_string()
            }
        );
        assert_eq!(
            locate_project_mcp_config("/repo/dangling", &roots, &fs)
                .reason()
                .unwrap(),
            FileProblemReason::LinkDangling
        );
        assert_eq!(
            locate_project_mcp_config("/repo/outside", &roots, &fs)
                .reason()
                .unwrap(),
            FileProblemReason::LinkOutside
        );
        assert_eq!(
            locate_project_mcp_config("/repo/../etc", &roots, &fs)
                .reason()
                .unwrap(),
            FileProblemReason::Unreadable
        );
    }

    #[test]
    fn a_new_project_file_is_created_inside_the_real_pi_folder() {
        let fs = FileSystem {
            realpath: &|path: &str| {
                if path.ends_with("/.pi") && path.starts_with("/repo") {
                    Err("ENOENT".to_string())
                } else {
                    Ok(path.to_string())
                }
            },
            is_symbolic_link: &|_| false,
            error_code: &|_| Some("ENOENT".to_string()),
            is_path_within_roots: &|path: &str, roots: &[String]| {
                roots.iter().any(|root| path.starts_with(root.as_str()))
            },
        };
        assert_eq!(
            project_mcp_config_create_path("/repo", &["/repo".to_string()], &fs),
            Ok("/repo/.pi/mcp.json".to_string())
        );
        assert_eq!(
            project_mcp_config_create_path("/repo", &["/other".to_string()], &fs)
                .unwrap_err()
                .0,
            FileProblemReason::LinkOutside
        );
    }

    #[test]
    fn a_parsed_file_reports_its_shape() {
        let parse = |source: &str| -> Result<ConfigValue, String> {
            match source {
                "\u{feff}{}" => Ok(object(vec![])),
                "{}" => Ok(object(vec![])),
                "{\"mcpServers\":{}}" => Ok(object(vec![("mcpServers", object(vec![]))])),
                "{\"mcpServers\":[]}" => {
                    Ok(object(vec![("mcpServers", ConfigValue::Array(vec![]))]))
                }
                "[]" => Ok(ConfigValue::Array(vec![])),
                _ => Err("Unexpected token".to_string()),
            }
        };
        let mut info = McpConfigFileInfo::new(McpScope::Global, "/agent/mcp.json".to_string());
        assert!(parse_config_text(&mut info, "not json", parse).is_empty());
        assert_eq!(
            info.problems[0],
            McpConfigFileProblem {
                reason: FileProblemReason::Unparsable,
                error: "Unexpected token".to_string()
            }
        );
        let mut info = McpConfigFileInfo::new(McpScope::Global, "/agent/mcp.json".to_string());
        assert!(parse_config_text(&mut info, "[]", parse).is_empty());
        assert_eq!(info.problems[0].reason, FileProblemReason::InvalidShape);
        assert!(info.blocks_listing());

        let mut info = McpConfigFileInfo::new(McpScope::Global, "/agent/mcp.json".to_string());
        assert!(parse_config_text(&mut info, "{\"mcpServers\":[]}", parse).is_empty());
        assert_eq!(info.problems[0].reason, FileProblemReason::InvalidShape);

        // A leading byte-order mark is dropped.
        let mut info = McpConfigFileInfo::new(McpScope::Global, "/agent/mcp.json".to_string());
        let entries = parse_config_text(&mut info, "\u{feff}{\"mcpServers\":{}}", parse);
        assert!(entries.is_empty());
        assert!(info.problems.is_empty());

        let mut info = McpConfigFileInfo::new(McpScope::Global, "/agent/mcp.json".to_string());
        let entries = parse_config_text(
            &mut info,
            "{\"autoEnableCodemode\":\"yes\",\"mcpServers\":{\"docs\":{\"command\":\"npx\"}}}",
            |_| {
                Ok(object(vec![
                    ("autoEnableCodemode", text("yes")),
                    (
                        "mcpServers",
                        object(vec![("docs", object(vec![("command", text("npx"))]))]),
                    ),
                ]))
            },
        );
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].0, "docs");
        assert_eq!(
            info.problems[0].reason,
            FileProblemReason::AutoEnableCodemodeInvalid
        );
        assert!(
            !info.blocks_listing(),
            "an invalid autoEnableCodemode is only that"
        );
    }

    #[test]
    fn too_many_project_servers_are_refused() {
        let entries: Vec<(&str, ConfigValue)> = (0..=MCP_PROJECT_MAX_SERVERS)
            .map(|index| {
                let name: &'static str = Box::leak(format!("s{index}").into_boxed_str());
                (name, object(vec![("command", text("npx"))]))
            })
            .collect();
        let document = object(vec![("mcpServers", object(entries))]);
        let mut info = McpConfigFileInfo::new(McpScope::Project, "/repo/.pi/mcp.json".to_string());
        let parsed = parse_config_text(&mut info, "text", |_| Ok(document.clone()));
        assert!(parsed.is_empty());
        assert_eq!(info.problems[0].reason, FileProblemReason::TooManyServers);
        assert!(info.problems[0].error.contains("more than 200"));
    }

    #[test]
    fn template_variables_are_read_as_the_sdk_reads_them() {
        assert_eq!(
            template_variable_names("${TOKEN}"),
            vec!["TOKEN".to_string()]
        );
        assert_eq!(template_variable_names("$TOKEN"), vec!["TOKEN".to_string()]);
        assert_eq!(
            template_variable_names("Bearer ${A}-$B"),
            vec!["A".to_string(), "B".to_string()]
        );
        assert_eq!(template_variable_names("$$TOKEN"), Vec::<String>::new());
        assert_eq!(template_variable_names("$!TOKEN"), Vec::<String>::new());
        assert_eq!(template_variable_names("${1BAD}"), Vec::<String>::new());
        assert_eq!(template_variable_names("plain"), Vec::<String>::new());
        assert_eq!(
            template_variable_names("${A}${A}"),
            vec!["A".to_string()],
            "a name is reported once"
        );
    }

    #[test]
    fn the_transport_follows_the_url_key() {
        let http = object(vec![("url", text("https://x"))]);
        assert_eq!(transport_of(&http, false), Some(TransportKind::Http));
        // The validator would take this for stdio; a connection uses HTTP.
        let both = object(vec![
            ("type", text("stdio")),
            ("command", text("npx")),
            ("url", text("https://x")),
        ]);
        assert_eq!(transport_of(&both, false), Some(TransportKind::Http));
        let stdio = object(vec![("command", text("npx"))]);
        assert_eq!(transport_of(&stdio, false), Some(TransportKind::Stdio));
        let sse = object(vec![("type", text("sse")), ("url", text("https://x"))]);
        assert_eq!(
            transport_of(&sse, true),
            None,
            "a legacy SSE entry has no transport"
        );
        let empty = object(vec![]);
        assert_eq!(transport_of(&empty, false), None);
    }

    #[test]
    fn a_server_is_described_from_its_entry() {
        let internals = McpConfigReadInternals {
            validate: &ok_validate,
            is_command_config_value: &command,
            get_config_value_env_var_names: &names,
        };
        let maskers = Maskers {
            mask_command: &no_mask_command,
            mask_args: &no_mask_args,
            mask_url: &no_mask_url,
        };
        let context = DescribeContext {
            internals: Some(&internals),
            auth_state: None,
            reveal_project_commands: false,
            maskers: &maskers,
            oauth_store_keys: &store_keys,
            sign: &sign,
        };
        let value = object(vec![
            ("command", text("npx")),
            ("args", ConfigValue::Array(vec![text("-y"), text("chrome")])),
            ("description", text("Chrome tools")),
            (
                "env",
                object(vec![
                    ("API_KEY", text("${API_KEY}")),
                    ("RUN", text("!date")),
                ]),
            ),
            ("exposure", text("direct")),
        ]);
        let described = describe_server(
            "docs",
            &value,
            McpScope::Global,
            "/agent/mcp.json",
            &context,
        );
        let info = &described.info;
        assert!(described.loads);
        assert!(info.validated);
        assert_eq!(info.enabled, true);
        assert_eq!(info.command.as_deref(), Some("npx"));
        assert_eq!(
            info.args.as_ref().unwrap(),
            &vec!["-y".to_string(), "chrome".to_string()]
        );
        assert_eq!(info.description.as_deref(), Some("Chrome tools"));
        assert_eq!(
            info.env_names,
            vec!["API_KEY".to_string(), "RUN".to_string()]
        );
        assert_eq!(info.transport, Some(TransportKind::Stdio));
        assert_eq!(info.exposure.as_deref(), Some("direct"));
        assert_eq!(
            info.command_fields,
            vec![McpConfigFieldRef {
                kind: ConfigFieldKind::Env,
                name: Some("RUN".to_string())
            }]
        );
        assert_eq!(info.variable_references.len(), 1);
        assert_eq!(
            info.variable_references[0].variables,
            vec!["API_KEY".to_string()]
        );
        assert!(!info.masked);
        assert!(info.config_key.starts_with("hmac:"));
    }

    #[test]
    fn a_disabled_entry_and_an_unvalidated_one() {
        let maskers = Maskers {
            mask_command: &no_mask_command,
            mask_args: &no_mask_args,
            mask_url: &no_mask_url,
        };
        let context = DescribeContext {
            internals: None,
            auth_state: None,
            reveal_project_commands: false,
            maskers: &maskers,
            oauth_store_keys: &store_keys,
            sign: &sign,
        };
        let value = object(vec![
            ("command", text("npx")),
            ("enabled", ConfigValue::Bool(false)),
        ]);
        let described = describe_server(
            "docs",
            &value,
            McpScope::Global,
            "/agent/mcp.json",
            &context,
        );
        assert!(!described.info.validated);
        assert!(!described.info.enabled);
        assert!(described.loads);
        let refused: &dyn Fn(&str, &ConfigValue) -> Result<ConfigValue, String> =
            &|name: &str, _value: &ConfigValue| {
                Err(format!("server \"{name}\": command or url is required"))
            };
        let internals = McpConfigReadInternals {
            validate: refused,
            is_command_config_value: &command,
            get_config_value_env_var_names: &names,
        };
        let context = DescribeContext {
            internals: Some(&internals),
            auth_state: None,
            reveal_project_commands: false,
            maskers: &maskers,
            oauth_store_keys: &store_keys,
            sign: &sign,
        };
        let described = describe_server(
            "docs",
            &value,
            McpScope::Global,
            "/agent/mcp.json",
            &context,
        );
        assert!(!described.loads);
        assert_eq!(
            described.info.invalid_error.as_deref(),
            Some("server \"docs\": command or url is required")
        );
    }

    #[test]
    fn a_project_entry_is_shown_as_written_until_trusted() {
        let maskers = Maskers {
            mask_command: &|_| ("•••".to_string(), true),
            mask_args: &|args: &[String]| (vec!["•••".to_string(); args.len()], true),
            mask_url: &no_mask_url,
        };
        let value = object(vec![
            ("command", text("npx")),
            ("args", ConfigValue::Array(vec![text("-y"), text("tool")])),
        ]);
        let untrusted = DescribeContext {
            internals: None,
            auth_state: None,
            reveal_project_commands: true,
            maskers: &maskers,
            oauth_store_keys: &store_keys,
            sign: &sign,
        };
        let described = describe_server(
            "repo",
            &value,
            McpScope::Project,
            "/repo/.pi/mcp.json",
            &untrusted,
        );
        assert_eq!(described.info.command.as_deref(), Some("npx"));
        assert_eq!(
            described.info.args.as_ref().unwrap(),
            &vec!["-y".to_string(), "tool".to_string()]
        );
        assert!(!described.info.masked);

        let trusted = DescribeContext {
            internals: None,
            auth_state: None,
            reveal_project_commands: false,
            maskers: &maskers,
            oauth_store_keys: &store_keys,
            sign: &sign,
        };
        let described = describe_server(
            "repo",
            &value,
            McpScope::Project,
            "/repo/.pi/mcp.json",
            &trusted,
        );
        assert_eq!(described.info.command.as_deref(), Some("•••"));
        assert!(described.info.masked);
    }

    #[test]
    fn a_project_entry_replaces_or_overrides_a_global_one() {
        let maskers = Maskers {
            mask_command: &no_mask_command,
            mask_args: &no_mask_args,
            mask_url: &no_mask_url,
        };
        let parse = |source: &str| -> Result<ConfigValue, String> {
            Ok(match source {
                "global" => object(vec![(
                    "mcpServers",
                    object(vec![
                        (
                            "docs",
                            object(vec![("command", text("npx")), ("url", text("https://a"))]),
                        ),
                        (
                            "chrome",
                            object(vec![
                                ("command", text("chrome")),
                                ("url", text("https://b")),
                            ]),
                        ),
                    ]),
                )]),
                "project" => object(vec![(
                    "mcpServers",
                    object(vec![
                        ("docs", object(vec![("command", text("other"))])),
                        (
                            "chrome",
                            object(vec![("enabled", ConfigValue::Bool(false))]),
                        ),
                    ]),
                )]),
                _ => object(vec![]),
            })
        };
        let internals = McpConfigReadInternals {
            validate: &ok_validate,
            is_command_config_value: &command,
            get_config_value_env_var_names: &names,
        };
        let context = DescribeContext {
            internals: Some(&internals),
            auth_state: None,
            reveal_project_commands: false,
            maskers: &maskers,
            oauth_store_keys: &store_keys,
            sign: &sign,
        };
        let roots = vec!["/repo".to_string()];
        let read = read_mcp_server_configs(&McpConfigReadOptions {
            agent_dir: "/agent",
            project: Some(("/repo", &roots)),
            internals: Some(&internals),
            project_untrusted: false,
            context: &context,
            global_text: Some("global".to_string()),
            global_problems: Vec::new(),
            project_text: Some("project".to_string()),
            project_problems: Vec::new(),
            project_real_path: None,
            global_real_path: None,
            parse: &parse,
        });
        assert_eq!(read.files.len(), 2);
        assert!(read.files[0].exists);
        assert!(read.files[1].exists);
        let by_name = |name: &str, scope: McpScope| {
            read.servers
                .iter()
                .find(|server| server.name == name && server.scope == scope)
                .unwrap()
        };
        assert!(by_name("docs", McpScope::Global).shadowed_by_project);
        assert!(by_name("docs", McpScope::Project).replaces_global);
        let overridden = by_name("chrome", McpScope::Project);
        assert_eq!(
            overridden.override_keys.as_ref().unwrap(),
            &vec!["enabled".to_string()]
        );
        assert!(
            !overridden.enabled,
            "the override's enabled is what connects"
        );
        assert_eq!(
            overridden.command.as_deref(),
            Some("chrome"),
            "the global entry's command"
        );
        assert!(by_name("chrome", McpScope::Global).overridden_by_project);
        assert!(by_name("chrome", McpScope::Global).enabled);
    }

    #[test]
    fn a_namespace_clash_is_refused_as_the_loader_refuses_it() {
        let maskers = Maskers {
            mask_command: &no_mask_command,
            mask_args: &no_mask_args,
            mask_url: &no_mask_url,
        };
        let parse = |_: &str| -> Result<ConfigValue, String> {
            Ok(object(vec![(
                "mcpServers",
                object(vec![
                    ("a-b", object(vec![("command", text("one"))])),
                    ("a_b", object(vec![("command", text("two"))])),
                ]),
            )]))
        };
        let internals = McpConfigReadInternals {
            validate: &ok_validate,
            is_command_config_value: &command,
            get_config_value_env_var_names: &names,
        };
        let context = DescribeContext {
            internals: Some(&internals),
            auth_state: None,
            reveal_project_commands: false,
            maskers: &maskers,
            oauth_store_keys: &store_keys,
            sign: &sign,
        };
        let read = read_mcp_server_configs(&McpConfigReadOptions {
            agent_dir: "/agent",
            project: None,
            internals: Some(&internals),
            project_untrusted: false,
            context: &context,
            global_text: Some("file".to_string()),
            global_problems: Vec::new(),
            project_text: None,
            project_problems: Vec::new(),
            project_real_path: None,
            global_real_path: None,
            parse: &parse,
        });
        let first = &read.servers[0];
        let second = &read.servers[1];
        assert_eq!(first.invalid_error, None);
        assert_eq!(
            second.invalid_error.as_deref(),
            Some("server \"a_b\" conflicts with \"a-b\"")
        );
    }

    #[test]
    fn a_project_entry_may_not_send_a_provider_token() {
        let maskers = Maskers {
            mask_command: &no_mask_command,
            mask_args: &no_mask_args,
            mask_url: &no_mask_url,
        };
        let value = object(vec![
            ("url", text("https://x")),
            ("auth", object(vec![("provider", text("openai"))])),
        ]);
        let context = DescribeContext {
            internals: None,
            auth_state: None,
            reveal_project_commands: false,
            maskers: &maskers,
            oauth_store_keys: &store_keys,
            sign: &sign,
        };
        let mut described = vec![describe_server(
            "repo",
            &value,
            McpScope::Project,
            "/repo/.pi/mcp.json",
            &context,
        )];
        refuse_as_loader_does(&mut described);
        assert_eq!(
            described[0].info.invalid_error.as_deref(),
            Some("server \"repo\": auth is only allowed in the global mcp.json")
        );
        assert!(!described[0].loads);
    }

    #[test]
    fn an_entry_is_read_from_its_file_for_a_route() {
        let parse = |_: &str| -> Result<ConfigValue, String> {
            Ok(object(vec![(
                "mcpServers",
                object(vec![("docs", object(vec![("command", text("npx"))]))]),
            )]))
        };
        let info = McpConfigFileInfo::new(McpScope::Global, "/agent/mcp.json".to_string());
        let read = read_mcp_server_entry(&info, Some("text"), "docs", &parse);
        assert!(matches!(read, McpServerEntryRead::Ok { .. }));
        let missing = read_mcp_server_entry(&info, Some("text"), "other", &parse);
        assert_eq!(
            missing,
            McpServerEntryRead::Err {
                reason: FileProblemReason::ServerMissing,
                error: "/agent/mcp.json does not define MCP server \"other\"".to_string(),
                path: "/agent/mcp.json".to_string()
            }
        );
    }

    #[test]
    fn availability_reports_the_first_reason() {
        assert_eq!(
            mcp_availability(Some("1"), Ok(()), Some(false), Some("/agent/settings.json")),
            McpAvailability {
                available: false,
                reason: Some("operator-disabled"),
                error: Some("PI_WEB_DISABLE_MCP is set".to_string()),
                detail: None,
                settings_path: None
            }
        );
        assert_eq!(
            mcp_availability(None, Err("no runtime"), Some(true), None).reason,
            Some("internals-unavailable")
        );
        assert_eq!(
            mcp_availability(None, Ok(()), Some(false), Some("/agent/settings.json"))
                .settings_path
                .as_deref(),
            Some("/agent/settings.json")
        );
        assert_eq!(mcp_availability(None, Ok(()), None, None).available, true);
    }
}


#[cfg(test)]
mod mcp_config_read_depth_tests {
    use super::*;

    fn text(value: &str) -> ConfigValue {
        ConfigValue::String(value.to_string())
    }

    #[test]
    fn config_paths_use_the_agent_and_project_locations() {
        assert_eq!(global_mcp_config_path("/home/u/.pi/agent/"), "/home/u/.pi/agent/mcp.json");
        assert_eq!(project_mcp_config_path("/repo/"), "/repo/.pi/mcp.json");
        assert!(has_parent_directory_segment("/repo/../secret"));
        assert!(!has_parent_directory_segment("/repo/.pi/mcp.json"));
        assert_eq!(McpScope::Global.as_str(), "global");
        assert_eq!(McpScope::Project.as_str(), "project");
    }

    #[test]
    fn a_resolved_file_honours_size_and_regular_file_checks() {
        let meta = FileMeta {
            is_file: true,
            size: 3,
            mode: 0o600,
        };
        assert_eq!(
            read_resolved_config_file(&meta, Some(3), |limit| {
                assert_eq!(limit, 4);
                Ok::<Vec<u8>, ()>(vec![b'a', b'b', b'c']).ok()
            }),
            ResolvedConfigFileRead::Ok {
                text: "abc".to_string(),
                mode: 0o600,
            }
        );
        let too_large = read_resolved_config_file(&meta, Some(2), |_| Some(vec![b'x'; 3]));
        assert!(matches!(
            too_large,
            ResolvedConfigFileRead::Err {
                reason: FileProblemReason::TooLarge,
                ..
            }
        ));
        let not_file = read_resolved_config_file(
            &FileMeta {
                is_file: false,
                size: 0,
                mode: 0,
            },
            None,
            |_| None,
        );
        assert!(matches!(
            not_file,
            ResolvedConfigFileRead::Err {
                reason: FileProblemReason::NotAFile,
                ..
            }
        ));
    }

    #[test]
    fn parsing_a_config_text_accepts_a_bom_and_records_the_codemode_flag() {
        let mut info = McpConfigFileInfo::new(McpScope::Global, "/agent/mcp.json".to_string());
        let entries = parse_config_text(
            &mut info,
            "\u{feff}{\"autoEnableCodemode\":true,\"mcpServers\":{\"docs\":{\"command\":\"npx\"}}}",
            |_| {
                Ok(ConfigValue::object(vec![
                    ("autoEnableCodemode".to_string(), ConfigValue::Bool(true)),
                    (
                        "mcpServers".to_string(),
                        ConfigValue::object(vec![(
                            "docs".to_string(),
                            ConfigValue::object(vec![("command".to_string(), text("npx"))]),
                        )]),
                    ),
                ]))
            },
        );
        assert_eq!(info.auto_enable_codemode, Some(true));
        assert!(info.problems.is_empty());
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].0, "docs");
    }

    #[test]
    fn parsing_reports_a_non_object_mcp_servers_field() {
        let mut info = McpConfigFileInfo::new(McpScope::Project, "/repo/.pi/mcp.json".to_string());
        let entries = parse_config_text(&mut info, "{}", |_| {
            Ok(ConfigValue::object(vec![(
                "mcpServers".to_string(),
                ConfigValue::Array(vec![]),
            )]))
        });
        assert!(entries.is_empty());
        assert_eq!(info.problems[0].reason, FileProblemReason::InvalidShape);
    }

    #[test]
    fn a_project_file_over_the_server_cap_is_refused() {
        let mut servers = Vec::new();
        for index in 0..=MCP_PROJECT_MAX_SERVERS {
            servers.push((
                format!("s{index}"),
                ConfigValue::object(vec![("command".to_string(), text("npx"))]),
            ));
        }
        let mut info = McpConfigFileInfo::new(McpScope::Project, "/repo/.pi/mcp.json".to_string());
        let entries = parse_config_text(&mut info, "{}", |_| {
            Ok(ConfigValue::object(vec![(
                "mcpServers".to_string(),
                ConfigValue::object(servers.clone()),
            )]))
        });
        assert!(entries.is_empty());
        assert_eq!(info.problems[0].reason, FileProblemReason::TooManyServers);
    }

    #[test]
    fn an_override_merges_over_the_global_entry_by_key() {
        let base = ConfigValue::object(vec![
            ("command".to_string(), text("npx")),
            ("cwd".to_string(), text("/old")),
        ]);
        let override_value = ConfigValue::object(vec![
            ("cwd".to_string(), text("/new")),
            ("exposure".to_string(), text("direct")),
        ]);
        let merged = merge_config(&base, &override_value);
        assert_eq!(merged.get("command"), Some(&text("npx")));
        assert_eq!(merged.get("cwd"), Some(&text("/new")));
        assert_eq!(merged.get("exposure"), Some(&text("direct")));
    }
}

/// `readMcpServerDefinition`: entry `name` of `scope` as the listing reads
/// it, with the config a session would connect; absent when not listed, and
/// the config absent when pi refuses the entry.
pub fn read_mcp_server_definition(
    described: &[DescribedServer],
    scope: McpScope,
    name: &str,
) -> Option<McpServerDefinition> {
    let found = described
        .iter()
        .find(|server| server.info.scope == scope && server.info.name == name)?;
    Some(McpServerDefinition {
        info: found.info.clone(),
        config: if found.info.invalid_error.is_none() {
            found.config.clone()
        } else {
            None
        },
    })
}

/// `ProjectMcpServers`: what a project's `.pi/mcp.json` declares.
#[derive(Clone, Debug, PartialEq)]
pub struct ProjectMcpServers {
    pub file: McpConfigFileInfo,
    pub servers: Vec<McpServerInfo>,
}

/// `readProjectMcpServers` over a finished `read_mcp_server_configs`: the
/// project file and its servers alone. The global file was read too, only
/// to tell which project entries replace a global one.
pub fn read_project_mcp_servers(read: McpConfigRead) -> Result<ProjectMcpServers, String> {
    let file = read
        .files
        .into_iter()
        .find(|info| info.scope == McpScope::Project)
        .ok_or_else(|| "the project file was not read".to_string())?;
    Ok(ProjectMcpServers {
        file,
        servers: read
            .servers
            .into_iter()
            .filter(|server| server.scope == McpScope::Project)
            .collect(),
    })
}

/// `readMcpOverview`'s listed files: a file whose servers are all listed —
/// statuses of names it no longer defines can go. The auto-enable problem
/// does not unlist a file.
pub fn mcp_listed_files(files: &[McpConfigFileInfo]) -> Vec<McpConfigFileInfo> {
    files
        .iter()
        .filter(|file| {
            !file
                .problems
                .iter()
                .any(|problem| problem.reason != FileProblemReason::AutoEnableCodemodeInvalid)
        })
        .cloned()
        .collect()
}

/// Whether sessions load the project's settings, as `readMcpOverview`
/// decides it: only a trust status that says trusted.
pub fn mcp_project_settings_load(trusted: Option<bool>) -> bool {
    trusted == Some(true)
}

/// The panel's rule for a project's servers being read
/// (`trust.decision === true`): anything else is untrusted.
pub fn mcp_project_untrusted(decision: Option<bool>) -> bool {
    decision != Some(true)
}

#[cfg(test)]
mod mcp_config_read_depth2_tests {
    use super::*;

    fn server(scope: McpScope, name: &str, invalid: Option<&str>) -> DescribedServer {
        let mut info = McpServerInfo::new(name, scope, "/mcp.json", "key".to_string());
        info.invalid_error = invalid.map(|error| error.to_string());
        DescribedServer {
            info,
            loads: invalid.is_none(),
            sends_provider_token: false,
            value: ConfigValue::Object(Vec::new()),
            config: Some(ConfigValue::Object(Vec::new())),
        }
    }

    #[test]
    fn definition_and_project_views() {
        let described = vec![
            server(McpScope::Global, "a", None),
            server(McpScope::Project, "a", Some("bad")),
        ];
        let definition = read_mcp_server_definition(&described, McpScope::Global, "a").unwrap();
        assert!(definition.config.is_some());
        let definition = read_mcp_server_definition(&described, McpScope::Project, "a").unwrap();
        assert!(definition.config.is_none());
        assert!(read_mcp_server_definition(&described, McpScope::Global, "zz").is_none());

        let mut project_file = McpConfigFileInfo::new(McpScope::Project, "/p/.pi/mcp.json".to_string());
        project_file.problems = vec![McpConfigFileProblem {
            reason: FileProblemReason::AutoEnableCodemodeInvalid,
            error: "x".to_string(),
        }];
        let read = McpConfigRead {
            files: vec![
                McpConfigFileInfo::new(McpScope::Global, "/g/mcp.json".to_string()),
                project_file,
            ],
            servers: described.iter().map(|server| server.info.clone()).collect(),
        };
        // The auto-enable problem alone keeps the file listed.
        assert_eq!(mcp_listed_files(&read.files).len(), 2);
        let project = read_project_mcp_servers(read).unwrap();
        assert_eq!(project.servers.len(), 1);
        assert_eq!(project.servers[0].scope, McpScope::Project);
        assert!(mcp_project_settings_load(Some(true)));
        assert!(!mcp_project_settings_load(None));
        assert!(mcp_project_untrusted(None));
        assert!(!mcp_project_untrusted(Some(true)));
    }
}
