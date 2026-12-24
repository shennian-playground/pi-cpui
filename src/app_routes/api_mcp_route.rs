//! Translated from pi-web app/api/mcp/route.ts (route core).
//!
//! Settings › MCP (ADR 0006). GET reads files
//! only: it never spawns a server, opens a
//! connection, or runs a `!command` value, so
//! it lists an untrusted project's servers as
//! safely as the global ones. Without `cwd`
//! it lists the global file alone; Settings
//! › MCP does not need a project.
//!
//! POST changes one file through
//! `lib/mcp-config-file.ts` (locked, atomic,
//! the SDK editor's bytes) and answers with
//! the overview GET would give, so the panel
//! replaces its listing without a second
//! request. Open sessions apply a change at
//! their next message, when their MCP host
//! reads the files again. `sign-out` changes
//! `mcp-auth.json` instead, as `pi mcp logout`
//! does. `add` parses pasted text again with
//! the importer the panel previewed it with
//! (`lib/mcp-add.ts`), and for a fresh folder
//! trusts it in the same step.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/mcp/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const MCP_DYNAMIC: &str = "force-dynamic";

/// `const MAX_BULK_SERVERS = 500` — a group
/// switch's server list limit.
pub const MAX_BULK_SERVERS: usize = 500;

/// `MCP_ADD_MAX_TEXT` from lib/mcp-add.ts.
pub const MCP_ADD_MAX_TEXT: usize = 256 * 1024;

/// `confirmHostEnv`'s length cap.
pub const CONFIRM_HOST_ENV_MAX: usize = 100;

/// `undo` token length cap.
pub const UNDO_TOKEN_MAX: usize = 100;

/// `MCP_EXPOSURES` from lib/mcp-import-core.ts.
pub const MCP_EXPOSURES: [&str; 4] = [
    "codemode",
    "deferred",
    "direct",
    "hidden",
];

/// The POST actions, in the switch's order.
pub const MCP_ACTIONS: [&str; 9] = [
    "enable",
    "disable",
    "remove",
    "sign-out",
    "set-enabled",
    "set-exposure",
    "set-in-project",
    "undo",
    "add",
];

/// The error bodies the route answers with.
pub const MCP_UNTRUSTED: &str = "Untrusted API request";
pub const MCP_CONTENT_TYPE: &str = "Content-Type must be application/json";
pub const MCP_INVALID_JSON_BODY: &str = "Invalid JSON body";
pub const MCP_EXPECTED_OBJECT: &str = "Expected a JSON object";
pub const MCP_SCOPE_NAME: &str =
    "scope must be \"global\" or \"project\", and name a server name";
pub const MCP_SET_ENABLED: &str = "enabled must be a boolean, and servers a list of 1 to 500 { scope, name }";
pub const MCP_SET_EXPOSURE: &str =
    "scope must be \"global\" or \"project\", name a server name, and exposure one of codemode, deferred, direct, hidden";
pub const MCP_SET_IN_PROJECT: &str =
    "name must name a global server, and enabled be a boolean";
pub const MCP_UNDO_TOKEN: &str = "token must be the token a remove answered with";
pub const MCP_ADD_TEXT: &str = "add needs text (at most 262144 characters), scope, and optionally values, secretReferences, server, name, rawPi, trustFolder and confirmHostEnv";
pub const MCP_ACTION: &str =
    "action must be add, enable, disable, remove, set-enabled, set-exposure, set-in-project, undo or sign-out";
pub const MCP_PROJECT_CWD: &str = "A project server needs the project's cwd";
pub const MCP_NOT_TRUSTED: &str =
    "The project is not trusted, so its .pi/mcp.json is not changed";
pub const MCP_NO_PROJECT_FILE: &str = "No project file to write to";
pub const MCP_NO_FILE: &str = "No file to write to";
pub const MCP_UNDO_UNAVAILABLE: &str =
    "Nothing to undo: the removal is unknown, already undone, or older than 60 seconds";

