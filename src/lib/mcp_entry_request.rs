//! Translated from pi-web `lib/mcp-entry-request.ts`: the checks a route makes before it
//! connects one `mcp.json` entry outside any session — Settings › MCP's Test
//! (`POST /api/mcp/test`) and its sign-in (`POST /api/mcp/sign-in`).
//!
//! Each starts a process or contacts a URL and may run a `!command` value, so each re-checks
//! everything a session's start would: the request is Pi Web's own, MCP is not off, the entry
//! is read from its file (never a config from the browser) and valid, it does not reference
//! PI_WEB_PASSWORD, and a project entry's folder is allowed and trusted.
//!
//! TODO(untranslated): `Request`/`Response.json` — the route's HTTP answer is `McpEntryRefusal`
//! (status + body), and the JSON body a request arrives as is a `ConfigValue`; no HTTP layer
//! here.
//! TODO(untranslated): `statSync`/`realpath`/`homedir()`/`getAgentDir()` — the file system and
//! the SDK's agent folder come in as `McpEntryChecks` callbacks and values.

use crate::lib::builtin_extensions::{is_mcp_disabled_by_operator, MCP_DISABLE_VARIABLE};
use crate::lib::mcp_config_values::{find_web_password_field, ConfigValue, McpConfigValueParsers};

pub const MODULE: &str = "lib/mcp-entry-request.ts";

/// `McpRefusalReason` from `lib/api-types.ts`, as the Settings › MCP routes use it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum McpRefusalReason {
    RequestDenied,
    ContentType,
    InvalidRequest,
    CwdInvalid,
    CwdDenied,
    CwdNotDirectory,
    McpOff,
    TrustUnreadable,
    ProjectUntrusted,
    ServerMissing,
    ServerInvalid,
    EntryNotObject,
    WebPassword,
    Internal,
}

impl McpRefusalReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::RequestDenied => "request-denied",
            Self::ContentType => "content-type",
            Self::InvalidRequest => "invalid-request",
            Self::CwdInvalid => "cwd-invalid",
            Self::CwdDenied => "cwd-denied",
            Self::CwdNotDirectory => "cwd-not-directory",
            Self::McpOff => "mcp-off",
            Self::TrustUnreadable => "trust-unreadable",
            Self::ProjectUntrusted => "project-untrusted",
            Self::ServerMissing => "server-missing",
            Self::ServerInvalid => "server-invalid",
            Self::EntryNotObject => "entry-not-object",
            Self::WebPassword => "web-password",
            Self::Internal => "internal",
        }
    }
}

/// `McpErrorResponse`'s body plus the status the route answers with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpEntryRefusal {
    pub status: u16,
    pub reason: McpRefusalReason,
    pub error: String,
    pub path: Option<String>,
    pub name: Option<String>,
}

pub fn mcp_entry_refusal(
    status: u16,
    reason: McpRefusalReason,
    error: &str,
    path: Option<&str>,
    name: Option<&str>,
) -> McpEntryRefusal {
    McpEntryRefusal {
        status,
        reason,
        error: error.to_string(),
        path: path.map(|path| path.to_string()),
        name: name.map(|name| name.to_string()),
    }
}

/// `isMcpEntryRefusal()`: a status number and a body object.
pub fn is_mcp_entry_refusal(status: u16, has_body: bool) -> bool {
    has_body && (100..600).contains(&status)
}

/// `{ cwd, allowedRoots }`: the panel's project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpRequestProject {
    pub cwd: String,
    pub allowed_roots: Vec<String>,
}

/// The scope of a file: the global `mcp.json` or a project's `.pi/mcp.json`
/// (`lib/mcp-config-read.ts` has the one definition).
pub use crate::lib::mcp_config_read::McpScope;

/// An entry a route may connect, as its file holds it.
#[derive(Clone, Debug, PartialEq)]
pub struct McpConnectableEntry {
    pub scope: McpScope,
    pub name: String,
    /// The panel's project, checked like any cwd.
    pub project: Option<McpRequestProject>,
    pub agent_dir: String,
    /// The configured path of its file, as `McpServerInfo.sourcePath` names it.
    pub source_path: String,
    /// The `configKey` GET reports for the entry.
    pub config_key: String,
    /// The entry as the SDK's validator returned it; for a project override, the global
    /// entry with its keys.
    pub config: ConfigValue,
    /// The folder the connection runs in: the panel's project when it has one, else the
    /// home folder (the CLI would use its own working directory).
    pub cwd: String,
}

/// `readMcpServerDefinition()`'s answer, as `readMcpServerConfig` reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct McpServerDefinition {
    pub config: Option<ConfigValue>,
    pub config_key: String,
    pub invalid_error: Option<String>,
}

