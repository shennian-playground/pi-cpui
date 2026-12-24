//! Translated from pi-web components/mcp-sign-in-helpers.ts.
//!
//! Pure helpers and requests for Settings › MCP's sign-in (McpSignIn.tsx):
//! what a flow says at each phase, why Sign in or Sign out cannot be used, and
//! the requests to `/api/mcp/sign-in` the panel polls a flow with. The flow
//! itself lives on the server.
//!
//! TODO(untranslated): the requests themselves (`requestSignIn`, the
//! `withinDeadline` race, the `fetch` calls) — there is no promise runtime
//! here; their bodies and deadlines are translated.

use crate::components::mcp_config_helpers::{
    mcp_test_block, mcp_write_block, McpActionFailure, McpAvailability, McpProjectInfo, McpScope, McpTestBlock,
    McpTestState,
};

/// How often the panel asks where a sign-in stands.
pub const MCP_SIGN_IN_POLL_MS: u64 = 1_000;
/// How long one sign-in request may take.
pub const MCP_SIGN_IN_REQUEST_TIMEOUT_MS: u64 = 15_000;
/// Poll failures are retried until this long after the flow's own time limit,
/// then the flow is taken for gone.
pub const MCP_SIGN_IN_GONE_AFTER_MS: u64 = 5_000;

/// `McpSignInPhase`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpSignInPhase {
    Connecting,
    Starting,
    Authorize,
    Finishing,
    Done,
    Failed,
    Cancelled,
    Expired,
}

impl McpSignInPhase {
    pub fn as_str(self) -> &'static str {
        match self {
            McpSignInPhase::Connecting => "connecting",
            McpSignInPhase::Starting => "starting",
            McpSignInPhase::Authorize => "authorize",
            McpSignInPhase::Finishing => "finishing",
            McpSignInPhase::Done => "done",
            McpSignInPhase::Failed => "failed",
            McpSignInPhase::Cancelled => "cancelled",
            McpSignInPhase::Expired => "expired",
        }
    }
}

/// `ENDED_PHASES`: done, failed, cancelled, expired.
pub fn mcp_sign_in_ended(phase: McpSignInPhase) -> bool {
    matches!(
        phase,
        McpSignInPhase::Done | McpSignInPhase::Failed | McpSignInPhase::Cancelled | McpSignInPhase::Expired
    )
}

/// `McpSignInFailure`: why a sign-in ended failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpSignInFailure {
    ConnectFailed,
    QueueTimedOut,
    SignInFailed,
    Internal,
}

impl McpSignInFailure {
    pub fn as_str(self) -> &'static str {
        match self {
            McpSignInFailure::ConnectFailed => "connect-failed",
            McpSignInFailure::QueueTimedOut => "queue-timed-out",
            McpSignInFailure::SignInFailed => "sign-in-failed",
            McpSignInFailure::Internal => "internal",
        }
    }

    /// `MCP_SIGN_IN_FAILURE_KEYS`.
    pub fn message_key(self) -> &'static str {
        match self {
            McpSignInFailure::ConnectFailed => "mcp.signIn.failed.connect-failed",
            McpSignInFailure::QueueTimedOut => "mcp.signIn.failed.queue-timed-out",
            McpSignInFailure::SignInFailed => "mcp.signIn.failed.sign-in-failed",
            McpSignInFailure::Internal => "mcp.signIn.failed.internal",
        }
    }
}

/// `McpSignInFlowInfo`, the fields these helpers read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpSignInFlowInfo {
    pub scope: McpScope,
    pub name: String,
    pub flow_id: String,
    pub config_key: String,
    pub phase: McpSignInPhase,
    /// `authorize`: the sign-in page to open.
    pub authorization_url: Option<String>,
    /// `authorize`: where the browser is sent back.
    pub redirect_url: Option<String>,
    /// How long the sign-in still waits, in milliseconds.
    pub expires_in_ms: u64,
    /// `done`: the first connection worked, so no sign-in was needed.
    pub already_signed_in: bool,
    /// `done`: the SDK renewed the tokens without the browser.
    pub refreshed: bool,
    /// `done`: what connecting with the new tokens found.
    pub result: Option<McpSignInResult>,
    pub failure: Option<McpSignInFailure>,
    /// `failed`: the SDK's words.
    pub error: Option<String>,
}

/// `McpTestResult`, the fields a sign-in's answer reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpSignInResult {
    pub state: McpTestState,
}

