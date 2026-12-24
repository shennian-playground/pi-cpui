//! Translated from pi-web
//! app/api/project-trust/route.ts
//! (route core).
//!
//! GET /api/project-trust — the
//! trust status and the servers
//! the project's .pi/mcp.json
//! declares, so the trust dialog
//! lists what trusting would
//! connect before anyone trusts
//! the folder (ADR 0006). The
//! listing reads the files only,
//! like GET /api/mcp: no server
//! is spawned, no value resolved,
//! no `!command` run, and env and
//! header values never leave the
//! server.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/project-trust/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const PROJECT_TRUST_DYNAMIC: &str = "force-dynamic";

/// The error bodies, in source
/// order.
pub const TRUST_UNTRUSTED: &str = "Untrusted API request";
pub const TRUST_CONTENT_TYPE: &str = "Content-Type must be application/json";
pub const TRUST_NOT_REQUIRED: &str =
    "This project has no resources that require trust";
pub const TRUST_NOT_REQUIRED_REASON: &str = "trust-not-required";
pub const TRUST_SESSION_BUSY: &str =
    "Wait for the active session to finish before trusting this project";
pub const TRUST_SESSION_BUSY_REASON: &str = "session-busy";

/// The unreadable-trust answer's
/// reason.
pub const TRUST_UNREADABLE_REASON: &str = "trust-unreadable";

/// The listing keys of the
/// answers.
pub const MCP_FILE_KEY: &str = "mcpFile";
pub const MCP_SERVERS_KEY: &str = "mcpServers";
pub const MCP_ERROR_KEY: &str = "mcpError";

/// The statuses the route reads
/// or writes.
pub const TRUST_REQUIRES_KEY: &str = "requiresTrust";

/// The POST guard order:
/// untrusted → 403, non-JSON
/// content type → 415.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrustPostGuard {
    Untrusted,
    ContentType,
    Ok,
}

pub fn trust_post_guard(allowed: bool, json_content_type: bool) -> TrustPostGuard {
    if !allowed {
        return TrustPostGuard::Untrusted;
    }
    if !json_content_type {
        return TrustPostGuard::ContentType;
    }
    TrustPostGuard::Ok
}

/// `getProjectTrustStatus`'s
/// answer, as the route needs it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectTrustStatus {
    pub requires_trust: bool,
}

/// `listProjectMcpServers`'s
/// answer: the file listing, or
/// the error with an empty server
/// list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectMcpListing {
    Listed { mcp_file: String, mcp_servers: Vec<String> },
    Unreadable { mcp_servers: Vec<String>, mcp_error: String },
}

impl ProjectMcpListing {
    /// `{ mcpFile: file,
    /// mcpServers: servers }` /
    /// `{ mcpServers: [],
    /// mcpError: ... }`.
    pub fn body(&self) -> Vec<(String, String)> {
        match self {
            ProjectMcpListing::Listed { mcp_file, mcp_servers } => {
                vec![
                    (MCP_FILE_KEY.to_string(), mcp_file.clone()),
                    (MCP_SERVERS_KEY.to_string(), format!("[{}]", mcp_servers.join(", "))),
                ]
            }
            ProjectMcpListing::Unreadable { mcp_servers, mcp_error } => {
                vec![
                    (MCP_SERVERS_KEY.to_string(), format!("[{}]", mcp_servers.join(", "))),
                    (MCP_ERROR_KEY.to_string(), mcp_error.clone()),
                ]
            }
        }
    }
}

/// The GET flow, in source
/// order: CwdRefused, StatusRead,
/// StatusUnreadable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrustGetDecision {
    CwdRefused,
    StatusRead,
    StatusUnreadable,
}

pub fn trust_get_decision(cwd_refused: bool, status_readable: bool) -> TrustGetDecision {
    if cwd_refused {
        return TrustGetDecision::CwdRefused;
    }
    if status_readable {
        TrustGetDecision::StatusRead
    } else {
        TrustGetDecision::StatusUnreadable
    }
}