/// What a session would connect for entry `name` of `scope`, read as the listing reads it:
/// the validator's copy, or for a project override the global entry with the override's
/// keys, and the `configKey` GET reports for it. `Err` is why pi refuses it: the validator's
/// reason, or what `loadMcpConfig()` skips beyond it (a name another entry's namespace
/// already has, `auth` in a project file, or an override with nothing to override).
pub fn read_mcp_server_config(
    listed: Option<McpServerDefinition>,
    name: &str,
) -> Result<(ConfigValue, String), String> {
    let Some(listed) = listed else {
        return Err(format!("MCP server \"{name}\" is not listed"));
    };
    if let Some(error) = listed.invalid_error {
        return Err(error);
    }
    let Some(config) = listed.config else {
        return Err(format!("MCP server \"{name}\" cannot be read"));
    };
    Ok((config, listed.config_key))
}

pub struct ValidateProjectDeps<'a> {
    pub allowed_roots: &'a [String],
    /// `isExistingFilePathAllowed()`.
    pub is_existing_file_path_allowed: &'a dyn Fn(&str, &[String]) -> bool,
    /// `resolve()`.
    pub resolve_path: &'a dyn Fn(&str) -> String,
    /// `statSync(cwd).isDirectory()`.
    pub is_directory: &'a dyn Fn(&str) -> bool,
}

/// The folder a request names as its project, checked alike by every route that takes one
/// for Settings › MCP or the trust dialog: absolute (400 `cwd-invalid`), inside the allowed
/// roots as given — a `..` is refused, not collapsed (403 `cwd-denied`) — and only then a
/// directory (400 `cwd-not-directory`), so a folder outside the roots gets the same answer
/// whether or not it exists.
pub fn validate_mcp_project(
    value: Option<&ConfigValue>,
    deps: &ValidateProjectDeps<'_>,
) -> Result<McpRequestProject, McpEntryRefusal> {
    let Some(text) = value.and_then(|value| value.as_str()) else {
        return Err(mcp_entry_refusal(
            400,
            McpRefusalReason::CwdInvalid,
            "cwd must be an absolute path",
            None,
            None,
        ));
    };
    if text.trim().is_empty() || !text.starts_with('/') {
        return Err(mcp_entry_refusal(
            400,
            McpRefusalReason::CwdInvalid,
            "cwd must be an absolute path",
            None,
            None,
        ));
    }
    if !(deps.is_existing_file_path_allowed)(text, deps.allowed_roots) {
        return Err(mcp_entry_refusal(
            403,
            McpRefusalReason::CwdDenied,
            "Access denied",
            None,
            None,
        ));
    }
    let cwd = (deps.resolve_path)(text);
    if !(deps.is_directory)(&cwd) {
        return Err(mcp_entry_refusal(
            400,
            McpRefusalReason::CwdNotDirectory,
            "cwd must be a directory",
            None,
            None,
        ));
    }
    Ok(McpRequestProject {
        cwd,
        allowed_roots: deps.allowed_roots.to_vec(),
    })
}

/// The SDK's internals, or MCP off as every Settings › MCP route reads it: the operator's
/// switch (`PI_WEB_DISABLE_MCP`), which nothing in the browser may override, or SDK modules
/// that cannot load. `-builtin:mcp` does not count: a project may reverse that setting, and
/// an explicit action still works. `doing` ends the operator's message ("so Pi Web …").
pub fn mcp_internals_or_refusal(
    doing: &str,
    environment: Option<&str>,
    internals: Result<(), &str>,
) -> Result<(), McpEntryRefusal> {
    if is_mcp_disabled_by_operator(environment) {
        return Err(mcp_entry_refusal(
            409,
            McpRefusalReason::McpOff,
            &format!("{MCP_DISABLE_VARIABLE} is set, so Pi Web {doing}"),
            None,
            None,
        ));
    }
    match internals {
        Ok(()) => Ok(()),
        Err(reason) => Err(mcp_entry_refusal(
            409,
            McpRefusalReason::McpOff,
            &format!("Pi Web cannot load the SDK's MCP modules: {reason}"),
            None,
            None,
        )),
    }
}

/// A server name a request may carry: a non-empty string of at most 1024 characters.
pub fn read_mcp_server_name(value: Option<&ConfigValue>) -> Option<String> {
    let text = value.and_then(|value| value.as_str())?;
    if text.is_empty() || text.len() > 1024 {
        return None;
    }
    Some(text.to_string())
}

/// `global` or `project`; `None` for anything else.
pub fn read_mcp_scope(value: Option<&ConfigValue>) -> Option<McpScope> {
    match value.and_then(|value| value.as_str()) {
        Some("global") => Some(McpScope::Global),
        Some("project") => Some(McpScope::Project),
        _ => None,
    }
}

/// `getProjectTrustStatus()`'s fields this module reads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProjectTrustStatus {
    pub decision: Option<bool>,
    pub decision_error: Option<String>,
}