/// The panel's sign-in for one server (by `mcpServerKey()`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct McpSignInRun {
    /// `POST /api/mcp/sign-in` is on its way.
    pub starting: bool,
    /// The flow as last read.
    pub flow: Option<McpSignInFlowInfo>,
    /// When the flow's time limit passes, by the browser's clock.
    pub deadline_at: Option<f64>,
    /// Starting failed, or was refused.
    pub error: Option<McpActionFailure>,
    /// The server no longer knows the flow.
    pub gone: bool,
    pub pasting: bool,
    /// Why the server refused the last paste; the flow keeps waiting.
    pub paste_error: Option<McpActionFailure>,
    pub cancelling: bool,
    /// The last cancel failed.
    pub cancel_error: Option<McpActionFailure>,
    /// The last Sign out failed.
    pub sign_out_error: Option<McpActionFailure>,
    /// The last Sign out worked: whether `mcp-auth.json` held anything for the URL.
    pub signed_out: Option<bool>,
    /// Counts the paste and cancel answers applied.
    pub version: Option<u64>,
}

/// `mcpSignInActive`: a flow the panel is waiting on.
pub fn mcp_sign_in_active(run: Option<&McpSignInRun>) -> bool {
    match run.and_then(|run| run.flow.as_ref()) {
        Some(flow) => !run.map(|run| run.gone).unwrap_or(false) && !mcp_sign_in_ended(flow.phase),
        None => false,
    }
}

/// `mcpSignInLink`: the sign-in page as a link, only for an http(s) address:
/// `new URL(url).href` with the scheme and host lowercased, an empty path
/// turned into `/`, default ports dropped and credentials kept.
pub fn mcp_sign_in_link(url: Option<&str>) -> Option<String> {
    let parsed = crate::lib::mcp_import_core::parse_url(url?)?;
    if parsed.scheme != "https" && parsed.scheme != "http" {
        return None;
    }
    if parsed.hostname.is_empty() || parsed.hostname.chars().any(char::is_whitespace) {
        return None;
    }
    let mut href = String::new();
    href.push_str(&parsed.scheme);
    href.push_str("://");
    if !parsed.username.is_empty() || !parsed.password.is_empty() {
        href.push_str(&parsed.username);
        if !parsed.password.is_empty() {
            href.push(':');
            href.push_str(&parsed.password);
        }
        href.push('@');
    }
    href.push_str(&parsed.hostname);
    let default_port = if parsed.scheme == "https" { "443" } else { "80" };
    if !parsed.port.is_empty() && parsed.port != default_port && parsed.port.parse::<u32>().is_ok() {
        href.push(':');
        href.push_str(&parsed.port);
    }
    href.push_str(&parsed.pathname);
    href.push_str(&parsed.search);
    href.push_str(&parsed.hash);
    Some(href)
}

/// `mcpSignInBlock`: why Sign in cannot be used — the Test route's checks.
pub fn mcp_sign_in_block(
    scope: McpScope,
    invalid_error: Option<&str>,
    validated: bool,
    web_password_field: Option<&str>,
    mcp: &McpAvailability,
    project: Option<&McpProjectInfo>,
) -> Option<McpTestBlock> {
    mcp_test_block(scope, invalid_error, validated, web_password_field, mcp, project)
}

/// `mcpSignOutBlock`: the checks of any change to the entry, and an entry pi
/// refuses; a PI_WEB_PASSWORD entry can still be signed out of.
pub fn mcp_sign_out_block(
    scope: McpScope,
    invalid_error: Option<&str>,
    validated: bool,
    mcp: &McpAvailability,
    project: Option<&McpProjectInfo>,
) -> Option<McpTestBlock> {
    if let Some(block) = mcp_write_block(scope, mcp, project) {
        return Some(match block {
            crate::components::mcp_config_helpers::McpWriteBlock::McpOff => McpTestBlock::McpOff,
            crate::components::mcp_config_helpers::McpWriteBlock::ProjectUntrusted => McpTestBlock::ProjectUntrusted,
            crate::components::mcp_config_helpers::McpWriteBlock::TrustUnreadable => McpTestBlock::TrustUnreadable,
        });
    }
    if invalid_error.is_some() || !validated {
        return Some(McpTestBlock::Invalid);
    }
    None
}

/// `MCP_SIGN_IN_BLOCK_KEYS`: why Sign in is blocked, in sign-in words.
pub fn mcp_sign_in_block_key(block: McpTestBlock) -> &'static str {
    match block {
        McpTestBlock::McpOff => "mcp.signIn.blocked.mcp-off",
        McpTestBlock::ProjectUntrusted => "mcp.signIn.blocked.project-untrusted",
        McpTestBlock::TrustUnreadable => "mcp.signIn.blocked.trust-unreadable",
        McpTestBlock::Invalid => "mcp.signIn.blocked.invalid",
        McpTestBlock::WebPassword => "mcp.test.blocked.web-password",
    }
}

