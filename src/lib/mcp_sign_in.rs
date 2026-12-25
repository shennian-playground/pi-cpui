//! Translated from pi-web `lib/mcp-sign-in.ts`: Settings › MCP's sign-in (ADR 0006), run as
//! `pi mcp login` runs it (SDK `extensions/mcp/cli.js` login()): connect once, to learn whether the
//! server asks for a sign-in and to record its OAuth challenge; then the SDK's `signInMcpServer()`
//! with `connection.oauthSettings()`, the challenge, and a prompt — `showAuthorizationUrl` moves the
//! flow to `authorize`, and `promptForRedirectUrl` waits for a pasted address or the loopback
//! callback; then reconnect with the new tokens, list what the server offers, and record that as the
//! entry's status, as a Test would.
//!
//! What the SDK leaves to its caller, and this file does:
//! - **The flow outlives every request.** It lives in a registry under a random id; the browser polls
//!   it, and nothing ties it to a request signal or an event stream, so a phone that sleeps or a
//!   closed tab does not end it.
//! - **One flow per server per process.** The SDK keeps one PKCE verifier and one `state` per server
//!   (its name and URL, `mcpSignInKey()`) in `mcp-auth.json`, so two sign-ins of one server overwrite
//!   each other's and both fail. A second start joins the flow under way; a new flow of a server
//!   whose previous run is still unwinding waits for that run.
//! - **A time limit.** The SDK's loopback callback gives up after 5 minutes: the flow expires at the
//!   same 5 minutes (counted from its start, so it ends first). A flow that already has its code
//!   when the limit comes gets one grace period to finish the exchange.
//! - **A pasted address is checked first.** The SDK ends the whole sign-in on a paste that is not a
//!   URL, carries another sign-in's `state`, or has no `code`. `pasteMcpSignInRedirect()` refuses
//!   those (and an `error` answer) and leaves the flow waiting.
//! - **No browser at all** is a normal ending: a stored refresh token renews the tokens inside
//!   `signInMcpServer()`, which then never shows a page.
//! - **Signing out stops every write a run still has on its way.** A run writes `mcp-auth.json` only
//!   through stores that first check the server's sign-out count (`McpSignInWriteGuard`), and throw
//!   once it moved since the run started.
//!
//! TODO(untranslated): `runFlow()` / `openMcpSignInConnection()` / `createMcpSignInDeps()` — they need
//! the SDK's `McpServerConnection`, `signInMcpServer()`, its credential store and the event loop
//! (`AbortController`, `setTimeout`, `Promise`); none of which this crate has. What they decide is
//! translated: `write_guard_holds()`, `expiry_action()`, `show_authorization_url()`,
//! `read_pasted_redirect()` and the registry below.
//! TODO(untranslated): the registry lives on `globalThis` under `Symbol.for("pi-web:mcp-sign-in")`;
//! here one `McpSignInRegistry` is that process state, and a flow's id comes from a counter where the
//! source takes `randomUUID()`.

use crate::lib::mcp_config_values::ConfigValue;
use crate::lib::mcp_import_core::parse_url;
use crate::lib::mcp_import_links::query_params;
use crate::lib::mcp_sign_out::{mcp_sign_in_key, McpSignOutCounts};
use crate::lib::mcp_test::McpTestRun;
use crate::lib::text_cut::shorten_text;

pub const MODULE: &str = "lib/mcp-sign-in.ts";

/// How long a flow waits: the SDK's loopback callback gives up after 5 minutes too (pi-mcp
/// `OAuthCallbackServer`).
pub const MCP_SIGN_IN_TTL_MS: u64 = 5 * 60_000;
/// How long an ended flow stays readable, so the browser's next poll sees how it ended.
pub const MCP_SIGN_IN_KEEP_MS: u64 = 60_000;
/// How much longer a flow that has its code when the limit comes gets to finish: the SDK exchanges
/// it whatever Pi Web does, so expiring then would call a sign-in that is about to work "expired".
/// Once, then it expires.
pub const MCP_SIGN_IN_FINISH_GRACE_MS: u64 = 60_000;
/// Flows held at once; ended ones go first, oldest first.
pub const MCP_SIGN_IN_MAX_FLOWS: usize = 100;
/// The longest redirected address a paste may be.
pub const MCP_SIGN_IN_MAX_PASTE_CHARS: usize = 16 * 1024;

const DENIAL_MAX_CHARS: usize = 500;

/// `ENDED`: the phases a flow does not leave again.
pub const ENDED_PHASES: [&str; 4] = ["done", "failed", "cancelled", "expired"];

/// `McpSignInPhase` from `lib/api-types.ts`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
            Self::Connecting => "connecting",
            Self::Starting => "starting",
            Self::Authorize => "authorize",
            Self::Finishing => "finishing",
            Self::Done => "done",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
            Self::Expired => "expired",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Some(match value {
            "connecting" => Self::Connecting,
            "starting" => Self::Starting,
            "authorize" => Self::Authorize,
            "finishing" => Self::Finishing,
            "done" => Self::Done,
            "failed" => Self::Failed,
            "cancelled" => Self::Cancelled,
            "expired" => Self::Expired,
            _ => return None,
        })
    }

    /// `isEnded()`.
    pub fn is_ended(self) -> bool {
        ENDED_PHASES.contains(&self.as_str())
    }
}

/// Why a sign-in ended `failed`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum McpSignInFailure {
    /// The first connection failed without asking for a sign-in, so there is nothing to sign in to.
    ConnectFailed,
    /// The sign-in itself failed (discovery, registration, the page, the code, the tokens).
    SignInFailed,
    /// A test that runs a shell command held the queue too long.
    QueueTimedOut,
    /// Pi Web itself broke; the message says how.
    Internal,
}

impl McpSignInFailure {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ConnectFailed => "connect-failed",
            Self::SignInFailed => "sign-in-failed",
            Self::QueueTimedOut => "queue-timed-out",
            Self::Internal => "internal",
        }
    }
}

