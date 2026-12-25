//! Translated from pi-web `lib/mcp-host.ts`: the MCP host extension (`pi-web-mcp-host`), which
//! keeps a session's `mcp.json` servers registered with pi, and watches their transports so
//! Settings › MCP can say how each one is.
//!
//! What the host owns: registering and unregistering servers as their entries change, a
//! prompt's wait for the servers it needs, the idle timer that releases them after a
//! session's last run, and the statuses it writes to `lib/mcp-status.ts`. Project trust is
//! read fresh on every sync, never taken from the wrapper.
//!
//! The extension does not report connection state, so the host watches the transports it
//! creates through the factory pi-web gives it. A transport exists only once the extension
//! has assigned the server's connection, which is what makes unregistering safe: before that,
//! the extension's removal finds no connection to close, then connects the server anyway and
//! loses it. What the host sees — every transport of a server, reconnects included, and what
//! stops it registering one — goes to the status store for Settings › MCP, keyed by the entry
//! as its file holds it.
//!
//! Translated here: the idle-timeout setting, the exposure fallback, the two watchers (pure
//! state machines over the messages a transport sends and answers), the attempt states and
//! their status names, the conflict message, and an untrusted project's entries.
//!
//! TODO(untranslated): `HostInstance`/`McpHost` — the registration bookkeeping (sync,
//! unregister, abandoned connections, prompt waits, the idle timer, the debug panel) needs
//! pi's `ExtensionAPI`, `ExtensionContext` and the SDK's `McpServerConnection`, none of which
//! this crate has; its decisions are kept as `ConnectAttempt`, `ConnectionWatch` and
//! `TransportWatch` below.
//! TODO(untranslated): `watchConnection()`/`watchTransport()` add listeners and own `send`,
//! `start` and `close` properties on a live transport; here the same transitions are
//! `ConnectionWatch`/`TransportWatch`, fed by the caller with what the transport did.
//! TODO(untranslated): `node:fs` (`openSync`/`fstatSync`/`readSync`/`realpathSync`) in
//! `untrustedProjectServerEntries()` — the file comes in as `UntrustedFile` metadata and a
//! read callback.

use crate::lib::mcp_config_read::{has_parent_directory_segment, McpScope};
use crate::lib::mcp_config_values::ConfigValue;

pub const MODULE: &str = "lib/mcp-host.ts";

pub const MCP_HOST_EXTENSION_NAME: &str = "pi-web-mcp-host";

pub const DEFAULT_MCP_IDLE_MS: u64 = 10 * 60 * 1000;
pub const PROMPT_WAIT_MS: u64 = 10_000;
/// How long an unregister waits for the extension to start a connection it can close. One
/// that starts later is refused its transport.
pub const REPLACE_WAIT_MS: u64 = 5_000;
/// The request methods whose answers settle an attempt.
pub const LIST_METHODS: [&str; 1] = ["tools/list"];
/// MCP 2026-07-28, the stateless revision (pi-mcp's `STATELESS_PROTOCOL_VERSION`).
pub const STATELESS_PROTOCOL_VERSION: &str = "2026-07-28";

/// How many of an untrusted project's entries a sync reports as `not-trusted`. Every one is a
/// record in the status store, which holds 500 across all entries, and a repository can declare
/// tens of thousands.
pub const MCP_UNTRUSTED_REPORT_MAX: usize = 100;

pub const PROJECT_CONFIG_MAX_BYTES: u64 = 1024 * 1024;

/// `PI_WEB_MCP_IDLE_MS`: how long a session's MCP servers stay connected after its last run.
/// Unset or blank is 10 minutes, `0` keeps them until the session closes, and invalid values
/// fall back to the default.
pub fn resolve_mcp_idle_ms(raw_value: Option<&str>) -> u64 {
    if let Some(raw) = raw_value {
        if !raw.trim().is_empty() {
            if let Ok(parsed) = raw.trim().parse::<f64>() {
                if parsed.is_finite() && (0.0..=2_147_483_647.0).contains(&parsed) {
                    return parsed as u64;
                }
            }
        }
    }
    DEFAULT_MCP_IDLE_MS
}

/// Without a working codemode sandbox, tools only scripts can reach would be unreachable;
/// `deferred` offers them through `tool_search` instead. The config is `loadMcpConfig()`'s,
/// whose validator already resolved the `codemode-deferred` alias to `codemode`.
pub fn with_reachable_exposure(config: &ConfigValue, codemode_available: bool) -> ConfigValue {
    if codemode_available {
        return config.clone();
    }
    let reachable = |value: &str| -> String {
        if value == "codemode" {
            "deferred".to_string()
        } else {
            value.to_string()
        }
    };
    let mut config = config.clone();
    let exposure = config
        .get("exposure")
        .and_then(|exposure| exposure.as_str())
        .unwrap_or("codemode")
        .to_string();
    config.set_key("exposure", ConfigValue::String(reachable(&exposure)));
    if let Some(ConfigValue::Object(entries)) = config.get_mut("toolExposure") {
        for (_, value) in entries.iter_mut() {
            if let ConfigValue::String(text) = value {
                *text = reachable(text);
            }
        }
    }
    config
}

// ---------------------------------------------------------------------------
// Watching a connection through its transport
// ---------------------------------------------------------------------------

/// What one transport of a server did, as `watchTransport()` reports it.
#[derive(Clone, Debug, PartialEq)]
pub enum McpTransportEvent {
    Ready,
    /// It closed before the server was ready: the connection failed, or the server asked for a
    /// sign-in. `restarts`: the server rejected `initialize`, and the SDK starts it once more
    /// with MCP 2026-07-28.
    Failed {
        auth_required: bool,
        error: Option<String>,
        stderr: Option<String>,
        restarts: bool,
    },
    /// It closed after it was ready: `dropped` when it closed by itself (a stdio server that
    /// exited), not when the client closed it.
    Closed {
        dropped: bool,
        auth_required: bool,
        stderr: Option<String>,
    },
}