/// `MCP_SIGN_IN_REFUSAL_KEYS`: a refusal of the sign-in routes or of Sign out
/// in sign-in words.
pub fn mcp_sign_in_refusal_key(reason: &str) -> Option<&'static str> {
    Some(match reason {
        "mcp-off" => "mcp.signIn.blocked.mcp-off",
        "project-untrusted" => "mcp.signIn.blocked.project-untrusted",
        "trust-unreadable" => "mcp.signIn.blocked.trust-unreadable",
        "server-invalid" => "mcp.signIn.blocked.invalid",
        "web-password" => "mcp.test.blocked.web-password",
        "entry-not-object"
        | "server-missing"
        | "unparsable"
        | "invalid-shape"
        | "link-dangling"
        | "link-outside"
        | "not-a-file"
        | "too-large"
        | "too-many-servers" => "mcp.signIn.refused.file",
        "invalid-request" => "mcp.signIn.refused.invalid-request",
        "file" => "mcp.signIn.refused.file",
        _ => return None,
    })
}

/// `MCP_SIGN_IN_PHASE_KEYS`: what a flow under way is doing, for the phases
/// that show no page.
pub fn mcp_sign_in_phase_key(phase: McpSignInPhase) -> Option<&'static str> {
    Some(match phase {
        McpSignInPhase::Connecting => "mcp.signIn.phase.connecting",
        McpSignInPhase::Starting => "mcp.signIn.phase.starting",
        McpSignInPhase::Finishing => "mcp.signIn.phase.finishing",
        _ => return None,
    })
}

/// `mcpSignInShared`: whether `flow` is another entry's sign-in, which this
/// entry joined because both have the same URL.
pub fn mcp_sign_in_shared(flow_scope: McpScope, flow_name: &str, server_scope: McpScope, server_name: &str) -> bool {
    flow_scope != server_scope || flow_name != server_name
}

/// `mcpSignInOutcomeKey`: how an ended flow ended, as one sentence.
pub fn mcp_sign_in_outcome_key(flow: &McpSignInFlowInfo, shared: bool) -> Option<&'static str> {
    match flow.phase {
        McpSignInPhase::Done => {
            if shared {
                return Some(if flow.already_signed_in {
                    "mcp.signIn.shared.already"
                } else {
                    "mcp.signIn.shared.done"
                });
            }
            if flow.already_signed_in {
                return Some("mcp.signIn.done.already");
            }
            match flow.result.as_ref().map(|result| result.state) {
                Some(McpTestState::NeedsAuth) => Some("mcp.signIn.done.needsAuthAfter"),
                Some(McpTestState::Failed) => Some("mcp.signIn.done.failedAfter"),
                Some(McpTestState::Connected) => Some(if flow.refreshed {
                    "mcp.signIn.done.refreshed"
                } else {
                    "mcp.signIn.done.signedIn"
                }),
                None => Some("mcp.signIn.done.notConnected"),
            }
        }
        McpSignInPhase::Failed => {
            if shared && flow.failure == Some(McpSignInFailure::ConnectFailed) {
                return Some("mcp.signIn.shared.connect-failed");
            }
            Some(flow.failure.unwrap_or(McpSignInFailure::Internal).message_key())
        }
        McpSignInPhase::Cancelled => Some("mcp.signIn.cancelled"),
        McpSignInPhase::Expired => Some("mcp.signIn.expired"),
        _ => None,
    }
}

/// `McpStateTone`, as the sign-in outcome names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpSignInTone {
    On,
    Off,
    Warning,
    Error,
}

impl McpSignInTone {
    pub fn as_str(self) -> &'static str {
        match self {
            McpSignInTone::On => "on",
            McpSignInTone::Off => "off",
            McpSignInTone::Warning => "warning",
            McpSignInTone::Error => "error",
        }
    }
}

/// `mcpSignInOutcomeTone`: a shared flow's connection is the other entry's, so
/// signing in is what counts.
pub fn mcp_sign_in_outcome_tone(flow: &McpSignInFlowInfo, shared: bool) -> McpSignInTone {
    match flow.phase {
        McpSignInPhase::Done => {
            let connected = flow.result.as_ref().map(|result| result.state == McpTestState::Connected).unwrap_or(false);
            if !shared && flow.result.is_some() && !connected {
                McpSignInTone::Warning
            } else {
                McpSignInTone::On
            }
        }
        McpSignInPhase::Failed => McpSignInTone::Error,
        McpSignInPhase::Expired => McpSignInTone::Warning,
        _ => McpSignInTone::Off,
    }
}

/// `withFlow`: the run with `flow` as its latest read; once the flow has
/// ended, what a paste or a cancel left behind goes.
pub fn with_flow(run: &McpSignInRun, flow: McpSignInFlowInfo, now: f64) -> McpSignInRun {
    let mut next = run.clone();
    next.deadline_at = Some(now + flow.expires_in_ms as f64);
    next.gone = false;
    let ended = mcp_sign_in_ended(flow.phase);
    next.flow = Some(flow);
    if ended {
        next.paste_error = None;
        next.cancel_error = None;
        next.pasting = false;
        next.cancelling = false;
    }
    next
}