/// `McpRefusalReason` of the sign-in routes, from `lib/api-types.ts`. `lib/mcp-add.ts` holds the
/// members its own route uses; the integration may join the two enums.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignInRefusalReason {
    InvalidRequest,
    SignInUnknown,
    SignInNotWaiting,
    RedirectInvalid,
    RedirectStateMismatch,
    RedirectDenied,
    RedirectNoCode,
}

impl SignInRefusalReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::InvalidRequest => "invalid-request",
            Self::SignInUnknown => "sign-in-unknown",
            Self::SignInNotWaiting => "sign-in-not-waiting",
            Self::RedirectInvalid => "redirect-invalid",
            Self::RedirectStateMismatch => "redirect-state-mismatch",
            Self::RedirectDenied => "redirect-denied",
            Self::RedirectNoCode => "redirect-no-code",
        }
    }
}

/// A flow as the browser polls it (`McpSignInFlowInfo`).
#[derive(Clone, Debug, PartialEq)]
pub struct McpSignInFlowInfo {
    pub flow_id: String,
    /// `global` or `project`.
    pub scope: &'static str,
    pub name: String,
    pub config_key: String,
    pub phase: McpSignInPhase,
    pub expires_in_ms: u64,
    pub authorization_url: Option<String>,
    pub redirect_url: Option<String>,
    pub already_signed_in: bool,
    pub refreshed: bool,
    pub result: Option<McpTestRun>,
    pub failure: Option<McpSignInFailure>,
    pub error: Option<String>,
}

/// One sign-in: the source's `Flow`, without the SDK's handles (its controller, its timer, the
/// SDK's prompt) — the integration keeps those beside it.
#[derive(Clone, Debug, PartialEq)]
pub struct SignInFlow {
    pub id: String,
    /// `mcp_sign_in_key()` of the target's name and URL.
    pub key: String,
    pub scope: &'static str,
    pub name: String,
    pub config_key: String,
    /// `mcpOAuthUrl()` of the entry: what the tokens are stored under.
    pub url: String,
    /// The server's sign-out count when the flow started; its run writes nothing once that moved.
    pub sign_outs_at_start: usize,
    pub phase: McpSignInPhase,
    /// Milliseconds since the epoch.
    pub expires_at: u64,
    pub keep_ms: u64,
    /// How long a flow that has its code when the limit comes gets to finish.
    pub grace_ms: u64,
    /// The limit came while the code was being exchanged, and the flow got `grace_ms` more.
    pub graced: bool,
    pub authorization_url: Option<String>,
    pub redirect_url: Option<String>,
    /// The `state` the SDK stored last, read through the store it was given.
    pub stored_state: Option<String>,
    /// The `state` a pasted address must carry: the stored one when the page was shown.
    pub expected_state: Option<String>,
    /// The SDK's prompt is waiting for a pasted address: `flow.prompt !== undefined`. A paste to a
    /// flow that is not waiting is refused, as the SDK would end the sign-in on it.
    pub prompt_waiting: bool,
    pub saw_page: bool,
    pub already_signed_in: bool,
    pub refreshed: bool,
    pub result: Option<McpTestRun>,
    pub failure: Option<McpSignInFailure>,
    pub error: Option<String>,
}

/// What `end()` changes besides the phase.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FlowEnding {
    pub already_signed_in: bool,
    pub refreshed: bool,
    pub result: Option<McpTestRun>,
    pub failure: Option<McpSignInFailure>,
    pub error: Option<String>,
}

/// `isEnded(flow)`.
pub fn is_ended(flow: &SignInFlow) -> bool {
    flow.phase.is_ended()
}

/// Moves a flow that has not ended on; an ended one stays as it ended.
pub fn set_phase(flow: &mut SignInFlow, phase: McpSignInPhase) {
    if !is_ended(flow) {
        flow.phase = phase;
    }
}

/// `askForRedirect()`: the SDK's prompt starts waiting for a pasted address. `false` when the flow
/// has already ended, where the source settles the prompt with "" instead.
pub fn ask_for_redirect(flow: &mut SignInFlow) -> bool {
    if is_ended(flow) {
        return false;
    }
    flow.prompt_waiting = true;
    true
}

/// `describeFlow()`: a flow as the browser reads it.
pub fn describe_flow(flow: &SignInFlow, now: u64) -> McpSignInFlowInfo {
    let ended = is_ended(flow);
    let authorizing = flow.phase == McpSignInPhase::Authorize;
    McpSignInFlowInfo {
        flow_id: flow.id.clone(),
        scope: flow.scope,
        name: flow.name.clone(),
        config_key: flow.config_key.clone(),
        phase: flow.phase,
        expires_in_ms: if ended {
            0
        } else {
            flow.expires_at.saturating_sub(now)
        },
        authorization_url: if authorizing {
            flow.authorization_url.clone()
        } else {
            None
        },
        redirect_url: if authorizing {
            flow.redirect_url.clone()
        } else {
            None
        },
        already_signed_in: flow.already_signed_in,
        refreshed: flow.refreshed,
        result: flow.result.clone(),
        failure: flow.failure,
        error: flow.error.clone(),
    }
}

/// Drops ended flows, oldest first, while more than the cap are held. A flow under way is never
/// dropped.
pub fn prune(flows: &mut Vec<SignInFlow>) {
    let mut index = 0;
    while index < flows.len() {
        if flows.len() <= MCP_SIGN_IN_MAX_FLOWS {
            return;
        }
        if is_ended(&flows[index]) {
            flows.remove(index);
            continue;
        }
        index += 1;
    }
}

/// The guard of a flow's run: its server must not have been signed out since the flow started.
pub fn write_guard_holds(counts: &McpSignOutCounts, key: &str, at_start: usize) -> bool {
    counts.count(key) == at_start
}

/// `watchedStore()`'s `note()`: the `oauthState` the SDK saved, when it is a string.
pub fn stored_state_of(state: &ConfigValue) -> Option<String> {
    state
        .get("oauthState")
        .and_then(|value| value.as_str())
        .map(|value| value.to_string())
}