/// The POST flow, in source
/// order: Untrusted, ContentType,
/// CwdRefused, NotRequired,
/// SessionBusy, Trusted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrustPostDecision {
    Untrusted,
    ContentType,
    CwdRefused,
    NotRequired,
    SessionBusy,
    Trusted,
}

pub fn trust_post_decision(
    allowed: bool,
    json_content_type: bool,
    cwd_refused: bool,
    requires_trust: bool,
    session_busy: bool,
) -> TrustPostDecision {
    if !allowed {
        return TrustPostDecision::Untrusted;
    }
    if !json_content_type {
        return TrustPostDecision::ContentType;
    }
    if cwd_refused {
        return TrustPostDecision::CwdRefused;
    }
    if !requires_trust {
        return TrustPostDecision::NotRequired;
    }
    if session_busy {
        return TrustPostDecision::SessionBusy;
    }
    TrustPostDecision::Trusted
}

// TODO(untranslated): validateMcpProject
// and the refusal helpers (lib/mcp-entry-request.ts),
// readProjectMcpServers (lib/mcp-config-read.ts),
// getProjectTrustStatus/trustProject
// (lib/project-trust.ts),
// hasBusyRpcSessionForCwd/
// destroyRpcSessionsForCwd
// (lib/rpc-manager.ts),
// invalidateModelsCache
// (lib/models-cache.ts),
// hasJsonContentType/isApiRequestAllowed
// (lib/request-security.ts), and
// NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn guards() {
        assert_eq!(trust_post_guard(false, true), TrustPostGuard::Untrusted);
        assert_eq!(trust_post_guard(true, false), TrustPostGuard::ContentType);
        assert_eq!(trust_post_guard(true, true), TrustPostGuard::Ok);
    }
    #[test]
    fn listing_bodies() {
        let listed = ProjectMcpListing::Listed {
            mcp_file: ".pi/mcp.json".into(),
            mcp_servers: vec!["a".into()],
        };
        assert_eq!(listed.body()[0].0, MCP_FILE_KEY);
        let unreadable = ProjectMcpListing::Unreadable {
            mcp_servers: vec![],
            mcp_error: "boom".into(),
        };
        assert_eq!(unreadable.body()[1], (MCP_ERROR_KEY.to_string(), "boom".to_string()));
    }
    #[test]
    fn decisions() {
        assert_eq!(trust_get_decision(true, true), TrustGetDecision::CwdRefused);
        assert_eq!(trust_get_decision(false, true), TrustGetDecision::StatusRead);
        assert_eq!(trust_get_decision(false, false), TrustGetDecision::StatusUnreadable);
        assert_eq!(trust_post_decision(false, true, false, true, false), TrustPostDecision::Untrusted);
        assert_eq!(trust_post_decision(true, false, false, true, false), TrustPostDecision::ContentType);
        assert_eq!(trust_post_decision(true, true, true, true, false), TrustPostDecision::CwdRefused);
        assert_eq!(trust_post_decision(true, true, false, false, false), TrustPostDecision::NotRequired);
        assert_eq!(trust_post_decision(true, true, false, true, true), TrustPostDecision::SessionBusy);
        assert_eq!(trust_post_decision(true, true, false, true, false), TrustPostDecision::Trusted);
    }
    #[test]
    fn constants_from_source() {
        assert_eq!(TRUST_UNTRUSTED, "Untrusted API request");
        assert_eq!(TRUST_CONTENT_TYPE, "Content-Type must be application/json");
        assert_eq!(TRUST_NOT_REQUIRED, "This project has no resources that require trust");
        assert_eq!(TRUST_NOT_REQUIRED_REASON, "trust-not-required");
        assert_eq!(TRUST_SESSION_BUSY, "Wait for the active session to finish before trusting this project");
        assert_eq!(TRUST_SESSION_BUSY_REASON, "session-busy");
        assert_eq!(TRUST_UNREADABLE_REASON, "trust-unreadable");
        assert_eq!(MCP_FILE_KEY, "mcpFile");
        assert_eq!(MCP_SERVERS_KEY, "mcpServers");
        assert_eq!(MCP_ERROR_KEY, "mcpError");
        assert_eq!(PROJECT_TRUST_DYNAMIC, "force-dynamic");
    }
}