/// `McpSignInRequestResult`.
pub type McpSignInRequestResult = Result<McpSignInFlowInfo, McpActionFailure>;

/// `mcpSignInRunAfterStart`: the flow it started or joined, or why it did not.
pub fn mcp_sign_in_run_after_start(result: &McpSignInRequestResult, now: f64) -> McpSignInRun {
    match result {
        Ok(flow) => with_flow(&McpSignInRun::default(), flow.clone(), now),
        Err(error) => McpSignInRun { error: Some(error.clone()), ..Default::default() },
    }
}

/// `isGone`: whether a failure says the server no longer knows the flow.
pub fn mcp_sign_in_failure_gone(failure: &McpActionFailure) -> bool {
    failure.reason.as_deref() == Some("sign-in-unknown")
}

/// `mcpSignInRunAfterPoll`: a poll of a flow the run no longer shows, or one
/// sent before a paste or cancel was answered, changes nothing; a failed poll
/// is retried until the flow's limit has long passed, then the flow is gone.
pub fn mcp_sign_in_run_after_poll(
    run: Option<&McpSignInRun>,
    flow_id: &str,
    result: &McpSignInRequestResult,
    now: f64,
    sent_version: Option<u64>,
) -> Option<McpSignInRun> {
    let run = run?;
    let flow = run.flow.as_ref()?;
    if flow.flow_id != flow_id {
        return Some(run.clone());
    }
    if let Some(sent_version) = sent_version {
        if run.version.unwrap_or(0) != sent_version {
            return Some(run.clone());
        }
    }
    match result {
        Ok(flow) => Some(with_flow(run, flow.clone(), now)),
        Err(error) => {
            if mcp_sign_in_failure_gone(error) {
                let mut next = run.clone();
                next.gone = true;
                return Some(next);
            }
            if let Some(deadline_at) = run.deadline_at {
                if now > deadline_at + MCP_SIGN_IN_GONE_AFTER_MS as f64 {
                    let mut next = run.clone();
                    next.gone = true;
                    return Some(next);
                }
            }
            Some(run.clone())
        }
    }
}

/// `mcpSignInRunAfterPaste`: the flow moving on, or why it was refused, while
/// the flow keeps waiting.
pub fn mcp_sign_in_run_after_paste(
    run: Option<&McpSignInRun>,
    flow_id: &str,
    result: &McpSignInRequestResult,
    now: f64,
) -> Option<McpSignInRun> {
    let run = run?;
    if run.flow.as_ref().map(|flow| flow.flow_id.as_str()) != Some(flow_id) {
        return Some(run.clone());
    }
    let mut settled = run.clone();
    settled.pasting = false;
    settled.version = Some(run.version.unwrap_or(0) + 1);
    match result {
        Ok(flow) => {
            let mut next = with_flow(&settled, flow.clone(), now);
            next.paste_error = None;
            Some(next)
        }
        Err(error) => {
            if mcp_sign_in_failure_gone(error) {
                settled.gone = true;
                return Some(settled);
            }
            settled.paste_error = Some(error.clone());
            Some(settled)
        }
    }
}

/// `mcpSignInRunAfterCancel`: the flow as it ended.
pub fn mcp_sign_in_run_after_cancel(
    run: Option<&McpSignInRun>,
    flow_id: &str,
    result: &McpSignInRequestResult,
    now: f64,
) -> Option<McpSignInRun> {
    let run = run?;
    if run.flow.as_ref().map(|flow| flow.flow_id.as_str()) != Some(flow_id) {
        return Some(run.clone());
    }
    let mut settled = run.clone();
    settled.cancelling = false;
    settled.cancel_error = None;
    settled.version = Some(run.version.unwrap_or(0) + 1);
    match result {
        Ok(flow) => Some(with_flow(&settled, flow.clone(), now)),
        Err(error) => {
            if mcp_sign_in_failure_gone(error) {
                settled.gone = true;
                return Some(settled);
            }
            settled.cancel_error = Some(error.clone());
            Some(settled)
        }
    }
}

/// `mcpSignInJustEnded`: whether a run went from waiting to ended (or gone),
/// after which the panel reads the overview again.
pub fn mcp_sign_in_just_ended(previous: Option<&McpSignInRun>, next: Option<&McpSignInRun>) -> bool {
    mcp_sign_in_active(previous) && !mcp_sign_in_active(next)
}

/// `flowUrl`: `/api/mcp/sign-in/<flowId>` with the id percent-encoded.
pub fn mcp_sign_in_flow_url(flow_id: &str) -> String {
    format!("/api/mcp/sign-in/{}", crate::components::mcp_config_helpers::encode_uri_component(flow_id))
}