/// `showAuthorizationUrl()`: the page the SDK shows, and the `state` a paste must carry.
pub fn show_authorization_url(
    flow: &mut SignInFlow,
    href: &str,
    query: &[(String, String)],
) -> bool {
    if is_ended(flow) {
        return false;
    }
    flow.saw_page = true;
    flow.authorization_url = Some(href.to_string());
    if let Some((_, redirect)) = query.iter().find(|(name, _)| name == "redirect_uri") {
        if !redirect.is_empty() {
            flow.redirect_url = Some(redirect.clone());
        }
    }
    // The SDK reads the stored `state` back right before it shows the page, and compares a redirect
    // with that.
    let from_url = query
        .iter()
        .find(|(name, _)| name == "state")
        .map(|(_, value)| value.clone());
    flow.expected_state = flow.stored_state.clone().or(from_url);
    set_phase(flow, McpSignInPhase::Authorize);
    true
}

/// What the time limit does to a flow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExpiryAction {
    /// The code is being exchanged: one grace period, then it expires.
    Grace,
    Expire,
}

/// `armExpiry()`'s decision when the limit comes.
pub fn expiry_action(flow: &SignInFlow) -> ExpiryAction {
    if flow.phase == McpSignInPhase::Finishing && !flow.graced {
        ExpiryAction::Grace
    } else {
        ExpiryAction::Expire
    }
}

/// A flow after its grace period started.
pub fn grant_grace(flow: &mut SignInFlow, now: u64) {
    flow.graced = true;
    flow.expires_at = now + flow.grace_ms;
}

/// `new URL(text).searchParams`: a query's parameters, where `+` is a space (`lib/mcp-import-links.ts`
/// keeps it instead, for base64).
fn search_params(search: &str) -> Vec<(String, String)> {
    query_params(&search.replace('+', " "))
}

/// What a pasted redirected address gave: the flow, or why it was refused and what the browser may
/// show.
#[derive(Clone, Debug, PartialEq)]
pub enum PasteResult {
    Ok {
        flow: McpSignInFlowInfo,
    },
    Refused {
        status: u16,
        reason: SignInRefusalReason,
        error: String,
        flow: Option<McpSignInFlowInfo>,
    },
}

/// The checks `pasteMcpSignInRedirect()` makes before the address reaches the SDK: a URL, this
/// sign-in's `state`, no `error` answer, and a `code`. A refused paste leaves the flow waiting, so a
/// typo or the wrong tab costs nothing.
pub fn read_pasted_redirect(flow: &mut SignInFlow, input: &str, now: u64) -> PasteResult {
    let refuse = |flow: &SignInFlow, status: u16, reason: SignInRefusalReason, error: String| {
        PasteResult::Refused {
            status,
            reason,
            error,
            flow: Some(describe_flow(flow, now)),
        }
    };
    // `!input.trim() || input.length > MCP_SIGN_IN_MAX_PASTE_CHARS`: `String.length` is UTF-16
    // code units.
    if input.trim().is_empty() || input.encode_utf16().count() > MCP_SIGN_IN_MAX_PASTE_CHARS {
        return refuse(
            flow,
            400,
            SignInRefusalReason::InvalidRequest,
            format!(
                "redirectUrl must be the redirected address, at most {MCP_SIGN_IN_MAX_PASTE_CHARS} characters"
            ),
        );
    }
    if !flow.prompt_waiting || flow.phase != McpSignInPhase::Authorize {
        return refuse(
            flow,
            409,
            SignInRefusalReason::SignInNotWaiting,
            format!(
                "The sign-in is {}, not waiting for a redirected address",
                flow.phase.as_str()
            ),
        );
    }
    let text = input.trim();
    let Some(parsed) = parse_url(text) else {
        return refuse(
            flow,
            400,
            SignInRefusalReason::RedirectInvalid,
            "Expected the full redirected address from the browser's address bar".to_string(),
        );
    };
    let query = search_params(&parsed.search);
    let param = |name: &str| {
        query
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.clone())
    };
    if flow.expected_state.is_none() || param("state") != flow.expected_state {
        return refuse(
            flow,
            400,
            SignInRefusalReason::RedirectStateMismatch,
            "The address belongs to a different sign-in".to_string(),
        );
    }
    if let Some(denied) = param("error").filter(|denied| !denied.is_empty()) {
        let description = param("error_description").unwrap_or(denied);
        return refuse(
            flow,
            400,
            SignInRefusalReason::RedirectDenied,
            shorten_text(&description, DENIAL_MAX_CHARS as i64),
        );
    }
    if param("code").is_none_or(|code| code.is_empty()) {
        return refuse(
            flow,
            400,
            SignInRefusalReason::RedirectNoCode,
            "The address does not contain an authorization code".to_string(),
        );
    }
    set_phase(flow, McpSignInPhase::Finishing);
    // The SDK's prompt is answered: `prompt(text)` resolves, and the flow no longer waits.
    flow.prompt_waiting = false;
    PasteResult::Ok {
        flow: describe_flow(flow, now),
    }
}

/// What starting a sign-in gave: the flow, and whether it joined one already under way.
#[derive(Clone, Debug, PartialEq)]
pub struct SignInStart {
    pub flow: McpSignInFlowInfo,
    pub joined: bool,
}

/// The registry the source keeps on `globalThis`: the flows, the sign-in under way per key, and the
/// end of the last run per key.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct McpSignInRegistry {
    flows: Vec<SignInFlow>,
    /// Sign-in key → the flow under way for it.
    active: Vec<(String, String)>,
    next_id: u64,
}