pub fn error_name(error: &str) -> Option<&str> {
    error.split(':').next().map(|name| name.trim())
}

/// Whether a request failed because the server wants an OAuth sign-in, as the SDK's
/// `McpServerConnection.needsSignIn()` decides: the auth provider gave up
/// (`McpOAuthAuthorizationRequiredError`), or an OAuth server still answered 401
/// (`McpAuthRequiredError`). A server with an `Authorization` header gets no auth provider,
/// and its 401 is a failure.
pub fn asks_for_sign_in(error: &str, uses_oauth: bool) -> bool {
    let name = error_name(error);
    name == Some("McpOAuthAuthorizationRequiredError")
        || (uses_oauth && name == Some("McpAuthRequiredError"))
}

/// The message id a message carries, as a string, so ids compare as JSON values do.
fn message_id(message: &ConfigValue) -> Option<String> {
    let id = message.get("id")?;
    if *id == ConfigValue::Null {
        return Some("null".to_string());
    }
    Some(crate::lib::mcp_config_key::json_primitive(id))
}

fn message_method(message: &ConfigValue) -> Option<&str> {
    message.get("method").and_then(|method| method.as_str())
}

fn is_message(value: &ConfigValue) -> bool {
    value.as_object().is_some()
}

/// `watchConnection()` as a state machine: report when a connection is ready, meaning the
/// extension has registered its tools, or when its transport closed first.
///
/// The client sends `initialize`, then `notifications/initialized`; on MCP 2026-07-28 (pi 1.8),
/// which has no handshake, the answer to `server/discover` takes their place. Then it lists
/// tools when the server's capabilities offer them, a page at a time; the extension registers
/// the tools in the same microtask chain that settles the last list. So once every list
/// request is answered and a macrotask passed without another one, the tools are registered:
/// `poll_ready()` is that macrotask, which the caller runs on a timer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ConnectionWatch {
    finished: Option<&'static str>,
    initialized: bool,
    expects_lists: Option<bool>,
    lists_sent: usize,
    pending: Vec<String>,
    discover_ids: Vec<String>,
    /// A macrotask has passed since something was answered.
    checked: bool,
}

impl ConnectionWatch {
    pub fn new() -> Self {
        Self::default()
    }

    /// The outcome once decided: `"ready"` or `"closed"`.
    pub fn outcome(&self) -> Option<&'static str> {
        self.finished
    }

    fn finish(&mut self, outcome: &'static str) -> Option<&'static str> {
        if self.finished.is_some() {
            return None;
        }
        self.finished = Some(outcome);
        Some(outcome)
    }

    /// The request the client sent; `check` is the `setImmediate()` its answer schedules.
    pub fn on_send(&mut self, message: &ConfigValue) -> Option<&'static str> {
        if !is_message(message) {
            return None;
        }
        let Some(method) = message_method(message) else {
            return None;
        };
        match message_id(message) {
            Some(id) if LIST_METHODS.contains(&method) => {
                self.pending.push(id);
                self.lists_sent += 1;
                None
            }
            Some(id) if method == "server/discover" => {
                self.discover_ids.push(id);
                None
            }
            None if method == "notifications/initialized" => {
                self.initialized = true;
                self.check()
            }
            _ => None,
        }
    }

    /// The macrotask `check()` schedules: ready once nothing is outstanding.
    pub fn poll_ready(&mut self) -> Option<&'static str> {
        if self.finished.is_some()
            || !self.initialized
            || self.expects_lists.is_none()
            || !self.pending.is_empty()
        {
            return None;
        }
        if self.expects_lists == Some(true) && self.lists_sent == 0 {
            return None;
        }
        self.finish("ready")
    }

    fn check(&mut self) -> Option<&'static str> {
        self.checked = true;
        None
    }

    /// An answer from the server: a result, or an error.
    pub fn on_message(&mut self, message: &ConfigValue) -> Option<&'static str> {
        if !is_message(message) || message_method(message).is_some() {
            return None;
        }
        let Some(id) = message_id(message) else {
            return None;
        };
        let result = message
            .get("result")
            .filter(|result| result.as_object().is_some());
        if let Some(position) = self
            .discover_ids
            .iter()
            .position(|discover| *discover == id)
        {
            self.discover_ids.remove(position);
            if result.is_some() {
                self.initialized = true;
            }
        }
        if self.expects_lists.is_none() {
            if let Some(capabilities) = result.and_then(|result| result.get("capabilities")) {
                if capabilities.as_object().is_some() {
                    // As the SDK decides: tools when the capability is set.
                    let tools = capabilities.get("tools").is_some_and(|tools| {
                        *tools != ConfigValue::Bool(false)
                            && *tools != ConfigValue::Undefined
                            && *tools != ConfigValue::Null
                    });
                    self.expects_lists = Some(tools);
                    self.check();
                    return None;
                }
            }
        }
        if let Some(position) = self.pending.iter().position(|pending| *pending == id) {
            self.pending.remove(position);
            self.check();
        }
        None
    }

    pub fn on_close(&mut self) -> Option<&'static str> {
        self.finish("closed")
    }
}