/// Whether a decision, exact or inherited, trusts the project: the MCP host's rule
/// (`mayReadProjectConfigNow()`). Never `trusted`, which a folder with no trust-requiring
/// resources has without any decision; without this, a route would run an untrusted
/// repository's command. `None` when trusted.
pub fn mcp_project_trust_refusal(
    status: Result<ProjectTrustStatus, String>,
    untrusted_message: &str,
) -> Option<McpEntryRefusal> {
    match status {
        Err(error) => Some(mcp_entry_refusal(
            409,
            McpRefusalReason::TrustUnreadable,
            &error,
            None,
            None,
        )),
        Ok(status) => {
            if let Some(error) = status.decision_error {
                return Some(mcp_entry_refusal(
                    409,
                    McpRefusalReason::TrustUnreadable,
                    &error,
                    None,
                    None,
                ));
            }
            if status.decision != Some(true) {
                return Some(mcp_entry_refusal(
                    403,
                    McpRefusalReason::ProjectUntrusted,
                    untrusted_message,
                    None,
                    None,
                ));
            }
            None
        }
    }
}

/// `readMcpServerEntry()`'s answer: the raw entry and its file, or why not.
#[derive(Clone, Debug, PartialEq)]
pub enum McpServerEntryRead {
    Ok {
        value: ConfigValue,
        source_path: String,
    },
    Err {
        reason: McpRefusalReason,
        error: String,
        path: String,
    },
}

/// Everything `readConnectableMcpEntry()` asks of its surroundings.
pub struct McpEntryChecks<'a> {
    pub request_allowed: bool,
    pub json_content_type: bool,
    /// The parsed JSON body; `None` is invalid JSON.
    pub body: Option<&'a ConfigValue>,
    pub agent_dir: &'a str,
    pub home: &'a str,
    pub allowed_roots: &'a [String],
    pub is_existing_file_path_allowed: &'a dyn Fn(&str, &[String]) -> bool,
    pub resolve_path: &'a dyn Fn(&str) -> String,
    pub is_directory: &'a dyn Fn(&str) -> bool,
    pub environment: Option<&'a str>,
    /// `loadPiSdkInternals()`: `Err(reason)` when the SDK's MCP modules cannot load.
    pub internals: Result<(), &'a str>,
    pub trust_status: &'a dyn Fn(&str, &str) -> Result<ProjectTrustStatus, String>,
    pub read_entry: &'a dyn Fn(McpScope, &str, Option<&McpRequestProject>) -> McpServerEntryRead,
    pub read_definition:
        &'a dyn Fn(McpScope, &str, Option<&McpRequestProject>) -> Option<McpServerDefinition>,
    pub is_command_config_value: &'a dyn Fn(&str) -> bool,
    pub get_config_value_env_var_names: &'a dyn Fn(&str) -> Vec<String>,
}