/// The scope of a server entry.
pub const MCP_SCOPES: [&str; 2] = ["global", "project"];

/// `readMcpScope`'s valid values.
pub fn is_mcp_scope(value: &str) -> bool {
    MCP_SCOPES.contains(&value)
}

/// `isMcpExposure`.
pub fn is_mcp_exposure(value: &str) -> bool {
    MCP_EXPOSURES.contains(&value)
}

/// One `{ scope, name }` reference.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct McpServerRef {
    pub scope: String,
    pub name: String,
}

impl McpServerRef {
    /// The map key: `${scope}\0${name}`.
    pub fn key(&self) -> String {
        format!("{}\0{}", self.scope, self.name)
    }
}

/// A typed refusal: the whole answer of a
/// request, or one server's result in a bulk
/// switch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpRefusal {
    pub status: u16,
    pub reason: String,
    pub error: String,
    pub params: Vec<(String, String)>,
}

impl McpRefusal {
    pub fn new(status: u16, reason: &str, error: &str) -> Self {
        McpRefusal { status, reason: reason.to_string(), error: error.to_string(), params: Vec::new() }
    }

    pub fn with_param(mut self, key: &str, value: &str) -> Self {
        self.params.push((key.to_string(), value.to_string()));
        self
    }

    /// The answer body, as `mcpRefusalResponse` builds it.
    pub fn response_body(&self) -> Vec<(String, String)> {
        let mut body = vec![
            ("status".to_string(), self.status.to_string()),
            ("error".to_string(), self.error.clone()),
            ("reason".to_string(), self.reason.clone()),
        ];
        body.extend(self.params.iter().cloned());
        body
    }

    /// One server's result in a bulk switch:
    /// `{ ...server, error, reason }`.
    pub fn item(&self, server: &McpServerRef) -> Vec<(String, String)> {
        vec![
            ("scope".to_string(), server.scope.clone()),
            ("name".to_string(), server.name.clone()),
            ("error".to_string(), self.error.clone()),
            ("reason".to_string(), self.reason.clone()),
        ]
    }
}

/// `readServerList`: an array of 1..=MAX_BULK_SERVERS
/// items, each a record with a valid scope and
/// a name, deduped by `scope\0name`.
pub fn read_server_list(value: Option<&Vec<McpServerRef>>) -> Option<Vec<McpServerRef>> {
    let value = value?;
    if value.is_empty() || value.len() > MAX_BULK_SERVERS {
        return None;
    }
    let mut seen: Vec<String> = Vec::new();
    let mut servers: Vec<McpServerRef> = Vec::new();
    for item in value {
        let key = item.key();
        if seen.contains(&key) {
            continue;
        }
        seen.push(key);
        servers.push(item.clone());
    }
    Some(servers)
}

/// `readAddRequest`'s shape checks, in source
/// order: text a string at most
/// `MCP_ADD_MAX_TEXT` long, a valid scope,
/// values and secretReferences present, `server`
/// a non-negative integer, `name`/`rawPi`/
/// `trustFolder` well-typed when present, and
/// `confirmHostEnv` an array of at most 100
/// strings.
pub fn read_add_request(
    text: Option<&str>,
    scope: Option<&str>,
    values_present: bool,
    secret_references_present: bool,
    server: Option<i64>,
    name_present: bool,
    name_valid: bool,
    raw_pi_present: bool,
    raw_pi_bool: bool,
    trust_folder_present: bool,
    trust_folder_bool: bool,
    confirm_host_env: Option<&[String]>,
) -> Result<(), McpRefusal> {
    let bad = text.map(|text| text.chars().count() > MCP_ADD_MAX_TEXT).unwrap_or(true)
        || scope.map(|scope| !is_mcp_scope(scope)).unwrap_or(true)
        || !values_present
        || !secret_references_present
        || server.map(|server| server < 0).unwrap_or(true)
        || (name_present && !name_valid)
        || (raw_pi_present && !raw_pi_bool)
        || (trust_folder_present && !trust_folder_bool)
        || confirm_host_env.map(|names| names.len() > CONFIRM_HOST_ENV_MAX).unwrap_or(true);
    if bad {
        Err(McpRefusal::new(400, "invalid-request", MCP_ADD_TEXT))
    } else {
        Ok(())
    }
}