/// `watchTransport()` as a state machine: follow one transport for its whole life — ready or
/// failed, as `watchConnection()` decides, then whether it closes afterwards.
///
/// What it notes along the way: the first error `start` or a request's send rejected with, or
/// the server's error answer to `initialize` or to `server/discover`; whether one of those
/// asked for a sign-in; whether anything called `close()`; and a stdio server's stderr, read
/// when it closes. `may_restart` is set for a stdio server without `protocol`: a server that
/// answers `initialize` with an error and then fails `server/discover` is started once more
/// with 2026-07-28, so its failure `restarts`.
#[derive(Clone, Debug)]
pub struct TransportWatch {
    uses_oauth: bool,
    may_restart: bool,
    ready: bool,
    auth_required: bool,
    failure: Option<String>,
    close_called: bool,
    initialize_id: Option<String>,
    initialize_rejected: bool,
    discover_id: Option<String>,
    /// `None` until `server/discover` is answered, then whether the answer was a result.
    discovered: Option<bool>,
    /// Writing `server/discover` failed: the server was gone (EPIPE), so the connection was
    /// lost.
    discover_lost: bool,
    connection: ConnectionWatch,
}

impl TransportWatch {
    pub fn new(uses_oauth: bool, may_restart: bool) -> Self {
        Self {
            uses_oauth,
            may_restart,
            ready: false,
            auth_required: false,
            failure: None,
            close_called: false,
            initialize_id: None,
            initialize_rejected: false,
            discover_id: None,
            discovered: None,
            discover_lost: false,
            connection: ConnectionWatch::new(),
        }
    }

    pub fn connection(&mut self) -> &mut ConnectionWatch {
        &mut self.connection
    }

    fn restarts(&self) -> bool {
        self.may_restart
            && self.initialize_rejected
            && self.discovered != Some(true)
            && !(self.close_called
                && self.discover_id.is_some()
                && self.discovered.is_none()
                && !self.discover_lost)
    }

    fn note(&mut self, error: &str) {
        if asks_for_sign_in(error, self.uses_oauth) {
            self.auth_required = true;
        } else if self.failure.is_none() && error_name(error) != Some("McpConnectionClosedError") {
            self.failure = Some(error.to_string());
        }
    }

    /// The request the client sent through this transport.
    pub fn on_send(&mut self, message: &ConfigValue) {
        self.connection.on_send(message);
        if !is_message(message) {
            return;
        }
        let Some(id) = message_id(message) else {
            return;
        };
        match message_method(message) {
            Some("initialize") => self.initialize_id = Some(id),
            Some("server/discover") if self.discover_id.is_none() => self.discover_id = Some(id),
            _ => {}
        }
    }

    /// A send the transport rejected.
    pub fn on_send_error(&mut self, message: &ConfigValue, error: &str) {
        if is_message(message) {
            if let Some(id) = message_id(message) {
                if Some(id) == self.discover_id {
                    self.discover_lost = true;
                }
            }
        }
        self.note(error);
    }

    /// A `start()` the transport rejected.
    pub fn on_start_error(&mut self, error: &str) {
        self.note(error);
    }

    /// The transport was closed by the client.
    pub fn on_close_called(&mut self) {
        self.close_called = true;
    }

    /// An answer from the server: a result, or an error.
    pub fn on_response(&mut self, message: &ConfigValue) -> Option<McpTransportEvent> {
        let event = self.connection.on_message(message);
        if !is_message(message) || message_method(message).is_some() {
            return event.map(|outcome| self.event(outcome, None));
        }
        let Some(id) = message_id(message) else {
            return None;
        };
        let handshake =
            Some(&id) == self.initialize_id.as_ref() || Some(&id) == self.discover_id.as_ref();
        if !handshake {
            return event.map(|outcome| self.event(outcome, None));
        }
        // A result on the stateless revision is a rejection too: that revision has no
        // handshake.
        let error_answer = message
            .get("error")
            .filter(|error| **error != ConfigValue::Undefined);
        if Some(&id) == self.initialize_id.as_ref()
            && (error_answer.is_some()
                || message
                    .get("result")
                    .and_then(|result| result.get("protocolVersion"))
                    .and_then(|version| version.as_str())
                    == Some(STATELESS_PROTOCOL_VERSION))
        {
            self.initialize_rejected = true;
        }
        if Some(&id) == self.discover_id.as_ref() {
            self.discovered = Some(error_answer.is_none());
        }
        if self.failure.is_none() {
            if let Some(message_text) = error_answer
                .and_then(|error| error.get("message"))
                .and_then(|message| message.as_str())
            {
                self.failure = Some(message_text.to_string());
            }
        }
        event.map(|outcome| self.event(outcome, None))
    }

    /// The transport closed. `stderr` is a stdio server's tail, when it has one.
    pub fn on_close(&mut self, stderr: Option<&str>) -> Option<McpTransportEvent> {
        let stderr = stderr
            .map(|text| text.trim().to_string())
            .filter(|text| !text.is_empty());
        // A close after it was ready is news; before that, the connection's own failure was.
        if self.ready {
            self.connection.on_close();
            return Some(McpTransportEvent::Closed {
                dropped: !self.close_called,
                auth_required: self.auth_required,
                stderr,
            });
        }
        match self.connection.on_close() {
            Some(outcome) => Some(self.event(outcome, stderr)),
            None => None,
        }
    }

    /// The event a watcher reports for an outcome of `ConnectionWatch`.
    pub fn event(&mut self, outcome: &'static str, stderr: Option<String>) -> McpTransportEvent {
        if outcome == "ready" {
            self.ready = true;
            return McpTransportEvent::Ready;
        }
        let restarts = self.restarts();
        McpTransportEvent::Failed {
            auth_required: self.auth_required,
            error: self.failure.clone(),
            stderr,
            restarts,
        }
    }
}