/// The requests the panel makes, with their deadlines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpSignInRequest {
    /// `POST /api/mcp/sign-in`, aborting only on the caller's signal.
    Start { body: String, timeout_ms: u64, abort_at_deadline: bool },
    /// `GET /api/mcp/sign-in/<flowId>`.
    Poll { url: String, timeout_ms: u64, abort_at_deadline: bool },
    /// `POST /api/mcp/sign-in/<flowId>` with the address the browser landed on.
    Paste { url: String, body: String, timeout_ms: u64, abort_at_deadline: bool },
    /// `DELETE /api/mcp/sign-in/<flowId>`.
    Cancel { url: String, timeout_ms: u64, abort_at_deadline: bool },
}

impl McpSignInRequest {
    pub fn url(&self) -> &str {
        match self {
            McpSignInRequest::Start { .. } => "/api/mcp/sign-in",
            McpSignInRequest::Poll { url, .. } | McpSignInRequest::Paste { url, .. } | McpSignInRequest::Cancel { url, .. } => url,
        }
    }

    pub fn method(&self) -> &'static str {
        match self {
            McpSignInRequest::Start { .. } | McpSignInRequest::Paste { .. } => "POST",
            McpSignInRequest::Poll { .. } => "GET",
            McpSignInRequest::Cancel { .. } => "DELETE",
        }
    }
}

/// `postMcpSignIn`: the `cwd` is sent only when the listing covers a project.
pub fn post_mcp_sign_in_request(
    scope: McpScope,
    name: &str,
    cwd: Option<&str>,
    timeout_ms: u64,
) -> McpSignInRequest {
    let cwd_part = match cwd {
        Some(cwd) if !cwd.is_empty() => format!(",\"cwd\":\"{}\"", crate::components::mcp_config_helpers::json_escape(cwd)),
        _ => String::new(),
    };
    McpSignInRequest::Start {
        body: format!("{{\"scope\":\"{}\",\"name\":\"{}\"{}}}", scope.as_str(), name, cwd_part),
        timeout_ms,
        abort_at_deadline: false,
    }
}

/// `getMcpSignIn`.
pub fn get_mcp_sign_in_request(flow_id: &str, timeout_ms: u64) -> McpSignInRequest {
    McpSignInRequest::Poll {
        url: mcp_sign_in_flow_url(flow_id),
        timeout_ms,
        abort_at_deadline: true,
    }
}

/// `pasteMcpSignIn`.
pub fn paste_mcp_sign_in_request(flow_id: &str, redirect_url: &str, timeout_ms: u64) -> McpSignInRequest {
    McpSignInRequest::Paste {
        url: mcp_sign_in_flow_url(flow_id),
        body: format!(
            "{{\"redirectUrl\":\"{}\"}}",
            crate::components::mcp_config_helpers::json_escape(redirect_url)
        ),
        timeout_ms,
        abort_at_deadline: true,
    }
}

/// `cancelMcpSignInFlow`.
pub fn cancel_mcp_sign_in_request(flow_id: &str, timeout_ms: u64) -> McpSignInRequest {
    McpSignInRequest::Cancel {
        url: mcp_sign_in_flow_url(flow_id),
        timeout_ms,
        abort_at_deadline: true,
    }
}