impl McpSignInRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn flows(&self) -> &[SignInFlow] {
        &self.flows
    }

    pub fn flow(&self, id: &str) -> Option<&SignInFlow> {
        self.flows.iter().find(|flow| flow.id == id)
    }

    /// The flow under way for a server, if any.
    pub fn active_for(&self, name: &str, url: &str) -> Option<&SignInFlow> {
        let key = mcp_sign_in_key(name, url).ok()?;
        let id = self
            .active
            .iter()
            .find(|(active, _)| *active == key)
            .map(|(_, id)| id.clone())?;
        self.flow(&id)
    }

    /// Starts signing in to a server, or joins the sign-in under way for its name and URL.
    pub fn start(
        &mut self,
        name: &str,
        url: &str,
        scope: &'static str,
        config_key: &str,
        counts: &McpSignOutCounts,
        now: u64,
        ttl_ms: u64,
    ) -> Result<SignInStart, String> {
        let key = mcp_sign_in_key(name, url)?;
        if let Some(flow) = self.active_for(name, url) {
            if !is_ended(flow) {
                return Ok(SignInStart {
                    flow: describe_flow(flow, now),
                    joined: true,
                });
            }
        }
        self.next_id += 1;
        let flow = SignInFlow {
            id: format!("flow-{}", self.next_id),
            key: key.clone(),
            scope,
            name: name.to_string(),
            config_key: config_key.to_string(),
            url: url.to_string(),
            sign_outs_at_start: counts.count(&key),
            phase: McpSignInPhase::Connecting,
            expires_at: now + ttl_ms,
            keep_ms: MCP_SIGN_IN_KEEP_MS,
            grace_ms: MCP_SIGN_IN_FINISH_GRACE_MS,
            graced: false,
            authorization_url: None,
            redirect_url: None,
            stored_state: None,
            expected_state: None,
            prompt_waiting: false,
            saw_page: false,
            already_signed_in: false,
            refreshed: false,
            result: None,
            failure: None,
            error: None,
        };
        self.flows.push(flow.clone());
        self.active.retain(|(active, _)| *active != key);
        self.active.push((key, flow.id.clone()));
        prune(&mut self.flows);
        Ok(SignInStart {
            flow: describe_flow(&flow, now),
            joined: false,
        })
    }

    /// A flow as the browser polls it; `None` once it is forgotten or unknown.
    pub fn read(&self, id: &str, now: u64) -> Option<McpSignInFlowInfo> {
        self.flow(id).map(|flow| describe_flow(flow, now))
    }

    /// Hands a pasted redirected address on, after the checks.
    pub fn paste(&mut self, id: &str, input: &str, now: u64) -> PasteResult {
        let Some(flow) = self.flows.iter_mut().find(|flow| flow.id == id) else {
            return PasteResult::Refused {
                status: 404,
                reason: SignInRefusalReason::SignInUnknown,
                error: "No sign-in has that id: it ended over a minute ago, or Pi Web restarted"
                    .to_string(),
                flow: None,
            };
        };
        read_pasted_redirect(flow, input, now)
    }

    /// Ends a flow once, freeing its URL for a new flow. Returns whether it ended now, so the
    /// caller can stop what the flow waits on.
    pub fn end(&mut self, id: &str, phase: McpSignInPhase, extra: FlowEnding) -> bool {
        let Some(flow) = self.flows.iter_mut().find(|flow| flow.id == id) else {
            return false;
        };
        if is_ended(flow) {
            return false;
        }
        flow.already_signed_in = extra.already_signed_in;
        flow.refreshed = extra.refreshed;
        flow.result = extra.result;
        flow.failure = extra.failure;
        flow.error = extra.error;
        flow.phase = phase;
        // `end()` answers a waiting prompt with "", so nothing waits after it.
        flow.prompt_waiting = false;
        let key = flow.key.clone();
        let flow_id = flow.id.clone();
        if self
            .active
            .iter()
            .any(|(active, id)| *active == key && *id == flow_id)
        {
            self.active.retain(|(active, _)| *active != key);
        }
        true
    }

    /// Cancels a flow (an ended one stays as it ended).
    pub fn cancel(&mut self, id: &str, now: u64) -> Option<McpSignInFlowInfo> {
        self.flow(id)?;
        self.end(id, McpSignInPhase::Cancelled, FlowEnding::default());
        self.read(id, now)
    }

    /// Cancels the sign-in under way for server `name` at `url`, if any.
    pub fn cancel_for(&mut self, name: &str, url: &str) {
        if let Some(flow) = self.active_for(name, url) {
            let id = flow.id.clone();
            self.end(&id, McpSignInPhase::Cancelled, FlowEnding::default());
        }
    }

    /// Ends and forgets every flow.
    pub fn clear(&mut self) {
        let ids: Vec<String> = self.flows.iter().map(|flow| flow.id.clone()).collect();
        for id in ids {
            self.end(&id, McpSignInPhase::Cancelled, FlowEnding::default());
        }
        self.flows.clear();
        self.active.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flow() -> SignInFlow {
        SignInFlow {
            id: "flow-1".to_string(),
            key: "docs|https://example.com/mcp".to_string(),
            scope: "global",
            name: "docs".to_string(),
            config_key: "key".to_string(),
            url: "https://example.com/mcp".to_string(),
            sign_outs_at_start: 0,
            phase: McpSignInPhase::Connecting,
            expires_at: 5_000,
            keep_ms: MCP_SIGN_IN_KEEP_MS,
            grace_ms: MCP_SIGN_IN_FINISH_GRACE_MS,
            graced: false,
            authorization_url: None,
            redirect_url: None,
            stored_state: None,
            expected_state: None,
            prompt_waiting: false,
            saw_page: false,
            already_signed_in: false,
            refreshed: false,
            result: None,
            failure: None,
            error: None,
        }
    }

    fn authorizing() -> SignInFlow {
        let mut flow = flow();
        flow.phase = McpSignInPhase::Authorize;
        flow.expected_state = Some("st-1".to_string());
        // The SDK's prompt waits for a pasted address while the page is shown.
        flow.prompt_waiting = true;
        flow
    }

    #[test]
    fn a_phase_ends_or_it_does_not() {
        assert_eq!(McpSignInPhase::Connecting.as_str(), "connecting");
        assert_eq!(
            McpSignInPhase::parse("authorize"),
            Some(McpSignInPhase::Authorize)
        );
        assert_eq!(McpSignInPhase::parse("nope"), None);
        assert!(!McpSignInPhase::Connecting.is_ended());
        assert!(McpSignInPhase::Done.is_ended());
        assert!(McpSignInPhase::Expired.is_ended());
        assert_eq!(McpSignInFailure::QueueTimedOut.as_str(), "queue-timed-out");
        assert_eq!(
            SignInRefusalReason::RedirectStateMismatch.as_str(),
            "redirect-state-mismatch"
        );
    }

    #[test]
    fn an_ended_flow_stays_as_it_ended() {
        let mut flow = flow();
        set_phase(&mut flow, McpSignInPhase::Starting);
        assert_eq!(flow.phase, McpSignInPhase::Starting);
        flow.phase = McpSignInPhase::Cancelled;
        set_phase(&mut flow, McpSignInPhase::Done);
        assert_eq!(flow.phase, McpSignInPhase::Cancelled);
    }

    #[test]
    fn a_flow_is_described_as_the_browser_reads_it() {
        let flow = flow();
        let info = describe_flow(&flow, 2_000);
        assert_eq!(info.flow_id, "flow-1");
        assert_eq!(info.phase, McpSignInPhase::Connecting);
        assert_eq!(info.expires_in_ms, 3_000);
        assert_eq!(info.authorization_url, None);

        // The page and where it sends the browser back are shown only while waiting for it.
        let mut flow = authorizing();
        flow.authorization_url = Some("https://auth.example.com/authorize?state=st-1".to_string());
        flow.redirect_url = Some("http://localhost:1234/callback".to_string());
        let info = describe_flow(&flow, 2_000);
        assert_eq!(
            info.authorization_url.as_deref(),
            Some("https://auth.example.com/authorize?state=st-1")
        );
        assert_eq!(
            info.redirect_url.as_deref(),
            Some("http://localhost:1234/callback")
        );
        set_phase(&mut flow, McpSignInPhase::Finishing);
        let info = describe_flow(&flow, 2_000);
        assert_eq!(info.authorization_url, None);
        assert_eq!(info.redirect_url, None);

        // An ended flow has no time left, whatever the clock says.
        flow.phase = McpSignInPhase::Done;
        flow.already_signed_in = true;
        let info = describe_flow(&flow, 1);
        assert_eq!(info.expires_in_ms, 0);
        assert!(info.already_signed_in);
    }

    #[test]
    fn ended_flows_go_first_when_the_registry_is_full() {
        let mut flows: Vec<SignInFlow> = (0..102)
            .map(|index| {
                let mut flow = flow();
                flow.id = format!("flow-{index}");
                flow.phase = if index < 2 {
                    McpSignInPhase::Cancelled
                } else {
                    McpSignInPhase::Connecting
                };
                flow
            })
            .collect();
        prune(&mut flows);
        assert_eq!(flows.len(), 100);
        assert_eq!(flows[0].id, "flow-2", "the two ended ones went first");
        // Nothing more can go while every flow is under way.
        prune(&mut flows);
        assert_eq!(flows.len(), 100);
    }

    #[test]
    fn the_state_the_sdk_saved_is_watched() {
        assert_eq!(
            stored_state_of(&ConfigValue::object(vec![(
                "oauthState",
                ConfigValue::String("st-1".to_string())
            )])),
            Some("st-1".to_string())
        );
        assert_eq!(
            stored_state_of(&ConfigValue::object(Vec::<(String, ConfigValue)>::new())),
            None
        );
        assert_eq!(
            stored_state_of(&ConfigValue::object(vec![(
                "oauthState",
                ConfigValue::Number(1.0)
            )])),
            None,
            "only a string is a state"
        );
    }

    #[test]
    fn the_page_moves_the_flow_to_authorize() {
        let mut fresh = flow();
        let query = vec![
            (
                "redirect_uri".to_string(),
                "http://localhost:1/cb".to_string(),
            ),
            ("state".to_string(), "from-url".to_string()),
        ];
        assert!(show_authorization_url(
            &mut fresh,
            "https://auth.example.com/authorize?state=from-url",
            &query
        ));
        assert!(fresh.saw_page);
        assert_eq!(fresh.phase, McpSignInPhase::Authorize);
        assert_eq!(
            fresh.authorization_url.as_deref(),
            Some("https://auth.example.com/authorize?state=from-url")
        );
        assert_eq!(fresh.redirect_url.as_deref(), Some("http://localhost:1/cb"));
        // No stored state: the page's own `state` is the one a paste must carry.
        assert_eq!(fresh.expected_state.as_deref(), Some("from-url"));

        // The stored state wins: it is what the SDK compares a redirect with.
        let mut stored = flow();
        stored.stored_state = Some("stored".to_string());
        show_authorization_url(&mut stored, "https://auth.example.com/authorize", &query);
        assert_eq!(stored.expected_state.as_deref(), Some("stored"));

        // An ended flow shows nothing.
        let mut ended = authorizing();
        ended.phase = McpSignInPhase::Expired;
        assert!(!show_authorization_url(
            &mut ended,
            "https://auth.example.com/x",
            &[]
        ));
        assert_eq!(ended.authorization_url, None);
    }

    #[test]
    fn a_flow_that_has_its_code_gets_one_grace_period() {
        let mut flow = flow();
        assert_eq!(expiry_action(&flow), ExpiryAction::Expire);
        flow.phase = McpSignInPhase::Finishing;
        assert_eq!(expiry_action(&flow), ExpiryAction::Grace);
        grant_grace(&mut flow, 1_000);
        assert!(flow.graced);
        assert_eq!(flow.expires_at, 1_000 + MCP_SIGN_IN_FINISH_GRACE_MS);
        assert_eq!(
            expiry_action(&flow),
            ExpiryAction::Expire,
            "once, then it expires"
        );
    }

    #[test]
    fn a_pasted_address_is_checked_before_it_is_handed_on() {
        let mut flow = authorizing();
        let address = "http://localhost:1/cb?state=st-1&code=abc";
        let result = read_pasted_redirect(&mut flow, address, 1_000);
        let PasteResult::Ok { flow: info } = result else {
            panic!("{result:?}");
        };
        assert_eq!(info.phase, McpSignInPhase::Finishing);
        assert_eq!(flow.phase, McpSignInPhase::Finishing);
    }

    #[test]
    fn a_paste_that_would_end_the_sign_in_is_refused() {
        let mut waiting = authorizing();
        let refused = |result: PasteResult| match result {
            PasteResult::Refused { status, reason, .. } => (status, reason.as_str()),
            other => panic!("{other:?}"),
        };
        assert_eq!(
            refused(read_pasted_redirect(&mut waiting, "   ", 1_000)),
            (400, "invalid-request")
        );
        assert_eq!(
            refused(read_pasted_redirect(
                &mut waiting,
                &"x".repeat(20_000),
                1_000
            )),
            (400, "invalid-request")
        );
        assert_eq!(
            refused(read_pasted_redirect(&mut waiting, "not a url", 1_000)),
            (400, "redirect-invalid")
        );
        assert_eq!(
            refused(read_pasted_redirect(
                &mut waiting,
                "http://localhost:1/cb?state=other&code=abc",
                1_000
            )),
            (400, "redirect-state-mismatch")
        );
        // No state at all: the address cannot be this sign-in's.
        let mut stateless = waiting.clone();
        stateless.expected_state = None;
        assert_eq!(
            refused(read_pasted_redirect(
                &mut stateless,
                "http://localhost:1/cb?state=st-1&code=abc",
                1_000
            )),
            (400, "redirect-state-mismatch")
        );
        // An `error` answer says why.
        let PasteResult::Refused { error, .. } = read_pasted_redirect(
            &mut waiting,
            "http://localhost:1/cb?state=st-1&error=access_denied&error_description=The+user+said+no",
            1_000,
        ) else {
            panic!("expected a refusal");
        };
        assert_eq!(error, "The user said no");
        assert_eq!(
            refused(read_pasted_redirect(
                &mut waiting,
                "http://localhost:1/cb?state=st-1&error=access_denied",
                1_000
            )),
            (400, "redirect-denied")
        );
        assert_eq!(
            refused(read_pasted_redirect(
                &mut waiting,
                "http://localhost:1/cb?state=st-1",
                1_000
            )),
            (400, "redirect-no-code")
        );
        // A refused paste leaves the flow waiting.
        assert_eq!(waiting.phase, McpSignInPhase::Authorize);
        // A flow that is not waiting for an address has nothing to hand on.
        let mut connecting = flow();
        let result = read_pasted_redirect(
            &mut connecting,
            "http://localhost:1/cb?state=st-1&code=abc",
            1_000,
        );
        let PasteResult::Refused { status, error, .. } = result else {
            panic!("{result:?}");
        };
        assert_eq!(status, 409);
        assert_eq!(
            error,
            "The sign-in is connecting, not waiting for a redirected address"
        );
    }

    #[test]
    fn a_second_start_joins_the_flow_under_way() {
        let counts = McpSignOutCounts::new();
        let mut registry = McpSignInRegistry::new();
        let first = registry
            .start(
                "docs",
                "https://example.com/mcp",
                "global",
                "key",
                &counts,
                1_000,
                MCP_SIGN_IN_TTL_MS,
            )
            .expect("a flow");
        assert!(!first.joined);
        assert_eq!(first.flow.expires_in_ms, MCP_SIGN_IN_TTL_MS);
        let second = registry
            .start(
                "docs",
                "https://example.com/mcp",
                "global",
                "key",
                &counts,
                2_000,
                MCP_SIGN_IN_TTL_MS,
            )
            .expect("the same flow");
        assert!(second.joined);
        assert_eq!(second.flow.flow_id, first.flow.flow_id);
        assert_eq!(registry.flows().len(), 1);
        assert!(registry
            .active_for("docs", "https://example.com/mcp")
            .is_some());
    }

    #[test]
    fn a_cancelled_flow_leaves_its_url_free() {
        let counts = McpSignOutCounts::new();
        let mut registry = McpSignInRegistry::new();
        let first = registry
            .start(
                "docs",
                "https://example.com/mcp",
                "global",
                "key",
                &counts,
                1_000,
                MCP_SIGN_IN_TTL_MS,
            )
            .unwrap();
        let cancelled = registry.cancel(&first.flow.flow_id, 2_000).expect("a flow");
        assert_eq!(cancelled.phase, McpSignInPhase::Cancelled);
        assert!(registry
            .active_for("docs", "https://example.com/mcp")
            .is_none());
        // The next start is a new flow, not a join.
        let next = registry
            .start(
                "docs",
                "https://example.com/mcp",
                "global",
                "key",
                &counts,
                3_000,
                MCP_SIGN_IN_TTL_MS,
            )
            .unwrap();
        assert!(!next.joined);
        assert_ne!(next.flow.flow_id, first.flow.flow_id);
        // Cancelling twice keeps the first ending.
        let again = registry.cancel(&first.flow.flow_id, 4_000).expect("a flow");
        assert_eq!(again.phase, McpSignInPhase::Cancelled);
    }

    #[test]
    fn a_paste_of_an_unknown_flow_is_a_404() {
        let mut registry = McpSignInRegistry::new();
        let result = registry.paste("nope", "http://localhost:1/cb", 1_000);
        let PasteResult::Refused {
            status,
            reason,
            error,
            flow,
        } = result
        else {
            panic!("{result:?}");
        };
        assert_eq!(status, 404);
        assert_eq!(reason.as_str(), "sign-in-unknown");
        assert!(error.contains("No sign-in has that id"));
        assert_eq!(flow, None);
    }

    #[test]
    fn signing_out_cancels_the_sign_in_under_way() {
        let counts = McpSignOutCounts::new();
        let mut registry = McpSignInRegistry::new();
        let started = registry
            .start(
                "docs",
                "https://example.com/mcp",
                "global",
                "key",
                &counts,
                1_000,
                MCP_SIGN_IN_TTL_MS,
            )
            .unwrap();
        let key = mcp_sign_in_key("docs", "https://example.com/mcp").unwrap();
        assert!(write_guard_holds(&counts, &key, 0));
        counts.note_sign_out(&key);
        assert!(
            !write_guard_holds(&counts, &key, 0),
            "a write after the sign-out throws"
        );
        registry.cancel_for("docs", "https://example.com/mcp");
        assert_eq!(
            registry
                .read(&started.flow.flow_id, 2_000)
                .map(|flow| flow.phase),
            Some(McpSignInPhase::Cancelled)
        );
    }

    #[test]
    fn clearing_ends_every_flow() {
        let counts = McpSignOutCounts::new();
        let mut registry = McpSignInRegistry::new();
        registry
            .start(
                "docs",
                "https://example.com/mcp",
                "global",
                "key",
                &counts,
                1_000,
                MCP_SIGN_IN_TTL_MS,
            )
            .unwrap();
        registry
            .start(
                "other",
                "https://other.example.com/mcp",
                "project",
                "key2",
                &counts,
                1_000,
                MCP_SIGN_IN_TTL_MS,
            )
            .unwrap();
        assert_eq!(registry.flows().len(), 2);
        registry.clear();
        assert!(registry.flows().is_empty());
    }
}