// ---------------------------------------------------------------------------
// The host's states
// ---------------------------------------------------------------------------

/// `McpHostServerState`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum McpHostServerState {
    Connecting,
    Ready,
    Failed,
    /// The server asked for an OAuth sign-in.
    NeedsAuth,
    /// It was ready, then its transport closed by itself; the extension reconnects at the next
    /// call.
    Disconnected,
    /// Another extension registered the name first (`conflict` names it), or the extension
    /// refused the config.
    NotRegistered,
    /// The project's `.pi/mcp.json` declares it, but the project is not trusted, so it is not
    /// read.
    NotTrusted,
}

impl McpHostServerState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Connecting => "connecting",
            Self::Ready => "ready",
            Self::Failed => "failed",
            Self::NeedsAuth => "needs-auth",
            Self::Disconnected => "disconnected",
            Self::NotRegistered => "not-registered",
            Self::NotTrusted => "not-trusted",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpHostServerStatus {
    pub name: String,
    pub scope: McpScope,
    pub state: McpHostServerState,
    pub error: Option<String>,
    /// A stdio server's stderr tail, masked, when it failed or dropped.
    pub stderr: Option<String>,
    /// `not-registered`: the extension that registered a server of this name first.
    pub conflict: Option<String>,
}

/// `AttemptState`: what one registration of a server is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttemptState {
    Connecting,
    Ready,
    Failed,
    NeedsAuth,
    Disconnected,
}

/// `SESSION_STATES`: the status store's name for each attempt state.
pub fn session_state(state: AttemptState) -> &'static str {
    match state {
        AttemptState::Connecting => "connecting",
        AttemptState::Ready => "connected",
        AttemptState::Failed => "failed",
        AttemptState::NeedsAuth => "needs-auth",
        AttemptState::Disconnected => "disconnected",
    }
}

/// For a transport that closed before the server was ready, when nothing said why.
pub const NOT_READY_MESSAGE: &str = "The connection closed before the server was ready";

/// `ConnectAttempt`: one registration of a server, and every transport the extension opens for
/// it until the host lets it go.
#[derive(Clone, Debug, PartialEq)]
pub struct ConnectAttempt {
    pub config_key: String,
    pub scope: McpScope,
    /// Set once the extension created the server's transport, or the attempt ended.
    pub started: bool,
    /// Set at its first outcome other than connecting, which is what a prompt waits for.
    pub settled: bool,
    /// A prompt already waited for this attempt until the deadline; later prompts do not.
    pub waited: bool,
    /// Some of the server's tools are declared to the model (`direct` exposure, of the server
    /// or a `toolExposure` entry), so a prompt waits for it.
    pub declares_tools: bool,
    /// Tools the model had loaded from this server when the idle timer released its previous
    /// registration of the same config, activated again once it is ready.
    pub restore_tools: Option<Vec<String>>,
    /// The host let it go: whatever its transports do afterwards is the extension closing
    /// them, not news.
    pub released: bool,
    /// A test of this very entry connected while this registration read `failed`: the next
    /// sync registers it again, though its entry is unchanged.
    pub retry: bool,
    pub state: AttemptState,
    pub error: Option<String>,
    pub stderr: Option<String>,
    /// The transport the extension opened last; an older one that closes late no longer says
    /// how the server is.
    pub current: Option<String>,
    /// The failure of a transport whose server rejected `initialize`, while the SDK starts the
    /// server once more: what the attempt reads if that fails too.
    pub rejection: Option<(String, Option<String>)>,
    pub started_listeners: usize,
    pub settled_listeners: usize,
}

impl ConnectAttempt {
    pub fn new(config_key: &str, scope: McpScope, config: &ConfigValue) -> Self {
        let exposure = config
            .get("exposure")
            .and_then(|exposure| exposure.as_str())
            .unwrap_or("codemode");
        let declares_tools = exposure == "direct"
            || config
                .get("toolExposure")
                .filter(|tool_exposure| tool_exposure.as_object().is_some())
                .is_some_and(|tool_exposure| {
                    tool_exposure
                        .entries()
                        .iter()
                        .any(|(_, value)| value.as_str() == Some("direct"))
                });
        Self {
            config_key: config_key.to_string(),
            scope,
            started: false,
            settled: false,
            waited: false,
            declares_tools,
            restore_tools: None,
            released: false,
            retry: false,
            state: AttemptState::Connecting,
            error: None,
            stderr: None,
            current: None,
            rejection: None,
            started_listeners: 0,
            settled_listeners: 0,
        }
    }

    pub fn mark_started(&mut self) -> bool {
        if self.started {
            return false;
        }
        self.started = true;
        self.started_listeners = 0;
        true
    }

    /// Records an outcome; `true` when it is the first one other than connecting, which is
    /// what a prompt waits for.
    pub fn update(
        &mut self,
        state: AttemptState,
        error: Option<&str>,
        stderr: Option<&str>,
    ) -> bool {
        self.state = state;
        self.error = error.map(|error| error.to_string());
        self.stderr = stderr.map(|stderr| stderr.to_string());
        if state == AttemptState::Connecting || self.settled {
            return false;
        }
        self.settled = true;
        self.mark_started();
        self.settled_listeners = 0;
        true
    }

    pub fn when_started(&self) -> bool {
        self.started
    }

    pub fn when_settled(&self) -> bool {
        self.settled
    }
}