/// `outcomeRefusal`: why the writer left one
/// server as it was, as a 409; None when it
/// now says what was asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpOutcome {
    Missing,
    NotAnObject,
    Refused,
    Switched,
}

pub fn outcome_refusal(outcome: McpOutcome, path: &str, name: &str) -> Option<McpRefusal> {
    match outcome {
        McpOutcome::Missing => Some(
            McpRefusal::new(409, "server-missing", &format!("{} does not define MCP server \"{}\"", path, name))
                .with_param("path", path)
                .with_param("name", name),
        ),
        McpOutcome::NotAnObject => Some(
            McpRefusal::new(
                409,
                "entry-not-object",
                &format!(
                    "{} defines MCP server \"{}\" as something other than an object, so it has nothing to switch",
                    path, name
                ),
            )
            .with_param("path", path)
            .with_param("name", name),
        ),
        McpOutcome::Refused => Some(
            McpRefusal::new(
                409,
                "web-password",
                &format!("\"{}\" references PI_WEB_PASSWORD, so Pi Web does not turn it on", name),
            )
            .with_param("name", name),
        ),
        McpOutcome::Switched => None,
    }
}

/// Where a write to `scope` goes. A project
/// file is written only while a decision,
/// exact or inherited, trusts the folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WriteTarget {
    Global { agent_dir: String },
    Project { cwd: String },
    Refused(McpRefusal),
}

pub fn write_target(scope: &str, project_cwd: Option<&str>, agent_dir: &str) -> WriteTarget {
    if scope == "global" {
        return WriteTarget::Global { agent_dir: agent_dir.to_string() };
    }
    let cwd = match project_cwd {
        Some(cwd) => cwd,
        None => {
            return WriteTarget::Refused(
                McpRefusal::new(400, "invalid-request", MCP_PROJECT_CWD),
            )
        }
    };
    // TODO(untranslated): mcpProjectTrustRefusal() from
    // lib/mcp-entry-request.ts decides the
    // untrusted-folder refusal.
    WriteTarget::Project { cwd: cwd.to_string() }
}

/// `writeRefusal`: 409 for a file state the
/// user can fix, 500 for anything else.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpConfigWriteError {
    pub reason: String,
    pub message: String,
    pub path: String,
    pub server_name: Option<String>,
}

pub fn write_refusal(error: Option<&McpConfigWriteError>) -> McpRefusal {
    match error {
        Some(error) => {
            let mut refusal = McpRefusal::new(500, "internal", &error.message);
            if error.reason == "unreadable" {
                return refusal.with_param("path", &error.path);
            }
            refusal.status = 409;
            refusal.reason = error.reason.clone();
            refusal = refusal.with_param("path", &error.path);
            if let Some(name) = &error.server_name {
                refusal = refusal.with_param("name", name);
            }
            refusal
        }
        None => McpRefusal::new(500, "internal", "error"),
    }
}

/// The POST action dispatch, in source order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpAction {
    Enable,
    Disable,
    Remove,
    SignOut,
    SetEnabled,
    SetExposure,
    SetInProject,
    Undo,
    Add,
    Unknown,
}

pub fn mcp_action(action: &str) -> McpAction {
    match action {
        "enable" => McpAction::Enable,
        "disable" => McpAction::Disable,
        "remove" => McpAction::Remove,
        "sign-out" => McpAction::SignOut,
        "set-enabled" => McpAction::SetEnabled,
        "set-exposure" => McpAction::SetExposure,
        "set-in-project" => McpAction::SetInProject,
        "undo" => McpAction::Undo,
        "add" => McpAction::Add,
        _ => McpAction::Unknown,
    }
}