/// The deadline message: `` `${method} ${url} did not answer within ${timeoutMs} ms` ``.
pub fn mcp_sign_in_timeout_failure(request: &McpSignInRequest) -> McpActionFailure {
    let timeout_ms = match request {
        McpSignInRequest::Start { timeout_ms, .. }
        | McpSignInRequest::Poll { timeout_ms, .. }
        | McpSignInRequest::Paste { timeout_ms, .. }
        | McpSignInRequest::Cancel { timeout_ms, .. } => *timeout_ms,
    };
    McpActionFailure {
        error: format!("{} {} did not answer within {} ms", request.method(), request.url(), timeout_ms),
        timed_out: true,
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flow(phase: McpSignInPhase) -> McpSignInFlowInfo {
        McpSignInFlowInfo {
            scope: McpScope::Global,
            name: "fs".into(),
            flow_id: "f1".into(),
            config_key: "k1".into(),
            phase,
            authorization_url: None,
            redirect_url: None,
            expires_in_ms: 60_000,
            already_signed_in: false,
            refreshed: false,
            result: None,
            failure: None,
            error: None,
        }
    }

    #[test]
    fn mcp_sign_in_helpers_matches_source() {
        assert_eq!(MCP_SIGN_IN_POLL_MS, 1_000);
        assert_eq!(MCP_SIGN_IN_REQUEST_TIMEOUT_MS, 15_000);
        assert_eq!(MCP_SIGN_IN_GONE_AFTER_MS, 5_000);
        assert!(mcp_sign_in_ended(McpSignInPhase::Done));
        assert!(mcp_sign_in_ended(McpSignInPhase::Expired));
        assert!(!mcp_sign_in_ended(McpSignInPhase::Authorize));
    }

    #[test]
    fn links_and_sharing() {
        assert_eq!(
            mcp_sign_in_link(Some("https://accounts.example.com/auth")),
            Some("https://accounts.example.com/auth".into())
        );
        assert_eq!(mcp_sign_in_link(Some("javascript:alert(1)")), None);
        assert_eq!(mcp_sign_in_link(Some("https://")), None);
        assert_eq!(mcp_sign_in_link(None), None);
        assert!(mcp_sign_in_shared(McpScope::Global, "a", McpScope::Project, "a"));
        assert!(mcp_sign_in_shared(McpScope::Global, "a", McpScope::Global, "b"));
        assert!(!mcp_sign_in_shared(McpScope::Global, "a", McpScope::Global, "a"));
    }

    #[test]
    fn outcome_keys_and_tones() {
        let mut done = flow(McpSignInPhase::Done);
        assert_eq!(mcp_sign_in_outcome_key(&done, false), Some("mcp.signIn.done.notConnected"));
        assert_eq!(mcp_sign_in_outcome_tone(&done, false), McpSignInTone::On);
        done.result = Some(McpSignInResult { state: McpTestState::NeedsAuth });
        assert_eq!(mcp_sign_in_outcome_key(&done, false), Some("mcp.signIn.done.needsAuthAfter"));
        assert_eq!(mcp_sign_in_outcome_tone(&done, false), McpSignInTone::Warning);
        assert_eq!(mcp_sign_in_outcome_tone(&done, true), McpSignInTone::On);
        done.result = Some(McpSignInResult { state: McpTestState::Connected });
        done.refreshed = true;
        assert_eq!(mcp_sign_in_outcome_key(&done, false), Some("mcp.signIn.done.refreshed"));
        done.refreshed = false;
        assert_eq!(mcp_sign_in_outcome_key(&done, false), Some("mcp.signIn.done.signedIn"));
        done.already_signed_in = true;
        assert_eq!(mcp_sign_in_outcome_key(&done, false), Some("mcp.signIn.done.already"));
        assert_eq!(mcp_sign_in_outcome_key(&done, true), Some("mcp.signIn.shared.already"));

        let mut failed = flow(McpSignInPhase::Failed);
        assert_eq!(mcp_sign_in_outcome_key(&failed, false), Some("mcp.signIn.failed.internal"));
        failed.failure = Some(McpSignInFailure::ConnectFailed);
        assert_eq!(mcp_sign_in_outcome_key(&failed, false), Some("mcp.signIn.failed.connect-failed"));
        assert_eq!(mcp_sign_in_outcome_key(&failed, true), Some("mcp.signIn.shared.connect-failed"));
        assert_eq!(mcp_sign_in_outcome_tone(&failed, false), McpSignInTone::Error);
        assert_eq!(mcp_sign_in_outcome_key(&flow(McpSignInPhase::Cancelled), false), Some("mcp.signIn.cancelled"));
        assert_eq!(mcp_sign_in_outcome_key(&flow(McpSignInPhase::Expired), false), Some("mcp.signIn.expired"));
        assert_eq!(mcp_sign_in_outcome_key(&flow(McpSignInPhase::Authorize), false), None);
        assert_eq!(mcp_sign_in_outcome_tone(&flow(McpSignInPhase::Expired), false), McpSignInTone::Warning);
        assert_eq!(mcp_sign_in_outcome_tone(&flow(McpSignInPhase::Starting), false), McpSignInTone::Off);
    }

    #[test]
    fn phase_keys_and_blocks() {
        assert_eq!(mcp_sign_in_phase_key(McpSignInPhase::Connecting), Some("mcp.signIn.phase.connecting"));
        assert_eq!(mcp_sign_in_phase_key(McpSignInPhase::Starting), Some("mcp.signIn.phase.starting"));
        assert_eq!(mcp_sign_in_phase_key(McpSignInPhase::Finishing), Some("mcp.signIn.phase.finishing"));
        assert_eq!(mcp_sign_in_phase_key(McpSignInPhase::Authorize), None);
        assert_eq!(mcp_sign_in_block_key(McpTestBlock::Invalid), "mcp.signIn.blocked.invalid");
        assert_eq!(mcp_sign_in_block_key(McpTestBlock::WebPassword), "mcp.test.blocked.web-password");
        assert_eq!(mcp_sign_in_refusal_key("server-missing"), Some("mcp.signIn.refused.file"));
        assert_eq!(mcp_sign_in_refusal_key("invalid-request"), Some("mcp.signIn.refused.invalid-request"));
        assert_eq!(mcp_sign_in_refusal_key("nope"), None);

        let available = McpAvailability { available: true, ..Default::default() };
        assert_eq!(mcp_sign_in_block(McpScope::Global, None, true, None, &available, None), None);
        assert_eq!(
            mcp_sign_in_block(McpScope::Global, Some("bad"), true, None, &available, None),
            Some(McpTestBlock::Invalid)
        );
        // A PI_WEB_PASSWORD entry can still be signed out of.
        assert_eq!(mcp_sign_out_block(McpScope::Global, None, true, &available, None), None);
        assert_eq!(
            mcp_sign_out_block(McpScope::Global, None, false, &available, None),
            Some(McpTestBlock::Invalid)
        );
    }

    #[test]
    fn runs_after_each_answer() {
        let started = mcp_sign_in_run_after_start(&Ok(flow(McpSignInPhase::Authorize)), 1_000.0);
        assert!(mcp_sign_in_active(Some(&started)));
        assert_eq!(started.deadline_at, Some(61_000.0));
        assert!(!started.gone);
        let failure = McpActionFailure { error: "nope".into(), ..Default::default() };
        let failed_start = mcp_sign_in_run_after_start(&Err(failure.clone()), 1_000.0);
        assert!(!mcp_sign_in_active(Some(&failed_start)));
        assert_eq!(failed_start.error.as_ref().map(|error| error.error.as_str()), Some("nope"));

        // A poll of a flow the run no longer shows changes nothing.
        let other = mcp_sign_in_run_after_poll(Some(&started), "f2", &Ok(flow(McpSignInPhase::Done)), 2_000.0, None);
        assert_eq!(other.as_ref(), Some(&started));
        // A poll sent before a paste was answered changes nothing.
        let mut versioned = started.clone();
        versioned.version = Some(2);
        let stale = mcp_sign_in_run_after_poll(Some(&versioned), "f1", &Ok(flow(McpSignInPhase::Done)), 2_000.0, Some(1));
        assert_eq!(stale.as_ref(), Some(&versioned));
        // A good poll replaces the flow.
        let mut done = flow(McpSignInPhase::Done);
        done.already_signed_in = true;
        let polled = mcp_sign_in_run_after_poll(Some(&versioned), "f1", &Ok(done), 2_000.0, Some(2)).unwrap();
        assert!(mcp_sign_in_ended(polled.flow.as_ref().unwrap().phase));
        assert!(mcp_sign_in_just_ended(Some(&started), Some(&polled)));
        assert!(!mcp_sign_in_just_ended(Some(&polled), Some(&started)));
        assert!(!mcp_sign_in_just_ended(None, Some(&polled)));

        // A gone answer marks the run gone at once.
        let gone_failure = McpActionFailure { error: "x".into(), reason: Some("sign-in-unknown".into()), ..Default::default() };
        let gone = mcp_sign_in_run_after_poll(Some(&started), "f1", &Err(gone_failure.clone()), 2_000.0, None).unwrap();
        assert!(gone.gone);
        assert!(!mcp_sign_in_active(Some(&gone)));
        // Another failure is retried until the limit has long passed.
        let hiccup = McpActionFailure { error: "net".into(), ..Default::default() };
        let retried = mcp_sign_in_run_after_poll(Some(&started), "f1", &Err(hiccup.clone()), 65_000.0, None).unwrap();
        assert!(!retried.gone);
        assert_eq!(retried.flow.as_ref().map(|flow| flow.flow_id.as_str()), Some("f1"));
        let later = mcp_sign_in_run_after_poll(Some(&started), "f1", &Err(hiccup), 66_500.0, None).unwrap();
        assert!(later.gone);

        // A paste settles pasting, bumps the version, and keeps the flow waiting on refusal.
        let mut pasting = started.clone();
        pasting.pasting = true;
        let refused = McpActionFailure { error: "bad url".into(), ..Default::default() };
        let after = mcp_sign_in_run_after_paste(Some(&pasting), "f1", &Err(refused), 3_000.0).unwrap();
        assert!(!after.pasting);
        assert_eq!(after.version, Some(1));
        assert_eq!(after.paste_error.as_ref().map(|error| error.error.as_str()), Some("bad url"));
        let ok_flow = flow(McpSignInPhase::Finishing);
        let moved = mcp_sign_in_run_after_paste(Some(&pasting), "f1", &Ok(ok_flow), 3_000.0).unwrap();
        assert_eq!(moved.paste_error, None);
        assert_eq!(moved.version, Some(1));

        // A cancel clears its error and applies the flow it ended.
        let mut cancelling = started.clone();
        cancelling.cancelling = true;
        let cancelled = mcp_sign_in_run_after_cancel(Some(&cancelling), "f1", &Ok(flow(McpSignInPhase::Cancelled)), 4_000.0).unwrap();
        assert!(!cancelled.cancelling);
        assert_eq!(cancelled.cancel_error, None);
        assert_eq!(cancelled.version, Some(1));
        assert!(mcp_sign_in_ended(cancelled.flow.as_ref().unwrap().phase));
        let failed_cancel = mcp_sign_in_run_after_cancel(Some(&cancelling), "f1", &Err(McpActionFailure::default()), 4_000.0).unwrap();
        assert!(failed_cancel.cancel_error.is_some());
        // A cancel of another flow is ignored.
        let ignored = mcp_sign_in_run_after_cancel(Some(&cancelling), "f9", &Ok(flow(McpSignInPhase::Cancelled)), 4_000.0);
        assert_eq!(ignored.as_ref(), Some(&cancelling));
    }

    #[test]
    fn requests_carry_their_bodies_and_deadlines() {
        let start = post_mcp_sign_in_request(McpScope::Project, "fs", Some("/work"), MCP_SIGN_IN_REQUEST_TIMEOUT_MS);
        assert_eq!(start.method(), "POST");
        assert_eq!(start.url(), "/api/mcp/sign-in");
        match &start {
            McpSignInRequest::Start { body, abort_at_deadline, timeout_ms } => {
                assert_eq!(body, "{\"scope\":\"project\",\"name\":\"fs\",\"cwd\":\"/work\"}");
                assert!(!abort_at_deadline);
                assert_eq!(*timeout_ms, 15_000);
            }
            other => panic!("start expected, got {:?}", other),
        }
        let no_cwd = post_mcp_sign_in_request(McpScope::Global, "fs", None, MCP_SIGN_IN_REQUEST_TIMEOUT_MS);
        assert_eq!(
            no_cwd,
            McpSignInRequest::Start {
                body: "{\"scope\":\"global\",\"name\":\"fs\"}".into(),
                timeout_ms: 15_000,
                abort_at_deadline: false
            }
        );

        assert_eq!(mcp_sign_in_flow_url("a b"), "/api/mcp/sign-in/a%20b");
        assert_eq!(get_mcp_sign_in_request("f1", 1_000).method(), "GET");
        assert!(get_mcp_sign_in_request("f1", 1_000).url().ends_with("/f1"));
        match paste_mcp_sign_in_request("f1", "http://127.0.0.1/cb?code=1", 1_000) {
            McpSignInRequest::Paste { body, .. } => assert_eq!(body, "{\"redirectUrl\":\"http://127.0.0.1/cb?code=1\"}"),
            other => panic!("paste expected, got {:?}", other),
        }
        assert_eq!(cancel_mcp_sign_in_request("f1", 1_000).method(), "DELETE");

        let failure = mcp_sign_in_timeout_failure(&get_mcp_sign_in_request("f1", 1_000));
        assert!(failure.timed_out);
        assert_eq!(failure.error, "GET /api/mcp/sign-in/f1 did not answer within 1000 ms");
    }
}

#[cfg(test)]
mod mcp_sign_in_helpers_depth_tests {
    use super::*;

    #[test]
    fn sign_in_link_normalizes_like_new_url_href() {
        assert_eq!(
            mcp_sign_in_link(Some("HTTPS://Accounts.Example.COM")),
            Some("https://accounts.example.com/".to_string())
        );
        assert_eq!(
            mcp_sign_in_link(Some("http://accounts.example.com:80/auth?x=1#top")),
            Some("http://accounts.example.com/auth?x=1#top".to_string())
        );
        assert_eq!(
            mcp_sign_in_link(Some("https://accounts.example.com:443/auth")),
            Some("https://accounts.example.com/auth".to_string())
        );
        assert_eq!(
            mcp_sign_in_link(Some("https://accounts.example.com:8443/auth")),
            Some("https://accounts.example.com:8443/auth".to_string())
        );
        assert_eq!(mcp_sign_in_link(Some("ftp://accounts.example.com/auth")), None);
        assert_eq!(mcp_sign_in_link(Some("not a url")), None);
        assert_eq!(mcp_sign_in_link(Some("https://bad host/auth")), None);
        assert_eq!(mcp_sign_in_link(Some("")), None);
    }

    #[test]
    fn active_flow_and_block_decisions_keep_the_source_rules() {
        assert!(!mcp_sign_in_active(None));
        let mut run = McpSignInRun::default();
        assert!(!mcp_sign_in_active(Some(&run)));
        run.flow = Some(McpSignInFlowInfo {
            scope: McpScope::Global,
            name: "fs".into(),
            flow_id: "f".into(),
            config_key: "k".into(),
            phase: McpSignInPhase::Authorize,
            authorization_url: None,
            redirect_url: None,
            expires_in_ms: 60_000,
            already_signed_in: false,
            refreshed: false,
            result: None,
            failure: None,
            error: None,
        });
        assert!(mcp_sign_in_active(Some(&run)));
        run.gone = true;
        assert!(!mcp_sign_in_active(Some(&run)));
        run.gone = false;
        run.flow.as_mut().unwrap().phase = McpSignInPhase::Done;
        assert!(!mcp_sign_in_active(Some(&run)));
    }
}