/// `pi.registerMcpServer()`'s words when another extension holds the name (SDK `loader.js`):
/// `/is already registered by extension "(.+)"$/`.
pub fn conflict_extension(message: &str) -> Option<String> {
    let marker = "is already registered by extension \"";
    let position = message.find(marker)?;
    let rest = &message[position + marker.len()..];
    let end = rest.rfind('"')?;
    let name = &rest[..end];
    if name.is_empty() {
        return None;
    }
    Some(name.to_string())
}

pub fn session_id_of(get_session_id: Option<&dyn Fn() -> Option<String>>) -> String {
    get_session_id
        .and_then(|get_session_id| get_session_id())
        .unwrap_or_default()
}

/// What an untrusted project's file system said.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UntrustedFile {
    pub real_path: String,
    /// `fstatSync(fd).isFile()`.
    pub is_file: bool,
    pub size: u64,
}

/// The entries an untrusted project's `.pi/mcp.json` declares, so the host can report why they
/// do not connect: each name with its raw value, which is only hashed into the key its status
/// is recorded under, never validated, resolved, or run. The file is repository-controlled and
/// read before anyone trusted it, so only a regular file of at most 1 MiB that resolves inside
/// the project is parsed, and the read stops one byte past the size it reported.
pub fn untrusted_project_server_entries(
    cwd: &str,
    open: &dyn Fn(&str) -> Result<UntrustedFile, ()>,
    read: &dyn Fn(&UntrustedFile) -> Result<Vec<u8>, ()>,
    is_path_within_roots: &dyn Fn(&str, &[String]) -> bool,
    parse: &dyn Fn(&str) -> Result<ConfigValue, String>,
) -> Vec<(String, ConfigValue)> {
    let path = format!("{}/.pi/mcp.json", cwd.trim_end_matches('/'));
    if has_parent_directory_segment(&path) {
        return Vec::new();
    }
    let Ok(file) = open(&path) else {
        return Vec::new();
    };
    if !is_path_within_roots(&file.real_path, &[cwd.to_string()]) {
        return Vec::new();
    }
    if !file.is_file || file.size > PROJECT_CONFIG_MAX_BYTES {
        return Vec::new();
    }
    let Ok(bytes) = read(&file) else {
        return Vec::new();
    };
    // One byte past the size it reported: a file still growing is not parsed.
    if bytes.len() as u64 > file.size {
        return Vec::new();
    }
    // A leading byte-order mark is dropped, as the SDK's `loadMcpConfig()` drops it.
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let text = text.trim_start_matches('\u{feff}');
    let Ok(parsed) = parse(text) else {
        return Vec::new();
    };
    if parsed.as_object().is_none() {
        return Vec::new();
    }
    match parsed.get("mcpServers") {
        Some(servers) if servers.as_object().is_some() => servers.entries(),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cv(value: &str) -> ConfigValue {
        ConfigValue::String(value.to_string())
    }

    fn message(entries: Vec<(&str, ConfigValue)>) -> ConfigValue {
        ConfigValue::object(entries)
    }

    #[test]
    fn the_idle_setting_falls_back_to_ten_minutes() {
        assert_eq!(resolve_mcp_idle_ms(None), 600_000);
        assert_eq!(resolve_mcp_idle_ms(Some("")), 600_000);
        assert_eq!(resolve_mcp_idle_ms(Some("  ")), 600_000);
        assert_eq!(
            resolve_mcp_idle_ms(Some("0")),
            0,
            "0 keeps them until the session closes"
        );
        assert_eq!(resolve_mcp_idle_ms(Some("1500")), 1500);
        assert_eq!(resolve_mcp_idle_ms(Some("-1")), 600_000);
        assert_eq!(resolve_mcp_idle_ms(Some("nope")), 600_000);
        assert_eq!(resolve_mcp_idle_ms(Some("Infinity")), 600_000);
        assert_eq!(resolve_mcp_idle_ms(Some("2147483648")), 600_000);
        assert_eq!(resolve_mcp_idle_ms(Some("2147483647")), 2_147_483_647);
        assert_eq!(MCP_HOST_EXTENSION_NAME, "pi-web-mcp-host");
        assert_eq!(PROMPT_WAIT_MS, 10_000);
        assert_eq!(REPLACE_WAIT_MS, 5_000);
        assert_eq!(MCP_UNTRUSTED_REPORT_MAX, 100);
        assert_eq!(STATELESS_PROTOCOL_VERSION, "2026-07-28");
        assert_eq!(LIST_METHODS, ["tools/list"]);
        assert_eq!(
            NOT_READY_MESSAGE,
            "The connection closed before the server was ready"
        );
    }

    #[test]
    fn without_a_codemode_sandbox_tools_are_deferred() {
        let config = ConfigValue::object(vec![(
            "toolExposure",
            ConfigValue::object(vec![("one", cv("codemode")), ("two", cv("direct"))]),
        )]);
        let reachable = with_reachable_exposure(&config, false);
        assert_eq!(
            reachable.get("exposure").and_then(|value| value.as_str()),
            Some("deferred"),
            "an absent exposure is codemode, which becomes deferred"
        );
        let tool_exposure = reachable.get("toolExposure").unwrap();
        assert_eq!(
            tool_exposure.get("one").and_then(|value| value.as_str()),
            Some("deferred")
        );
        assert_eq!(
            tool_exposure.get("two").and_then(|value| value.as_str()),
            Some("direct")
        );
        let unchanged = ConfigValue::object(vec![("exposure", cv("direct"))]);
        assert_eq!(with_reachable_exposure(&unchanged, true), unchanged);
        assert_eq!(
            with_reachable_exposure(&unchanged, false)
                .get("exposure")
                .and_then(|value| value.as_str()),
            Some("direct")
        );
    }

    #[test]
    fn a_sign_in_is_told_by_name() {
        assert!(asks_for_sign_in(
            "McpOAuthAuthorizationRequiredError",
            false
        ));
        assert!(asks_for_sign_in("McpAuthRequiredError", true));
        assert!(
            !asks_for_sign_in("McpAuthRequiredError", false),
            "no auth provider, a failure"
        );
        assert!(!asks_for_sign_in("McpConnectionClosedError", true));
        assert_eq!(
            error_name("McpAuthRequiredError: 401"),
            Some("McpAuthRequiredError")
        );
    }

    #[test]
    fn a_connection_is_ready_once_every_list_is_answered() {
        let mut watch = ConnectionWatch::new();
        assert_eq!(
            watch.on_send(&message(vec![
                ("id", ConfigValue::Number(1.0)),
                ("method", cv("initialize"))
            ])),
            None
        );
        assert_eq!(
            watch.on_send(&message(vec![(
                "method",
                cv("notifications/initialized")
            )])),
            None
        );
        assert_eq!(watch.poll_ready(), None, "no capabilities yet");

        let initialized = message(vec![
            ("id", ConfigValue::Number(1.0)),
            (
                "result",
                ConfigValue::object(vec![(
                    "capabilities",
                    ConfigValue::object(vec![("tools", ConfigValue::Object(vec![]))]),
                )]),
            ),
        ]);
        assert_eq!(watch.on_message(&initialized), None);
        assert_eq!(
            watch.on_send(&message(vec![
                ("id", ConfigValue::Number(2.0)),
                ("method", cv("tools/list"))
            ])),
            None
        );
        assert_eq!(watch.poll_ready(), None, "a list is still outstanding");
        assert_eq!(
            watch.on_message(&message(vec![
                ("id", ConfigValue::Number(2.0)),
                ("result", ConfigValue::Object(vec![]))
            ])),
            None
        );
        assert_eq!(watch.poll_ready(), Some("ready"));
        assert_eq!(watch.outcome(), Some("ready"));
        assert_eq!(watch.poll_ready(), None, "an outcome is reported once");
    }

    #[test]
    fn a_server_without_tools_is_ready_without_a_list() {
        let mut watch = ConnectionWatch::new();
        watch.on_send(&message(vec![
            ("id", ConfigValue::Number(1.0)),
            ("method", cv("initialize")),
        ]));
        watch.on_send(&message(vec![(
            "method",
            cv("notifications/initialized"),
        )]));
        watch.on_message(&message(vec![
            ("id", ConfigValue::Number(0.0)),
            (
                "result",
                ConfigValue::object(vec![(
                    "capabilities",
                    ConfigValue::object(vec![("tools", ConfigValue::Bool(false))]),
                )]),
            ),
        ]));
        assert_eq!(watch.poll_ready(), Some("ready"));
    }

    #[test]
    fn the_stateless_discover_answer_counts_as_initialized() {
        let mut watch = ConnectionWatch::new();
        watch.on_send(&message(vec![
            ("id", ConfigValue::Number(7.0)),
            ("method", cv("server/discover")),
        ]));
        watch.on_message(&message(vec![
            ("id", ConfigValue::Number(7.0)),
            (
                "result",
                ConfigValue::object(vec![(
                    "capabilities",
                    ConfigValue::object(vec![("tools", ConfigValue::Object(vec![]))]),
                )]),
            ),
        ]));
        assert_eq!(
            watch.poll_ready(),
            None,
            "the stateless revision lists tools before it is ready"
        );
        watch.on_send(&message(vec![
            ("id", ConfigValue::Number(8.0)),
            ("method", cv("tools/list")),
        ]));
        watch.on_message(&message(vec![
            ("id", ConfigValue::Number(8.0)),
            ("result", ConfigValue::object(vec![("tools", ConfigValue::Array(vec![]))])),
        ]));
        assert_eq!(watch.poll_ready(), Some("ready"));
    }

    #[test]
    fn a_close_before_ready_is_a_failure() {
        let mut watch = ConnectionWatch::new();
        assert_eq!(watch.on_close(), Some("closed"));
        assert_eq!(watch.outcome(), Some("closed"));
        assert_eq!(watch.on_close(), None);
    }

    #[test]
    fn a_transport_reports_its_failure_once() {
        let mut watch = TransportWatch::new(true, false);
        watch.on_start_error("McpConnectionClosedError: gone");
        watch.on_close(None);
        assert_eq!(
            watch.on_close(None),
            None,
            "a failure is reported by the connection's close"
        );
    }

    #[test]
    fn a_transport_reports_ready_then_a_drop() {
        let mut watch = TransportWatch::new(false, false);
        watch.on_send(&message(vec![
            ("id", ConfigValue::Number(1.0)),
            ("method", cv("initialize")),
        ]));
        watch.on_send(&message(vec![(
            "method",
            cv("notifications/initialized"),
        )]));
        let event = watch.on_response(&message(vec![
            ("id", ConfigValue::Number(1.0)),
            (
                "result",
                ConfigValue::object(vec![(
                    "capabilities",
                    ConfigValue::object(vec![("tools", ConfigValue::Bool(false))]),
                )]),
            ),
        ]));
        assert_eq!(event, None, "the macrotask reports readiness");
        assert_eq!(watch.connection().poll_ready(), Some("ready"));
        assert_eq!(watch.event("ready", None), McpTransportEvent::Ready);
        assert_eq!(
            watch.on_close(Some("  boom  ")),
            Some(McpTransportEvent::Closed {
                dropped: true,
                auth_required: false,
                stderr: Some("boom".to_string())
            })
        );
        let mut watch = TransportWatch::new(false, false);
        watch.event("ready", None);
        watch.on_close_called();
        assert_eq!(
            watch.on_close(None),
            Some(McpTransportEvent::Closed {
                dropped: false,
                auth_required: false,
                stderr: None
            })
        );
    }

    #[test]
    fn a_rejected_initialize_asks_the_sdk_to_restart() {
        let mut watch = TransportWatch::new(false, true);
        watch.on_send(&message(vec![
            ("id", ConfigValue::Number(1.0)),
            ("method", cv("initialize")),
        ]));
        watch.on_response(&message(vec![
            ("id", ConfigValue::Number(1.0)),
            (
                "error",
                ConfigValue::object(vec![("message", cv("unsupported"))]),
            ),
        ]));
        watch.on_send(&message(vec![
            ("id", ConfigValue::Number(2.0)),
            ("method", cv("server/discover")),
        ]));
        watch.on_response(&message(vec![
            ("id", ConfigValue::Number(2.0)),
            (
                "error",
                ConfigValue::object(vec![("message", cv("no discover"))]),
            ),
        ]));
        assert_eq!(watch.connection().on_close(), Some("closed"));
        assert_eq!(
            watch.event("closed", None),
            McpTransportEvent::Failed {
                auth_required: false,
                error: Some("unsupported".to_string()),
                stderr: None,
                restarts: true
            }
        );
    }

    #[test]
    fn a_stateless_answer_to_initialize_is_a_rejection() {
        let mut watch = TransportWatch::new(false, true);
        watch.on_send(&message(vec![
            ("id", ConfigValue::Number(1.0)),
            ("method", cv("initialize")),
        ]));
        watch.on_response(&message(vec![
            ("id", ConfigValue::Number(1.0)),
            (
                "result",
                ConfigValue::object(vec![("protocolVersion", cv(STATELESS_PROTOCOL_VERSION))]),
            ),
        ]));
        watch.connection.on_close();
        assert_eq!(
            watch.event("closed", None),
            McpTransportEvent::Failed {
                auth_required: false,
                error: None,
                stderr: None,
                restarts: true
            }
        );
    }

    #[test]
    fn the_attempt_settles_at_its_first_outcome() {
        let config = ConfigValue::object(vec![("exposure", cv("direct"))]);
        let mut attempt = ConnectAttempt::new("key", McpScope::Global, &config);
        assert!(attempt.declares_tools);
        assert_eq!(attempt.state, AttemptState::Connecting);
        assert!(!attempt.update(AttemptState::Connecting, None, None));
        assert!(!attempt.settled);
        assert!(attempt.update(AttemptState::Failed, Some("boom"), Some("stderr")));
        assert!(attempt.settled);
        assert!(attempt.started, "settling marks it started");
        assert_eq!(attempt.error.as_deref(), Some("boom"));
        assert!(
            !attempt.update(AttemptState::Ready, None, None),
            "only the first outcome settles"
        );
        assert_eq!(attempt.state, AttemptState::Ready);
        assert_eq!(attempt.error, None, "each update records its own details");
    }

    #[test]
    fn a_tool_exposure_entry_of_direct_waits_too() {
        let config = ConfigValue::object(vec![(
            "toolExposure",
            ConfigValue::object(vec![("one", cv("direct")), ("two", cv("codemode"))]),
        )]);
        assert!(ConnectAttempt::new("key", McpScope::Project, &config).declares_tools);
        let config = ConfigValue::object(vec![("exposure", cv("deferred"))]);
        assert!(!ConnectAttempt::new("key", McpScope::Global, &config).declares_tools);
    }

    #[test]
    fn the_attempt_states_are_the_stores_names() {
        assert_eq!(session_state(AttemptState::Connecting), "connecting");
        assert_eq!(session_state(AttemptState::Ready), "connected");
        assert_eq!(session_state(AttemptState::Failed), "failed");
        assert_eq!(session_state(AttemptState::NeedsAuth), "needs-auth");
        assert_eq!(session_state(AttemptState::Disconnected), "disconnected");
        assert_eq!(McpHostServerState::NotRegistered.as_str(), "not-registered");
        assert_eq!(McpHostServerState::NotTrusted.as_str(), "not-trusted");
        assert_eq!(McpHostServerState::Ready.as_str(), "ready");
        assert_eq!(McpHostServerState::NeedsAuth.as_str(), "needs-auth");
    }

    #[test]
    fn a_conflict_names_the_extension_that_won() {
        assert_eq!(
            conflict_extension("MCP server \"docs\" is already registered by extension \"other\""),
            Some("other".to_string())
        );
        assert_eq!(
            conflict_extension("MCP server \"docs\" is already registered by extension \"\""),
            None
        );
        assert_eq!(conflict_extension("something else"), None);
    }

    #[test]
    fn a_session_id_is_empty_when_it_cannot_be_read() {
        assert_eq!(session_id_of(None), "");
        assert_eq!(session_id_of(Some(&|| Some("abc".to_string()))), "abc");
    }

    #[test]
    fn an_untrusted_project_reports_only_what_its_file_declares() {
        let open = |path: &str| {
            Ok(UntrustedFile {
                real_path: path.to_string(),
                is_file: true,
                size: 17,
            })
        };
        let read = |_: &UntrustedFile| Ok(b"{\"mcpServers\":{}}".to_vec());
        let within =
            |path: &str, roots: &[String]| roots.iter().any(|root| path.starts_with(root.as_str()));
        let parse = |_: &str| {
            Ok(ConfigValue::object(vec![(
                "mcpServers",
                ConfigValue::object(vec![(
                    "docs",
                    ConfigValue::object(vec![("command", cv("npx"))]),
                )]),
            )]))
        };
        let entries = untrusted_project_server_entries("/repo", &open, &read, &within, &parse);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].0, "docs");

        let outside = |_: &str, _: &[String]| false;
        assert!(
            untrusted_project_server_entries("/repo", &open, &read, &outside, &parse).is_empty()
        );
        let too_large = |_: &str| {
            Ok(UntrustedFile {
                real_path: "/repo/.pi/mcp.json".to_string(),
                is_file: true,
                size: PROJECT_CONFIG_MAX_BYTES + 1,
            })
        };
        assert!(
            untrusted_project_server_entries("/repo", &too_large, &read, &within, &parse)
                .is_empty()
        );
        let not_json = |_: &str| Err("Unexpected token".to_string());
        assert!(
            untrusted_project_server_entries("/repo", &open, &read, &within, &not_json).is_empty()
        );
        let growing = |_: &UntrustedFile| Ok(b"{\"mcpServers\":{}}x".to_vec());
        assert!(
            untrusted_project_server_entries("/repo", &open, &growing, &within, &parse).is_empty()
        );
    }
}