/// The POST guard order: untrusted → 403,
/// non-JSON content type → 415, unparsable
/// body → 400 `Invalid JSON body`, non-object
/// → 400 `Expected a JSON object`.
pub fn mcp_post_guard(
    allowed: bool,
    json_content_type: bool,
    json_valid: bool,
    is_object: bool,
) -> Option<(u16, &'static str, &'static str)> {
    if !allowed {
        return Some((403, "request-denied", MCP_UNTRUSTED));
    }
    if !json_content_type {
        return Some((415, "content-type", MCP_CONTENT_TYPE));
    }
    if !json_valid {
        return Some((400, "invalid-request", MCP_INVALID_JSON_BODY));
    }
    if !is_object {
        return Some((400, "invalid-request", MCP_EXPECTED_OBJECT));
    }
    None
}

/// The switchServerInProject read errors, in
/// source order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServerReadDecision {
    /// 500 `internal` for an unreadable file.
    Unreadable,
    /// 409 for a missing or invalid entry.
    Refused,
    Ok,
}

pub fn server_read_decision(reason: &str) -> ServerReadDecision {
    if reason == "unreadable" {
        ServerReadDecision::Unreadable
    } else {
        ServerReadDecision::Refused
    }
}

// TODO(untranslated): the file reads/writes
// (lib/mcp-config-file.ts, lib/mcp-config-read.ts,
// lib/mcp-entry-request.ts, lib/mcp-add.ts,
// lib/mcp-undo.ts, lib/mcp-sign-in.ts,
// lib/mcp-status.ts, lib/mcp-import.ts,
// lib/project-trust.ts, lib/mcp-transport.ts)
// and NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn action_dispatch() {
        assert_eq!(mcp_action("enable"), McpAction::Enable);
        assert_eq!(mcp_action("disable"), McpAction::Disable);
        assert_eq!(mcp_action("remove"), McpAction::Remove);
        assert_eq!(mcp_action("sign-out"), McpAction::SignOut);
        assert_eq!(mcp_action("set-enabled"), McpAction::SetEnabled);
        assert_eq!(mcp_action("set-exposure"), McpAction::SetExposure);
        assert_eq!(mcp_action("set-in-project"), McpAction::SetInProject);
        assert_eq!(mcp_action("undo"), McpAction::Undo);
        assert_eq!(mcp_action("add"), McpAction::Add);
        assert_eq!(mcp_action("bogus"), McpAction::Unknown);
    }
    #[test]
    fn guard_order() {
        assert_eq!(mcp_post_guard(false, true, true, true), Some((403, "request-denied", MCP_UNTRUSTED)));
        assert_eq!(mcp_post_guard(true, false, true, true), Some((415, "content-type", MCP_CONTENT_TYPE)));
        assert_eq!(mcp_post_guard(true, true, false, true), Some((400, "invalid-request", MCP_INVALID_JSON_BODY)));
        assert_eq!(mcp_post_guard(true, true, true, false), Some((400, "invalid-request", MCP_EXPECTED_OBJECT)));
        assert_eq!(mcp_post_guard(true, true, true, true), None);
    }
    #[test]
    fn server_list_rules() {
        let empty: Vec<McpServerRef> = vec![];
        assert_eq!(read_server_list(Some(&empty)), None);
        let mut list = vec![
            McpServerRef { scope: "global".into(), name: "a".into() },
            McpServerRef { scope: "global".into(), name: "a".into() },
            McpServerRef { scope: "project".into(), name: "b".into() },
        ];
        let read = read_server_list(Some(&list)).unwrap();
        assert_eq!(read.len(), 2);
        assert_eq!(read[0].key(), "global\0a");
        list.push(McpServerRef { scope: "global".into(), name: "c".into() });
        let many: Vec<McpServerRef> = (0..MAX_BULK_SERVERS + 1)
            .map(|i| McpServerRef { scope: "global".into(), name: i.to_string() })
            .collect();
        assert_eq!(read_server_list(Some(&many)), None);
        assert_eq!(read_server_list(None), None);
    }
    #[test]
    fn add_request_checks() {
        assert!(read_add_request(
            Some("x"), Some("global"), true, true, Some(0), false, true, false, true, false, true, Some(&[])
        ).is_ok());
        assert!(read_add_request(None, Some("global"), true, true, Some(0), false, true, false, true, false, true, Some(&[])).is_err());
        assert!(read_add_request(Some("x"), None, true, true, Some(0), false, true, false, true, false, true, Some(&[])).is_err());
        assert!(read_add_request(Some("x"), Some("bad"), true, true, Some(0), false, true, false, true, false, true, Some(&[])).is_err());
        assert!(read_add_request(Some("x"), Some("global"), true, true, Some(-1), false, true, false, true, false, true, Some(&[])).is_err());
        let long = "x".repeat(MCP_ADD_MAX_TEXT + 1);
        assert!(read_add_request(Some(&long), Some("global"), true, true, Some(0), false, true, false, true, false, true, Some(&[])).is_err());
        assert!(read_add_request(Some("x"), Some("global"), true, true, Some(0), true, false, false, true, false, true, Some(&[])).is_err());
        assert!(read_add_request(Some("x"), Some("global"), true, true, Some(0), false, true, true, false, false, true, Some(&[])).is_err());
        let names: Vec<String> = (0..CONFIRM_HOST_ENV_MAX + 1).map(|i| i.to_string()).collect();
        assert!(read_add_request(Some("x"), Some("global"), true, true, Some(0), false, true, false, true, false, true, Some(&names)).is_err());
    }
    #[test]
    fn outcome_refusals() {
        assert_eq!(outcome_refusal(McpOutcome::Switched, "/p", "n"), None);
        let missing = outcome_refusal(McpOutcome::Missing, "/p", "n").unwrap();
        assert_eq!((missing.status, missing.reason.as_str()), (409, "server-missing"));
        let not_object = outcome_refusal(McpOutcome::NotAnObject, "/p", "n").unwrap();
        assert_eq!(not_object.reason, "entry-not-object");
        let refused = outcome_refusal(McpOutcome::Refused, "/p", "n").unwrap();
        assert_eq!((refused.status, refused.reason.as_str()), (409, "web-password"));
    }
    #[test]
    fn write_target_rules() {
        assert!(matches!(write_target("global", Some("/p"), "/agent"), WriteTarget::Global { .. }));
        assert!(matches!(write_target("project", Some("/p"), "/agent"), WriteTarget::Project { .. }));
        assert!(matches!(write_target("project", None, "/agent"), WriteTarget::Refused(_)));
    }
    #[test]
    fn write_refusal_status() {
        let error = McpConfigWriteError {
            reason: "unreadable".into(),
            message: "boom".into(),
            path: "/p".into(),
            server_name: None,
        };
        assert_eq!(write_refusal(Some(&error)).status, 500);
        let error = McpConfigWriteError {
            reason: "name-taken".into(),
            message: "boom".into(),
            path: "/p".into(),
            server_name: Some("s".into()),
        };
        let refusal = write_refusal(Some(&error));
        assert_eq!((refusal.status, refusal.reason.as_str()), (409, "name-taken"));
    }
    #[test]
    fn server_read_and_constants() {
        assert_eq!(server_read_decision("unreadable"), ServerReadDecision::Unreadable);
        assert_eq!(server_read_decision("server-missing"), ServerReadDecision::Refused);
        assert_eq!(MCP_EXPOSURES, ["codemode", "deferred", "direct", "hidden"]);
        assert_eq!(MCP_ACTIONS.len(), 9);
        assert_eq!(MCP_ADD_MAX_TEXT, 256 * 1024);
        assert!(is_mcp_scope("global"));
        assert!(!is_mcp_scope("local"));
        assert!(is_mcp_exposure("hidden"));
        assert!(!is_mcp_exposure("loud"));
        assert_eq!(MCP_DYNAMIC, "force-dynamic");
    }
}