#[cfg(test)]
mod mcp_sign_in_depth_tests {
    //! The registry and the paste checks `pasteMcpSignInRedirect()` makes: an unknown id, a flow
    //! whose SDK prompt is not waiting, the size limit (`String.length`), and the flow that joins.
    use super::*;

    fn registry() -> (McpSignInRegistry, McpSignOutCounts) {
        (McpSignInRegistry::new(), McpSignOutCounts::new())
    }

    fn started(registry: &mut McpSignInRegistry, counts: &McpSignOutCounts) -> SignInStart {
        registry
            .start(
                "docs",
                "https://example.com/mcp",
                "global",
                "key",
                counts,
                1_000,
                MCP_SIGN_IN_TTL_MS,
            )
            .unwrap()
    }

    fn refused(result: PasteResult) -> (u16, &'static str) {
        match result {
            PasteResult::Refused { status, reason, .. } => (status, reason.as_str()),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn an_unknown_id_is_a_404_without_a_flow() {
        let (mut registry, _) = registry();
        match registry.paste("nope", "http://localhost/cb?state=s&code=c", 1_000) {
            PasteResult::Refused {
                status,
                reason,
                error,
                flow,
            } => {
                assert_eq!(status, 404);
                assert_eq!(reason, SignInRefusalReason::SignInUnknown);
                assert_eq!(
                    error,
                    "No sign-in has that id: it ended over a minute ago, or Pi Web restarted"
                );
                assert_eq!(flow, None);
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_paste_waits_for_the_sdk_prompt() {
        let (mut registry, counts) = registry();
        let start = started(&mut registry, &counts);
        let id = start.flow.flow_id.clone();
        assert!(!start.joined);
        // The page shown, but the prompt not asked for yet: `!prompt || phase !== "authorize"`.
        {
            let flow = registry
                .flows
                .iter_mut()
                .find(|flow| flow.id == id)
                .unwrap();
            flow.phase = McpSignInPhase::Authorize;
            flow.expected_state = Some("st-1".to_string());
        }
        assert_eq!(
            refused(registry.paste(&id, "http://localhost/cb?state=st-1&code=abc", 1_000)),
            (409, "sign-in-not-waiting")
        );
        // The SDK asks for the address: the flow waits, and the same paste is taken.
        {
            let flow = registry
                .flows
                .iter_mut()
                .find(|flow| flow.id == id)
                .unwrap();
            assert!(ask_for_redirect(flow));
        }
        let PasteResult::Ok { flow } =
            registry.paste(&id, "http://localhost/cb?state=st-1&code=abc", 1_000)
        else {
            panic!("expected the paste to be taken");
        };
        assert_eq!(flow.phase, McpSignInPhase::Finishing);
    }

    #[test]
    fn a_paste_after_the_flow_ended_is_refused() {
        let (mut registry, counts) = registry();
        let start = started(&mut registry, &counts);
        let id = start.flow.flow_id.clone();
        {
            let flow = registry
                .flows
                .iter_mut()
                .find(|flow| flow.id == id)
                .unwrap();
            flow.phase = McpSignInPhase::Authorize;
            flow.expected_state = Some("st-1".to_string());
            ask_for_redirect(flow);
        }
        registry.cancel(&id, 1_000);
        // `end()` answers the waiting prompt with "" and clears it.
        assert_eq!(
            refused(registry.paste(&id, "http://localhost/cb?state=st-1&code=abc", 1_000)),
            (409, "sign-in-not-waiting")
        );
        let flow = registry.flow(&id).unwrap();
        assert_eq!(flow.phase, McpSignInPhase::Cancelled);
        assert!(!flow.prompt_waiting);
    }

    #[test]
    fn the_paste_limit_counts_utf16_code_units() {
        // `input.length > MCP_SIGN_IN_MAX_PASTE_CHARS`; a URL parser would refuse these anyway,
        // so the difference shows as `redirect-invalid` at the limit and `invalid-request` past it.
        let (mut registry, counts) = registry();
        let start = started(&mut registry, &counts);
        let id = start.flow.flow_id.clone();
        {
            let flow = registry
                .flows
                .iter_mut()
                .find(|flow| flow.id == id)
                .unwrap();
            flow.phase = McpSignInPhase::Authorize;
            flow.expected_state = Some("st-1".to_string());
            ask_for_redirect(flow);
        }
        let at_limit = "h".repeat(MCP_SIGN_IN_MAX_PASTE_CHARS);
        assert_eq!(
            refused(registry.paste(&id, &at_limit, 1_000)),
            (400, "redirect-invalid")
        );
        let past_limit = "h".repeat(MCP_SIGN_IN_MAX_PASTE_CHARS + 1);
        assert_eq!(
            refused(registry.paste(&id, &past_limit, 1_000)),
            (400, "invalid-request")
        );
    }

    #[test]
    fn a_second_start_joins_the_flow_under_way() {
        let (mut registry, counts) = registry();
        let first = started(&mut registry, &counts);
        let second = started(&mut registry, &counts);
        assert!(second.joined);
        assert_eq!(second.flow.flow_id, first.flow.flow_id);
        assert_eq!(registry.flows().len(), 1);
        // Once it ended, a start is a new flow with a new id.
        registry.end(
            &first.flow.flow_id,
            McpSignInPhase::Done,
            FlowEnding::default(),
        );
        let third = started(&mut registry, &counts);
        assert!(!third.joined);
        assert_ne!(third.flow.flow_id, first.flow.flow_id);
    }

    #[test]
    fn a_flow_records_the_sign_outs_it_started_with() {
        let (mut registry, counts) = registry();
        let start = started(&mut registry, &counts);
        assert_eq!(start.flow.flow_id, "flow-1");
        let flow = registry.flow(&start.flow.flow_id).unwrap();
        assert_eq!(flow.sign_outs_at_start, 0);
        let key = mcp_sign_in_key("docs", "https://example.com/mcp").unwrap();
        assert!(write_guard_holds(&counts, &key, flow.sign_outs_at_start));
        counts.note_sign_out(&key);
        assert!(!write_guard_holds(&counts, &key, flow.sign_outs_at_start));
    }
}

/// `McpSignInStartOptions`: the time limit, how long an ended flow stays
/// readable, and the finish grace; the constants by default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct McpSignInStartOptions {
    pub ttl_ms: u64,
    pub keep_ms: u64,
    pub finish_grace_ms: u64,
}

impl Default for McpSignInStartOptions {
    fn default() -> Self {
        Self {
            ttl_ms: MCP_SIGN_IN_TTL_MS,
            keep_ms: MCP_SIGN_IN_KEEP_MS,
            finish_grace_ms: MCP_SIGN_IN_FINISH_GRACE_MS,
        }
    }
}

impl McpSignInRegistry {
    /// `startMcpSignIn` with its options: keep/grace land on the new flow.
    #[allow(clippy::too_many_arguments)]
    pub fn start_mcp_sign_in(
        &mut self,
        name: &str,
        url: &str,
        scope: &'static str,
        config_key: &str,
        counts: &McpSignOutCounts,
        now: u64,
        options: McpSignInStartOptions,
    ) -> Result<SignInStart, String> {
        let started = self.start(name, url, scope, config_key, counts, now, options.ttl_ms)?;
        if !started.joined {
            if let Some(flow) = self.flows.iter_mut().find(|flow| flow.id == started.flow.flow_id) {
                flow.keep_ms = options.keep_ms;
                flow.grace_ms = options.finish_grace_ms;
            }
        }
        Ok(started)
    }

    /// `readMcpSignIn`.
    pub fn read_mcp_sign_in(&self, flow_id: &str, now: u64) -> Option<McpSignInFlowInfo> {
        self.read(flow_id, now)
    }

    /// `cancelMcpSignIn`.
    pub fn cancel_mcp_sign_in(&mut self, flow_id: &str, now: u64) -> Option<McpSignInFlowInfo> {
        self.cancel(flow_id, now)
    }

    /// `cancelMcpSignInsFor`.
    pub fn cancel_mcp_sign_ins_for(&mut self, name: &str, url: &str) {
        self.cancel_for(name, url)
    }

    /// `clearMcpSignIns`.
    pub fn clear_mcp_sign_ins(&mut self) {
        self.clear()
    }
}

/// `signOutMcpServer`: bar every run started before now from writing, cancel
/// the active sign-in, and only then remove the credentials. A missing
/// `mcp-auth.json` is not created just to find nothing in it. `auth_file`
/// is whether it exists; `remove` is the SDK store's removal, answering
/// whether it held anything.
pub fn sign_out_mcp_server(
    registry: &mut McpSignInRegistry,
    counts: &McpSignOutCounts,
    name: &str,
    url: &str,
    auth_file_exists: bool,
    remove: &dyn Fn(&str, &str) -> bool,
) -> Result<bool, String> {
    counts.note_sign_out(&mcp_sign_in_key(name, url)?);
    registry.cancel_mcp_sign_ins_for(name, url);
    if !auth_file_exists {
        return Ok(false);
    }
    Ok(remove(name, url))
}

#[cfg(test)]
mod mcp_sign_in_depth2_tests {
    use super::*;

    #[test]
    fn sign_out_bars_writers_cancels_then_removes() {
        let counts = McpSignOutCounts::new();
        let mut registry = McpSignInRegistry::new();
        let started = registry
            .start_mcp_sign_in(
                "docs",
                "https://example.com/mcp",
                "global",
                "k",
                &counts,
                1000,
                McpSignInStartOptions {
                    ttl_ms: 5000,
                    keep_ms: 1234,
                    finish_grace_ms: 5678,
                },
            )
            .unwrap();
        assert!(!started.joined);
        let flow = registry.flow(&started.flow.flow_id).unwrap();
        assert_eq!(flow.keep_ms, 1234);
        assert_eq!(flow.grace_ms, 5678);
        assert_eq!(flow.expires_at, 6000);
        // Joining keeps the first flow's options.
        let joined = registry
            .start_mcp_sign_in(
                "docs",
                "https://example.com/mcp",
                "global",
                "k",
                &counts,
                2000,
                McpSignInStartOptions::default(),
            )
            .unwrap();
        assert!(joined.joined);
        assert_eq!(registry.flow(&started.flow.flow_id).unwrap().keep_ms, 1234);

        let removed = sign_out_mcp_server(
            &mut registry,
            &counts,
            "docs",
            "https://example.com/mcp",
            true,
            &|name, url| name == "docs" && url == "https://example.com/mcp",
        )
        .unwrap();
        assert!(removed);
        // The active flow was cancelled and writers are barred.
        assert_eq!(
            registry.read_mcp_sign_in(&started.flow.flow_id, 3000).unwrap().phase,
            McpSignInPhase::Cancelled
        );
        let key = mcp_sign_in_key("docs", "https://example.com/mcp").unwrap();
        assert_eq!(counts.count(&key), 1);
        // Missing auth file: nothing removed, sign-out still counted.
        let removed = sign_out_mcp_server(
            &mut registry,
            &counts,
            "docs",
            "https://example.com/mcp",
            false,
            &|_, _| panic!("must not remove"),
        )
        .unwrap();
        assert!(!removed);
        assert_eq!(counts.count(&key), 2);
    }
}