#[cfg(test)]
mod mcp_host_depth_tests {
    use super::*;

    fn cv(value: &str) -> ConfigValue {
        ConfigValue::String(value.to_string())
    }

    fn message(entries: Vec<(&str, ConfigValue)>) -> ConfigValue {
        ConfigValue::object(
            entries
                .into_iter()
                .map(|(key, value)| (key.to_string(), value))
                .collect(),
        )
    }

    #[test]
    fn an_idle_timeout_is_parsed_but_out_of_range_values_fall_back() {
        assert_eq!(resolve_mcp_idle_ms(None), DEFAULT_MCP_IDLE_MS);
        assert_eq!(resolve_mcp_idle_ms(Some("   ")), DEFAULT_MCP_IDLE_MS);
        assert_eq!(resolve_mcp_idle_ms(Some("0")), 0);
        assert_eq!(resolve_mcp_idle_ms(Some("1500")), 1500);
        assert_eq!(resolve_mcp_idle_ms(Some("-1")), DEFAULT_MCP_IDLE_MS);
        assert_eq!(resolve_mcp_idle_ms(Some("not-a-number")), DEFAULT_MCP_IDLE_MS);
    }

    #[test]
    fn a_codemode_exposure_falls_back_to_deferred_when_sandbox_is_missing() {
        let config = ConfigValue::object(vec![
            ("exposure".to_string(), cv("codemode")),
            (
                "toolExposure".to_string(),
                ConfigValue::object(vec![("mcp__a__b".to_string(), cv("codemode"))]),
            ),
        ]);
        let config = with_reachable_exposure(&config, false);
        assert_eq!(config.get("exposure"), Some(&cv("deferred")));
        assert_eq!(
            config.get("toolExposure").unwrap().get("mcp__a__b"),
            Some(&cv("deferred"))
        );
        assert_eq!(with_reachable_exposure(&config, true), config);
    }