/// Reads `{ scope, name, cwd? }` from a JSON POST and the entry it names, in the order a
/// refusal is most useful: origin (403 `request-denied`), JSON (415, 400 `invalid-request`),
/// the cwd (`cwd-*`; required for a project entry), MCP off (409 `mcp-off`:
/// `PI_WEB_DISABLE_MCP`, or SDK modules that cannot load; `-builtin:mcp` does not count, an
/// explicit action still works), the project's trust, then the entry: its file's problems,
/// missing (`server-missing`), not an object, refused by the SDK's validator
/// (`server-invalid`), or referencing PI_WEB_PASSWORD (`web-password`).
pub fn read_connectable_mcp_entry(
    checks: &McpEntryChecks<'_>,
) -> Result<McpConnectableEntry, McpEntryRefusal> {
    if !checks.request_allowed {
        return Err(mcp_entry_refusal(
            403,
            McpRefusalReason::RequestDenied,
            "Untrusted API request",
            None,
            None,
        ));
    }
    if !checks.json_content_type {
        return Err(mcp_entry_refusal(
            415,
            McpRefusalReason::ContentType,
            "Content-Type must be application/json",
            None,
            None,
        ));
    }
    let Some(body) = checks.body else {
        return Err(mcp_entry_refusal(
            400,
            McpRefusalReason::InvalidRequest,
            "Invalid JSON body",
            None,
            None,
        ));
    };
    if body.as_object().is_none() {
        return Err(mcp_entry_refusal(
            400,
            McpRefusalReason::InvalidRequest,
            "Expected a JSON object",
            None,
            None,
        ));
    }
    let scope = read_mcp_scope(body.get("scope"));
    let name = read_mcp_server_name(body.get("name"));
    let (Some(scope), Some(name)) = (scope, name) else {
        return Err(mcp_entry_refusal(
            400,
            McpRefusalReason::InvalidRequest,
            "scope must be \"global\" or \"project\", and name a server name",
            None,
            None,
        ));
    };

    let mut project: Option<McpRequestProject> = None;
    match body.get("cwd") {
        None | Some(ConfigValue::Undefined) | Some(ConfigValue::Null) => {}
        cwd => {
            let deps = ValidateProjectDeps {
                allowed_roots: checks.allowed_roots,
                is_existing_file_path_allowed: checks.is_existing_file_path_allowed,
                resolve_path: checks.resolve_path,
                is_directory: checks.is_directory,
            };
            project = Some(validate_mcp_project(cwd, &deps)?);
        }
    }
    if scope == McpScope::Project && project.is_none() {
        return Err(mcp_entry_refusal(
            400,
            McpRefusalReason::InvalidRequest,
            "A project server needs the project's cwd",
            None,
            None,
        ));
    }

    mcp_internals_or_refusal(
        "connects no MCP server",
        checks.environment,
        checks.internals,
    )?;

    if scope == McpScope::Project {
        if let Some(project) = &project {
            if let Some(refusal) = mcp_project_trust_refusal(
                (checks.trust_status)(&project.cwd, checks.agent_dir),
                "The project is not trusted, so Pi Web does not start its MCP servers",
            ) {
                return Err(refusal);
            }
        }
    }

    match (checks.read_entry)(scope, &name, project.as_ref()) {
        McpServerEntryRead::Err {
            reason,
            error,
            path,
        } => {
            let name = if reason == McpRefusalReason::ServerMissing {
                Some(name.as_str())
            } else {
                None
            };
            let status = if reason == McpRefusalReason::Internal {
                500
            } else {
                409
            };
            Err(mcp_entry_refusal(status, reason, &error, Some(&path), name))
        }
        McpServerEntryRead::Ok { value, source_path } => {
            if value.as_object().is_none() {
                return Err(mcp_entry_refusal(
                    409,
                    McpRefusalReason::EntryNotObject,
                    &format!(
                        "{source_path} defines MCP server \"{name}\" as something other than an object"
                    ),
                    None,
                    Some(&name),
                ));
            }
            let resolved = read_mcp_server_config(
                (checks.read_definition)(scope, &name, project.as_ref()),
                &name,
            );
            let (config, config_key) = match resolved {
                Ok(resolved) => resolved,
                Err(error) => {
                    return Err(mcp_entry_refusal(
                        409,
                        McpRefusalReason::ServerInvalid,
                        &error,
                        None,
                        Some(&name),
                    ))
                }
            };
            let parsers = McpConfigValueParsers {
                is_command_config_value: checks.is_command_config_value,
                get_config_value_env_var_names: checks.get_config_value_env_var_names,
            };
            if find_web_password_field(&config, &parsers).is_some() {
                return Err(mcp_entry_refusal(
                    409,
                    McpRefusalReason::WebPassword,
                    &format!(
                        "\"{name}\" references PI_WEB_PASSWORD, so Pi Web does not connect it"
                    ),
                    None,
                    Some(&name),
                ));
            }
            Ok(McpConnectableEntry {
                scope,
                name,
                project: project.clone(),
                agent_dir: checks.agent_dir.to_string(),
                source_path,
                config_key,
                config,
                cwd: project
                    .map(|project| project.cwd)
                    .unwrap_or_else(|| checks.home.to_string()),
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(value: &str) -> ConfigValue {
        ConfigValue::String(value.to_string())
    }

    #[test]
    fn the_refusal_shapes_match_the_source() {
        let refusal = mcp_entry_refusal(
            403,
            McpRefusalReason::CwdDenied,
            "Access denied",
            None,
            None,
        );
        assert_eq!(refusal.status, 403);
        assert_eq!(refusal.reason.as_str(), "cwd-denied");
        assert_eq!(refusal.error, "Access denied");
        assert_eq!(refusal.path, None);
        assert!(is_mcp_entry_refusal(403, true));
        assert!(!is_mcp_entry_refusal(403, false));
        assert!(!is_mcp_entry_refusal(99, true));
        assert_eq!(McpScope::Global.as_str(), "global");
        assert_eq!(McpRefusalReason::WebPassword.as_str(), "web-password");
    }

    #[test]
    fn a_server_must_be_listed_and_valid() {
        assert_eq!(
            read_mcp_server_config(None, "docs"),
            Err("MCP server \"docs\" is not listed".to_string())
        );
        assert_eq!(
            read_mcp_server_config(
                Some(McpServerDefinition {
                    config: None,
                    config_key: "k".to_string(),
                    invalid_error: None
                }),
                "docs"
            ),
            Err("MCP server \"docs\" cannot be read".to_string())
        );
        assert_eq!(
            read_mcp_server_config(
                Some(McpServerDefinition {
                    config: None,
                    config_key: "k".to_string(),
                    invalid_error: Some("\"docs\": bad".to_string())
                }),
                "docs"
            ),
            Err("\"docs\": bad".to_string())
        );
        let config = ConfigValue::object(vec![("command", text("npx"))]);
        assert_eq!(
            read_mcp_server_config(
                Some(McpServerDefinition {
                    config: Some(config.clone()),
                    config_key: "k".to_string(),
                    invalid_error: None
                }),
                "docs"
            ),
            Ok((config, "k".to_string()))
        );
    }

    #[test]
    fn a_project_must_be_absolute_allowed_and_a_directory() {
        let allowed =
            |path: &str, roots: &[String]| roots.iter().any(|root| path.starts_with(root.as_str()));
        let deps = ValidateProjectDeps {
            allowed_roots: &["/home/u".to_string()],
            is_existing_file_path_allowed: &allowed,
            resolve_path: &|path: &str| path.to_string(),
            is_directory: &|path: &str| path == "/home/u/repo",
        };
        assert_eq!(
            validate_mcp_project(None, &deps).unwrap_err().reason,
            McpRefusalReason::CwdInvalid
        );
        assert_eq!(
            validate_mcp_project(Some(&text("  ")), &deps)
                .unwrap_err()
                .reason,
            McpRefusalReason::CwdInvalid
        );
        assert_eq!(
            validate_mcp_project(Some(&text("repo")), &deps)
                .unwrap_err()
                .error,
            "cwd must be an absolute path"
        );
        assert_eq!(
            validate_mcp_project(Some(&text("/etc")), &deps)
                .unwrap_err()
                .status,
            403
        );
        assert_eq!(
            validate_mcp_project(Some(&text("/home/u/missing")), &deps)
                .unwrap_err()
                .reason,
            McpRefusalReason::CwdNotDirectory
        );
        assert_eq!(
            validate_mcp_project(Some(&text("/home/u/repo")), &deps).unwrap(),
            McpRequestProject {
                cwd: "/home/u/repo".to_string(),
                allowed_roots: vec!["/home/u".to_string()]
            }
        );
    }

    #[test]
    fn mcp_off_beats_a_missing_sdk() {
        assert_eq!(
            mcp_internals_or_refusal("connects no MCP server", Some("1"), Ok(()))
                .unwrap_err()
                .error,
            "PI_WEB_DISABLE_MCP is set, so Pi Web connects no MCP server"
        );
        assert_eq!(
            mcp_internals_or_refusal("connects no MCP server", None, Err("no runtime"))
                .unwrap_err()
                .error,
            "Pi Web cannot load the SDK's MCP modules: no runtime"
        );
        assert_eq!(
            mcp_internals_or_refusal("connects no MCP server", None, Ok(())),
            Ok(())
        );
    }

    #[test]
    fn a_name_is_short_and_a_scope_is_known() {
        assert_eq!(
            read_mcp_server_name(Some(&text("docs"))),
            Some("docs".to_string())
        );
        assert_eq!(read_mcp_server_name(Some(&text(""))), None);
        assert_eq!(read_mcp_server_name(None), None);
        assert_eq!(read_mcp_server_name(Some(&text(&"x".repeat(1025)))), None);
        assert_eq!(
            read_mcp_scope(Some(&text("global"))),
            Some(McpScope::Global)
        );
        assert_eq!(
            read_mcp_scope(Some(&text("project"))),
            Some(McpScope::Project)
        );
        assert_eq!(read_mcp_scope(Some(&text("other"))), None);
    }

    #[test]
    fn trust_is_read_as_a_decision() {
        assert_eq!(
            mcp_project_trust_refusal(
                Ok(ProjectTrustStatus {
                    decision: Some(true),
                    decision_error: None
                }),
                "untrusted"
            ),
            None
        );
        assert_eq!(
            mcp_project_trust_refusal(
                Ok(ProjectTrustStatus {
                    decision: None,
                    decision_error: None
                }),
                "untrusted"
            )
            .unwrap()
            .status,
            403
        );
        assert_eq!(
            mcp_project_trust_refusal(
                Ok(ProjectTrustStatus {
                    decision: Some(true),
                    decision_error: Some("cannot read trust.json".to_string())
                }),
                "untrusted"
            )
            .unwrap()
            .reason,
            McpRefusalReason::TrustUnreadable
        );
        assert_eq!(
            mcp_project_trust_refusal(Err("boom".to_string()), "untrusted")
                .unwrap()
                .error,
            "boom"
        );
    }

    struct Fixture {
        trust: Box<dyn Fn(&str, &str) -> Result<ProjectTrustStatus, String>>,
        entry: Box<dyn Fn(McpScope, &str, Option<&McpRequestProject>) -> McpServerEntryRead>,
        definition:
            Box<dyn Fn(McpScope, &str, Option<&McpRequestProject>) -> Option<McpServerDefinition>>,
    }

    impl Fixture {
        fn new() -> Self {
            Self {
                trust: Box::new(|_, _| {
                    Ok(ProjectTrustStatus {
                        decision: Some(true),
                        decision_error: None,
                    })
                }),
                entry: Box::new(|_, _name, _| McpServerEntryRead::Ok {
                    value: ConfigValue::object(vec![("command", text("npx"))]),
                    source_path: "/agent/mcp.json".to_string(),
                }),
                definition: Box::new(|_, _, _| {
                    Some(McpServerDefinition {
                        config: Some(ConfigValue::object(vec![("command", text("npx"))])),
                        config_key: "key".to_string(),
                        invalid_error: None,
                    })
                }),
            }
        }
    }

    fn checks<'a>(fixture: &'a Fixture, body: &'a ConfigValue) -> McpEntryChecks<'a> {
        McpEntryChecks {
            request_allowed: true,
            json_content_type: true,
            body: Some(body),
            agent_dir: "/agent",
            home: "/home/u",
            allowed_roots: &[],
            is_existing_file_path_allowed: &|_, _| true,
            resolve_path: &|path| path.to_string(),
            is_directory: &|_| true,
            environment: None,
            internals: Ok(()),
            trust_status: &*fixture.trust,
            read_entry: &*fixture.entry,
            read_definition: &*fixture.definition,
            is_command_config_value: &|value| value.starts_with('!'),
            get_config_value_env_var_names: &|_| Vec::new(),
        }
    }

    fn global_body(name: &str) -> ConfigValue {
        ConfigValue::object(vec![("scope", text("global")), ("name", text(name))])
    }

    #[test]
    fn a_connectable_entry_comes_back_with_its_config() {
        let fixture = Fixture::new();
        let body = global_body("docs");
        let entry = read_connectable_mcp_entry(&checks(&fixture, &body)).unwrap();
        assert_eq!(entry.scope, McpScope::Global);
        assert_eq!(entry.name, "docs");
        assert_eq!(entry.source_path, "/agent/mcp.json");
        assert_eq!(entry.config_key, "key");
        assert_eq!(
            entry.cwd, "/home/u",
            "without a project the home folder is used"
        );
        assert_eq!(entry.project, None);
        assert_eq!(entry.agent_dir, "/agent");
    }

    #[test]
    fn the_checks_run_in_the_documented_order() {
        let fixture = Fixture::new();
        let body = global_body("docs");

        let mut denied = checks(&fixture, &body);
        denied.request_allowed = false;
        assert_eq!(
            read_connectable_mcp_entry(&denied).unwrap_err().reason,
            McpRefusalReason::RequestDenied
        );

        let mut not_json = checks(&fixture, &body);
        not_json.json_content_type = false;
        assert_eq!(
            read_connectable_mcp_entry(&not_json).unwrap_err().status,
            415
        );

        let mut invalid = checks(&fixture, &body);
        invalid.body = None;
        assert_eq!(
            read_connectable_mcp_entry(&invalid).unwrap_err().error,
            "Invalid JSON body"
        );

        let not_object = ConfigValue::Array(Vec::new());
        assert_eq!(
            read_connectable_mcp_entry(&checks(&fixture, &not_object))
                .unwrap_err()
                .error,
            "Expected a JSON object"
        );

        let bad_scope = ConfigValue::object(vec![("scope", text("other")), ("name", text("docs"))]);
        assert_eq!(
            read_connectable_mcp_entry(&checks(&fixture, &bad_scope))
                .unwrap_err()
                .error,
            "scope must be \"global\" or \"project\", and name a server name"
        );

        let project_without_cwd =
            ConfigValue::object(vec![("scope", text("project")), ("name", text("docs"))]);
        assert_eq!(
            read_connectable_mcp_entry(&checks(&fixture, &project_without_cwd))
                .unwrap_err()
                .error,
            "A project server needs the project's cwd"
        );

        let mut mcp_off = checks(&fixture, &body);
        mcp_off.environment = Some("yes");
        assert_eq!(
            read_connectable_mcp_entry(&mcp_off).unwrap_err().reason,
            McpRefusalReason::McpOff
        );
    }

    #[test]
    fn a_project_entry_needs_a_trusted_folder() {
        let fixture = Fixture::new();
        let body = ConfigValue::object(vec![
            ("scope", text("project")),
            ("name", text("docs")),
            ("cwd", text("/home/u/repo")),
        ]);
        let entry = read_connectable_mcp_entry(&checks(&fixture, &body)).unwrap();
        assert_eq!(entry.cwd, "/home/u/repo");
        assert_eq!(
            entry.project,
            Some(McpRequestProject {
                cwd: "/home/u/repo".to_string(),
                allowed_roots: Vec::new()
            })
        );

        let untrusted: Box<dyn Fn(&str, &str) -> Result<ProjectTrustStatus, String>> =
            Box::new(|_, _| {
                Ok(ProjectTrustStatus {
                    decision: Some(false),
                    decision_error: None,
                })
            });
        let fixture = Fixture {
            trust: untrusted,
            ..Fixture::new()
        };
        assert_eq!(
            read_connectable_mcp_entry(&checks(&fixture, &body))
                .unwrap_err()
                .status,
            403
        );
    }

    #[test]
    fn the_entrys_file_problems_are_passed_through() {
        let fixture = Fixture::new();
        let body = global_body("docs");
        let missing: Box<dyn Fn(McpScope, &str, Option<&McpRequestProject>) -> McpServerEntryRead> =
            Box::new(|_, name, _| McpServerEntryRead::Err {
                reason: McpRefusalReason::ServerMissing,
                error: format!("/agent/mcp.json does not define MCP server \"{name}\""),
                path: "/agent/mcp.json".to_string(),
            });
        let fixture = Fixture {
            entry: missing,
            ..fixture
        };
        let refusal = read_connectable_mcp_entry(&checks(&fixture, &body)).unwrap_err();
        assert_eq!(refusal.reason, McpRefusalReason::ServerMissing);
        assert_eq!(refusal.status, 409);
        assert_eq!(refusal.path.as_deref(), Some("/agent/mcp.json"));
        assert_eq!(refusal.name.as_deref(), Some("docs"));

        let internal: Box<
            dyn Fn(McpScope, &str, Option<&McpRequestProject>) -> McpServerEntryRead,
        > = Box::new(|_, _, _| McpServerEntryRead::Err {
            reason: McpRefusalReason::Internal,
            error: "boom".to_string(),
            path: "/agent/mcp.json".to_string(),
        });
        let fixture = Fixture {
            entry: internal,
            ..Fixture::new()
        };
        assert_eq!(
            read_connectable_mcp_entry(&checks(&fixture, &body))
                .unwrap_err()
                .status,
            500
        );
    }

    #[test]
    fn an_entry_that_is_not_an_object_or_is_invalid_is_refused() {
        let fixture = Fixture::new();
        let body = global_body("docs");
        let not_object: Box<
            dyn Fn(McpScope, &str, Option<&McpRequestProject>) -> McpServerEntryRead,
        > = Box::new(|_, _, _| McpServerEntryRead::Ok {
            value: ConfigValue::String("npx".to_string()),
            source_path: "/agent/mcp.json".to_string(),
        });
        let fixture = Fixture {
            entry: not_object,
            ..fixture
        };
        let refusal = read_connectable_mcp_entry(&checks(&fixture, &body)).unwrap_err();
        assert_eq!(refusal.reason, McpRefusalReason::EntryNotObject);
        assert_eq!(
            refusal.error,
            "/agent/mcp.json defines MCP server \"docs\" as something other than an object"
        );

        let fixture = Fixture::new();
        let invalid: Box<
            dyn Fn(McpScope, &str, Option<&McpRequestProject>) -> Option<McpServerDefinition>,
        > = Box::new(|_, _, _| {
            Some(McpServerDefinition {
                config: None,
                config_key: String::new(),
                invalid_error: Some("\"docs\": bad".to_string()),
            })
        });
        let fixture = Fixture {
            definition: invalid,
            ..fixture
        };
        let refusal = read_connectable_mcp_entry(&checks(&fixture, &body)).unwrap_err();
        assert_eq!(refusal.reason, McpRefusalReason::ServerInvalid);
        assert_eq!(refusal.error, "\"docs\": bad");
    }

    #[test]
    fn an_entry_reading_the_password_is_refused() {
        let fixture = Fixture::new();
        let body = global_body("docs");
        let password_entry: Box<
            dyn Fn(McpScope, &str, Option<&McpRequestProject>) -> McpServerEntryRead,
        > = Box::new(|_, _, _| McpServerEntryRead::Ok {
            value: ConfigValue::object(vec![(
                "env",
                ConfigValue::object(vec![("KEY", text("${PI_WEB_PASSWORD}"))]),
            )]),
            source_path: "/agent/mcp.json".to_string(),
        });
        let password_definition: Box<
            dyn Fn(McpScope, &str, Option<&McpRequestProject>) -> Option<McpServerDefinition>,
        > = Box::new(|_, _, _| {
            Some(McpServerDefinition {
                config: Some(ConfigValue::object(vec![(
                    "env",
                    ConfigValue::object(vec![("KEY", text("${PI_WEB_PASSWORD}"))]),
                )])),
                config_key: "k".to_string(),
                invalid_error: None,
            })
        });
        let fixture = Fixture {
            entry: password_entry,
            definition: password_definition,
            ..fixture
        };
        let mut checks = checks(&fixture, &body);
        checks.get_config_value_env_var_names = &|value: &str| {
            value
                .trim_matches(|c: char| c == '$' || c == '{' || c == '}')
                .split('}')
                .map(|part| part.to_string())
                .collect()
        };
        let refusal = read_connectable_mcp_entry(&checks).unwrap_err();
        assert_eq!(refusal.reason, McpRefusalReason::WebPassword);
        assert_eq!(
            refusal.error,
            "\"docs\" references PI_WEB_PASSWORD, so Pi Web does not connect it"
        );
    }
}


#[cfg(test)]
mod mcp_entry_request_depth_tests {
    use super::*;

    fn text(value: &str) -> ConfigValue {
        ConfigValue::String(value.to_string())
    }

    #[test]
    fn refusal_and_body_shape_match_the_route_contract() {
        let refusal = mcp_entry_refusal(
            403,
            McpRefusalReason::RequestDenied,
            "Untrusted API request",
            None,
            None,
        );
        assert_eq!(refusal.status, 403);
        assert_eq!(refusal.reason.as_str(), "request-denied");
        assert_eq!(refusal.error, "Untrusted API request");
        assert!(is_mcp_entry_refusal(403, true));
        assert!(!is_mcp_entry_refusal(403, false));
        assert!(!is_mcp_entry_refusal(99, true));
        assert!(!is_mcp_entry_refusal(600, true));
    }

    #[test]
    fn a_server_name_must_be_a_bounded_non_empty_string() {
        assert_eq!(read_mcp_server_name(Some(&text("docs"))), Some("docs".to_string()));
        assert_eq!(read_mcp_server_name(Some(&text(""))), None);
        assert_eq!(read_mcp_server_name(Some(&ConfigValue::Number(1.0))), None);
        assert_eq!(read_mcp_server_name(None), None);
        assert!(read_mcp_server_name(Some(&text(&"a".repeat(1024)))).is_some());
        assert!(read_mcp_server_name(Some(&text(&"a".repeat(1025)))).is_none());
    }

    #[test]
    fn scopes_accept_only_global_and_project() {
        assert_eq!(read_mcp_scope(Some(&text("global"))), Some(McpScope::Global));
        assert_eq!(read_mcp_scope(Some(&text("project"))), Some(McpScope::Project));
        assert_eq!(read_mcp_scope(Some(&text("local"))), None);
        assert_eq!(read_mcp_scope(None), None);
    }

    #[test]
    fn a_project_must_be_absolute_allowed_and_a_directory() {
        let deps = ValidateProjectDeps {
            allowed_roots: &["/repo".to_string()],
            is_existing_file_path_allowed: &|path, roots| {
                roots.iter().any(|root| path.starts_with(root))
            },
            resolve_path: &|path| path.to_string(),
            is_directory: &|path| path == "/repo",
        };
        assert!(validate_mcp_project(Some(&text("relative")), &deps).is_err());
        let denied = validate_mcp_project(Some(&text("/other")), &deps).unwrap_err();
        assert_eq!(denied.reason, McpRefusalReason::CwdDenied);
        let not_dir = validate_mcp_project(Some(&text("/repo/file")), &deps).unwrap_err();
        assert_eq!(not_dir.reason, McpRefusalReason::CwdNotDirectory);
        let project = validate_mcp_project(Some(&text("/repo")), &deps).unwrap();
        assert_eq!(project.cwd, "/repo");
        assert_eq!(project.allowed_roots, vec!["/repo".to_string()]);
    }

    #[test]
    fn trust_refusals_distinguish_unreadable_and_untrusted() {
        assert_eq!(
            mcp_project_trust_refusal(Err("boom".to_string()), "not trusted")
                .unwrap()
                .reason,
            McpRefusalReason::TrustUnreadable
        );
        assert_eq!(
            mcp_project_trust_refusal(
                Ok(ProjectTrustStatus {
                    decision: None,
                    decision_error: Some("bad trust".to_string()),
                }),
                "not trusted",
            )
            .unwrap()
            .reason,
            McpRefusalReason::TrustUnreadable
        );
        assert_eq!(
            mcp_project_trust_refusal(
                Ok(ProjectTrustStatus {
                    decision: Some(false),
                    decision_error: None,
                }),
                "not trusted",
            )
            .unwrap()
            .reason,
            McpRefusalReason::ProjectUntrusted
        );
        assert!(mcp_project_trust_refusal(
            Ok(ProjectTrustStatus {
                decision: Some(true),
                decision_error: None,
            }),
            "not trusted",
        )
        .is_none());
    }
}

/// The HTTP answer a refusal route sends: status plus JSON body text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpRefusalHttpResponse {
    pub status: u16,
    pub body: String,
}

fn refusal_body_json(error: &str, reason: McpRefusalReason, path: Option<&str>, name: Option<&str>) -> String {
    let mut fields = vec![
        format!("\"error\":{}", crate::lib::builtin_extensions::json_string(error)),
        format!("\"reason\":{}", crate::lib::builtin_extensions::json_string(reason.as_str())),
    ];
    if let Some(path) = path {
        fields.push(format!("\"path\":{}", crate::lib::builtin_extensions::json_string(path)));
    }
    if let Some(name) = name {
        fields.push(format!("\"name\":{}", crate::lib::builtin_extensions::json_string(name)));
    }
    format!("{{{}}}", fields.join(","))
}

/// `mcpRefusalResponse`: `{ error, reason, ...params }` at `status`.
pub fn mcp_refusal_response(
    status: u16,
    reason: McpRefusalReason,
    error: &str,
    path: Option<&str>,
    name: Option<&str>,
) -> McpRefusalHttpResponse {
    McpRefusalHttpResponse { status, body: refusal_body_json(error, reason, path, name) }
}

/// `mcpEntryRefusalResponse`: the refusal's own body at its status.
pub fn mcp_entry_refusal_response(refusal: &McpEntryRefusal) -> McpRefusalHttpResponse {
    mcp_refusal_response(refusal.status, refusal.reason, &refusal.error, refusal.path.as_deref(), refusal.name.as_deref())
}

#[cfg(test)]
mod mcp_entry_request_depth2_tests {
    use super::*;

    #[test]
    fn refusal_responses_carry_status_and_body() {
        let response = mcp_refusal_response(403, McpRefusalReason::ProjectUntrusted, "no", Some("/p"), None);
        assert_eq!(response.status, 403);
        assert_eq!(response.body, r#"{"error":"no","reason":"project-untrusted","path":"/p"}"#);
        let refusal = mcp_entry_refusal(404, McpRefusalReason::ServerMissing, "gone", None, Some("s"));
        assert_eq!(mcp_entry_refusal_response(&refusal).body, r#"{"error":"gone","reason":"server-missing","name":"s"}"#);
    }
}