    #[test]
    fn oauth_signin_errors_are_recognized_only_when_oauth_is_in_use() {
        assert!(asks_for_sign_in("McpOAuthAuthorizationRequiredError: login", true));
        assert!(asks_for_sign_in("McpOAuthAuthorizationRequiredError: login", false));
        assert!(asks_for_sign_in("McpAuthRequiredError: 401", true));
        assert!(!asks_for_sign_in("McpAuthRequiredError: 401", false));
        assert!(!asks_for_sign_in("OtherError: nope", true));
        assert_eq!(
            error_name("McpConnectionClosedError: gone"),
            Some("McpConnectionClosedError")
        );
    }

    #[test]
    fn a_registration_conflict_extracts_the_extension_name() {
        assert_eq!(
            conflict_extension("server \"docs\" is already registered by extension \"other\""),
            Some("other".to_string())
        );
        assert_eq!(conflict_extension("no conflict"), None);
        assert_eq!(
            conflict_extension("is already registered by extension \"\""),
            None
        );
    }

    #[test]
    fn a_connection_watch_needs_initialization_and_a_tools_list() {
        let mut watch = ConnectionWatch::new();
        watch.on_send(&message(vec![
            ("id", ConfigValue::Number(1.0)),
            ("method", cv("tools/list")),
        ]));
        watch.on_send(&message(vec![
            ("method", cv("notifications/initialized")),
        ]));
        watch.on_message(&message(vec![
            ("id", ConfigValue::Number(1.0)),
            (
                "result",
                ConfigValue::object(vec![(
                    "capabilities".to_string(),
                    ConfigValue::object(vec![("tools".to_string(), ConfigValue::object(Vec::<(String, ConfigValue)>::new()))]),
                )]),
            ),
        ]));
        watch.on_message(&message(vec![("id", ConfigValue::Number(1.0)), ("result", ConfigValue::object(vec![("tools".to_string(), ConfigValue::Array(Vec::new()))]))]));
        assert_eq!(watch.poll_ready(), Some("ready"));
        assert_eq!(watch.on_close(), None);
    }

    #[test]
    fn an_untrusted_project_file_is_ignored_when_not_regular_or_too_large() {
        let cwd = "/repo";
        let open = |_path: &str| {
            Ok(UntrustedFile {
                real_path: "/repo/.pi/mcp.json".to_string(),
                is_file: false,
                size: 1,
            })
        };
        let entries = untrusted_project_server_entries(
            cwd,
            &open,
            &|_| Ok(b"{}".to_vec()),
            &|_path, _roots| true,
            &|_| Ok(ConfigValue::object(Vec::<(String, ConfigValue)>::new())),
        );
        assert!(entries.is_empty());
    }
}
