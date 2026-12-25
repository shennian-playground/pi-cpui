//! Translated from pi-web `lib/mcp-test.ts`: Settings › MCP's Test (ADR 0006) connects one
//! `mcp.json` entry once, outside any session, lists what it offers, and closes it again. It
//! connects the way a session does — the SDK's `McpServerConnection`, Pi Web's transport factory
//! (scrubbed environment, PI_WEB_PASSWORD refused), the default OAuth store in `mcp-auth.json` — so
//! what it finds is what a session would find. The route decides whether an entry may be tested at
//! all and reads it from the file; nothing here takes a config from the browser.
//!
//! Bounding it is the point of most of this file:
//! - Every request (`initialize`, `tools/list`, …) gets min(the entry's `timeout`, 15 s) instead of
//!   the SDK's 60 s default.
//! - The whole test has a deadline (20 s). At the deadline, or once every caller gave up, the
//!   transports are closed directly: that fails the pending handshake at once, while
//!   `connection.close()` alone only sets a flag and leaves a stdio child running until its request
//!   times out.
//! - Closing is awaited only for `MCP_TEST_CLOSE_WAIT_MS`. A stdio close waits for the child's
//!   `close` event, which a grandchild outside its process group can hold off for ever, and
//!   `connection.close()` waits for an OAuth refresh. They go on in the background; the answer never
//!   waits on them.
//! - A `!command` value runs synchronously (`execSync`, up to 10 s) and blocks the event loop, timers
//!   included, so no deadline can interrupt one. Tests of entries holding one run one at a time (a
//!   globalThis queue), so a burst of presses cannot stack those blocks.
//! - Presses on the same entry while its test runs join that test; one every caller gave up on is let
//!   go at once, so the next press starts afresh.
//!
//! TODO(untranslated): `openTestConnection()` / `observeTestConnection()` / `closeTestConnection()` /
//! `connectForTest()` / `testMcpServer()` — they need the SDK's `McpServerConnection`, its transports
//! and the event loop (`Promise.race`, `setTimeout().unref()`, `AbortController`), none of which this
//! crate has. What they decide is translated: `entry_timeout()`, `connection_state()`, `not_run()`,
//! `flight_key()`, `FlightCallers` and `CommandQueue`.
//! TODO(untranslated): `globalThis` registries (`Symbol.for("pi-web:mcp-test-flights")`, `…-command-queue`)
//! are process state here; the integration keeps them.

use crate::lib::mcp_config_values::{resolved_config_values, ConfigValue};
use crate::lib::mcp_import_core::{is_command_config_value, parse_url, url_to_string};
use crate::lib::mcp_import_links::ParseJsonc;
use crate::lib::mcp_secrets::{
    arg_secret_parts, command_secret_parts, is_reference_only, mask_args, mask_command, mask_url,
    url_secret_parts, MaskedValue, SECRET_MASK,
};
use crate::lib::mcp_sign_out::{mcp_oauth_url, mcp_sign_in_key, McpSignOutCounts, SignOutGuard};
use crate::lib::text_cut::{shorten_text, slice_text};

pub const MODULE: &str = "lib/mcp-test.ts";

/// Each request's timeout, at most: the SDK's default is 60 s, too long to wait for in a panel.
pub const MCP_TEST_REQUEST_TIMEOUT_MS: u64 = 15_000;
/// The whole test, from connecting to a result; a wait in the queue gets as long again.
pub const MCP_TEST_DEADLINE_MS: u64 = 20_000;
/// How long the answer waits for the server to close before leaving that to the background.
pub const MCP_TEST_CLOSE_WAIT_MS: u64 = 2_000;
/// Tools a result lists; `toolCount` still counts all of them.
pub const MCP_TEST_MAX_TOOLS: usize = 500;

const SDK_DEFAULT_TIMEOUT_SECONDS: u64 = 60;
/// The end of a stdio server's stderr a result keeps.
const STDERR_TAIL_CHARS: usize = 2_000;
/// The start of an error message a result keeps: a JSON-RPC error or an HTTP body may run to
/// megabytes.
const ERROR_MAX_CHARS: usize = 2_000;
/// How much of a message is masked before it is shortened: masking first means a secret the cut
/// would halve is still found whole. The transport keeps at most 64 KiB of stderr; an error message
/// is cut to this first.
const REDACT_WINDOW_CHARS: usize = 64 * 1024;
const TEXT_MAX_CHARS: usize = 300;
/// Literal and resolved values shorter than this are not masked in messages: no secret is this
/// short, and masking `1` or `true` would garble them.
const MASK_MIN_LENGTH: usize = 6;
/// The SDK's words before the text of a `!command` that failed (`resolveConfigValueOrThrow()`).
const SHELL_COMMAND_QUOTE: &str = "from shell command: ";
/// `EXPOSURES`: how a tool may reach the model.
pub const EXPOSURES: [&str; 4] = ["codemode", "deferred", "direct", "hidden"];
/// `AUTHORIZATION_SCHEME` (`/^(?:bearer|basic|token)$/i`): the words that are a scheme, not a secret.
const AUTHORIZATION_SCHEME: [&str; 3] = ["bearer", "basic", "token"];

/// The entry to test, as the route read and validated it from its file.
#[derive(Clone, Debug, PartialEq)]
pub struct McpTestTarget {
    /// `global` or `project`.
    pub scope: &'static str,
    pub name: String,
    /// The configured path of its file; with `scope` and `name` the key of its status.
    pub source_path: String,
    /// `mcpConfigKey()` of the raw entry: the status is shown only while the file holds this entry.
    pub config_key: String,
    /// The entry as the SDK's validator returned it.
    pub config: ConfigValue,
    /// The folder the connection runs in: a stdio server's working directory and the MCP root it is
    /// sent.
    pub cwd: String,
}

/// One listed tool, as `McpTestTool`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpTestTool {
    pub name: String,
    pub description: Option<String>,
    pub read_only: bool,
    /// `codemode`, `deferred`, `direct` or `hidden`.
    pub exposure: String,
}

/// What the server said about itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpTestServerInfo {
    pub name: String,
    pub version: String,
    pub title: Option<String>,
}

/// What connecting found, before the queue and the clock are added: `McpTestRun` without
/// `testedAt` and `queuedMs`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct McpTestRun {
    /// `connected`, `needs-auth` or `failed`.
    pub state: &'static str,
    pub tools: Vec<McpTestTool>,
    pub tool_count: usize,
    pub duration_ms: u64,
    pub timed_out: bool,
    pub queue_timed_out: bool,
    pub cwd: Option<String>,
    pub stderr: Option<String>,
    pub error: Option<String>,
    pub resources: bool,
    pub server_info: Option<McpTestServerInfo>,
}

/// What a transport resolved an entry's values to (a token a `${VAR}` read), as `createTestRedactor()`
/// reads a transport's `options`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TransportOptions {
    pub env: Vec<(String, String)>,
    pub headers: Vec<(String, String)>,
}

/// A tool as the server sent it: pi-mcp checks only `name` and `inputSchema`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TestTool {
    pub name: String,
    pub description: Option<String>,
    pub title: Option<String>,
    pub annotations: ToolAnnotations,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ToolAnnotations {
    pub title: Option<String>,
    pub read_only_hint: bool,
}

/// The start of a message, masked and then shortened.
pub fn head_of(text: &str, redact: &dyn Fn(&str) -> String, max: usize) -> String {
    shorten_text(
        &redact(&slice_text(text, 0, Some(REDACT_WINDOW_CHARS as i64))),
        max as i64,
    )
}

/// The end of a stderr tail, masked and then shortened.
pub fn tail_of(text: &str, redact: &dyn Fn(&str) -> String, max: usize) -> String {
    let start = text.chars().count().saturating_sub(REDACT_WINDOW_CHARS);
    let masked = redact(&slice_text(
        text,
        start as i64,
        Some(text.chars().count() as i64),
    ));
    let length = masked.chars().count();
    slice_text(
        &masked,
        length.saturating_sub(max) as i64,
        Some(length as i64),
    )
}

/// A status's `error`, as a test and a session's MCP host record it: masked, then its start.
pub fn mask_status_error(text: &str, redact: &dyn Fn(&str) -> String) -> String {
    head_of(text, redact, ERROR_MAX_CHARS)
}

/// A status's `stderr`, as a test and a session's MCP host record it: masked, then its end.
pub fn mask_status_stderr(text: &str, redact: &dyn Fn(&str) -> String) -> String {
    tail_of(text, redact, STDERR_TAIL_CHARS)
}

/// Whether connecting resolves a `!command`: in a stdio entry's env, an HTTP entry's headers or
/// `oauth.clientSecret`.
pub fn runs_shell_command(config: &ConfigValue) -> bool {
    resolved_config_values(config)
        .iter()
        .any(|value| is_command_config_value(&value.value))
}

// ---------------------------------------------------------------------------
// Masking what reaches the browser

/// One text to replace: everywhere, or (`word`) only where it is not part of a longer word.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Replacement {
    pub raw: String,
    pub shown: String,
    pub word: bool,
}

/// `createTestRedactor()`: replaces, in a message or a stderr tail, what the masking rule keeps from
/// the browser. A whole secret is replaced wherever it appears; words split from a value
/// (`Bearer <token>`) are replaced only as words, so a short word of a command or a phrase never
/// garbles a longer one (`auth` in `authentication`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TestRedactor {
    /// Longest first, so a value is never left half replaced by a shorter one inside it.
    pub replacements: Vec<Replacement>,
}

fn is_word_character(character: char) -> bool {
    character.is_ascii_alphanumeric() || character == '_'
}

impl TestRedactor {
    /// `createTestRedactor(config, transports, internals, resolvedSecrets)`.
    pub fn new(
        config: &ConfigValue,
        transports: &[TransportOptions],
        resolved_secrets: &[String],
        parse: ParseJsonc<'_>,
    ) -> Self {
        let mut replacements: Vec<Replacement> = Vec::new();
        let add = |raw: &str, shown: &str, word: bool, replacements: &mut Vec<Replacement>| {
            match replacements.iter_mut().find(|existing| existing.raw == raw) {
                // A text found both ways is replaced everywhere.
                Some(existing) => {
                    if existing.word && !word {
                        existing.word = false;
                        existing.shown = shown.to_string();
                    }
                }
                None => replacements.push(Replacement {
                    raw: raw.to_string(),
                    shown: shown.to_string(),
                    word,
                }),
            }
        };
        let secret = |value: &str, replacements: &mut Vec<Replacement>| {
            let trimmed = value.trim();
            if trimmed.chars().count() >= MASK_MIN_LENGTH {
                add(trimmed, SECRET_MASK, false, replacements);
            }
            // `Bearer <token>`: the token alone may be echoed.
            for word in trimmed.split_whitespace() {
                if word != trimmed
                    && word.chars().count() >= MASK_MIN_LENGTH
                    && !AUTHORIZATION_SCHEME.contains(&word.to_ascii_lowercase().as_str())
                {
                    add(word, SECRET_MASK, true, replacements);
                }
            }
        };
        let masked = |raw: &str, shown: &MaskedValue, replacements: &mut Vec<Replacement>| {
            if shown.masked && raw.chars().count() >= MASK_MIN_LENGTH {
                add(raw, &shown.value, false, replacements);
            }
        };
        for resolved in resolved_config_values(config) {
            let value = &resolved.value;
            if is_command_config_value(value) {
                let text: String = value.chars().skip(1).collect();
                if !text.trim().is_empty() {
                    add(
                        &format!("{SHELL_COMMAND_QUOTE}{text}"),
                        &format!("{SHELL_COMMAND_QUOTE}{SECRET_MASK}"),
                        false,
                        &mut replacements,
                    );
                }
                // A `!command`'s stderr is discarded by the SDK, so its text can only appear where
                // the SDK quotes it; elsewhere it is replaced as a word from 6 characters.
                if text.trim().chars().count() >= MASK_MIN_LENGTH {
                    add(text.trim(), SECRET_MASK, true, &mut replacements);
                }
            } else if !is_reference_only(value) {
                secret(value, &mut replacements);
            }
        }
        if let Some(url) = config.get("url").and_then(|url| url.as_str()) {
            for options in transports {
                for (_, value) in &options.headers {
                    secret(value, &mut replacements);
                }
            }
            masked(url, &mask_url(url), &mut replacements);
            // `new URL()` adds the `/` of an empty path and lowercases the host, and messages quote
            // it that way.
            if let Some(parsed) = parse_url(url) {
                let href = url_to_string(&parsed);
                if href != url {
                    masked(&href, &mask_url(&href), &mut replacements);
                }
            }
            for part in url_secret_parts(url) {
                secret(&part, &mut replacements);
            }
        } else {
            // Only the entry's own names: the rest of a stdio server's environment is the host's,
            // sanitized.
            for options in transports {
                if let Some(ConfigValue::Object(env)) = config.get("env") {
                    for (name, _) in env {
                        if let Some((_, value)) =
                            options.env.iter().find(|(known, _)| known == name)
                        {
                            secret(value, &mut replacements);
                        }
                    }
                }
            }
            let command = config
                .get("command")
                .and_then(|command| command.as_str())
                .unwrap_or("");
            masked(command, &mask_command(command, parse), &mut replacements);
            for part in command_secret_parts(command, parse) {
                secret(&part, &mut replacements);
            }
            let args: Vec<String> = match config.get("args") {
                Some(ConfigValue::Array(items)) => items
                    .iter()
                    .map(|item| item.as_str().unwrap_or("").to_string())
                    .collect(),
                _ => Vec::new(),
            };
            let shown = mask_args(&args, parse).0;
            for (index, arg) in args.iter().enumerate() {
                let masked_arg = MaskedValue {
                    value: shown
                        .get(index)
                        .cloned()
                        .unwrap_or_else(|| SECRET_MASK.to_string()),
                    masked: shown.get(index) != Some(arg),
                };
                masked(arg, &masked_arg, &mut replacements);
            }
            for part in arg_secret_parts(&args, parse) {
                secret(&part, &mut replacements);
            }
        }
        for value in resolved_secrets {
            secret(value, &mut replacements);
        }
        replacements.sort_by(|a, b| b.raw.chars().count().cmp(&a.raw.chars().count()));
        Self { replacements }
    }

    /// The text with every replacement applied, in the order `new()` put them.
    pub fn redact(&self, text: &str) -> String {
        let mut current = text.to_string();
        for replacement in &self.replacements {
            current = replace_text(&current, replacement);
        }
        current
    }
}

/// `text.replace(pattern, () => shown)`: every occurrence of `raw`, or — for a word — only those
/// that are not part of a longer word.
fn replace_text(text: &str, replacement: &Replacement) -> String {
    if replacement.raw.is_empty() {
        return text.to_string();
    }
    let mut result = String::new();
    let mut index = 0;
    while index < text.len() {
        let rest = &text[index..];
        if rest.starts_with(&replacement.raw) {
            let before = text[..index].chars().next_back();
            let after = text[index + replacement.raw.len()..].chars().next();
            let whole_word = !replacement.word
                || (!before.is_some_and(is_word_character)
                    && !after.is_some_and(is_word_character));
            if whole_word {
                result.push_str(&replacement.shown);
                index += replacement.raw.len();
                continue;
            }
        }
        let character = rest.chars().next().expect("a character");
        result.push(character);
        index += character.len_utf8();
    }
    result
}

// ---------------------------------------------------------------------------
// Connecting

/// How a tool reaches the model, as `getMcpToolExposure()` decides it: `toolExposure[name]` first,
/// then the server's `exposure`, else `codemode`. The source reads the overrides from a copy of
/// `toolExposure` with no prototype, so a tool named `constructor` or `toString` does not get
/// `Object.prototype`'s function; `ConfigValue::get()` reads own keys only, which is the same
/// lookup. Anything but an exposure falls back to the server's.
pub fn tool_exposure(config: &ConfigValue, name: &str) -> String {
    let own = config
        .get("toolExposure")
        .and_then(|overrides| overrides.get(name))
        .and_then(|exposure| exposure.as_str());
    let exposure = own.or_else(|| {
        config
            .get("exposure")
            .and_then(|exposure| exposure.as_str())
    });
    match exposure {
        Some(exposure) if EXPOSURES.contains(&exposure) => exposure.to_string(),
        _ => config
            .get("exposure")
            .and_then(|exposure| exposure.as_str())
            .map(|exposure| exposure.to_string())
            .unwrap_or_else(|| "codemode".to_string()),
    }
}

/// One listed tool, as the panel shows it: only strings are read, since every other field is
/// whatever the server sent.
pub fn describe_tool(
    tool: &TestTool,
    config: &ConfigValue,
    redact: &dyn Fn(&str) -> String,
) -> McpTestTool {
    let text = [
        tool.description.as_deref(),
        tool.title.as_deref(),
        tool.annotations.title.as_deref(),
    ]
    .into_iter()
    .flatten()
    .next()
    .unwrap_or("");
    let description = text
        .split('\n')
        .map(|line| line.trim())
        .find(|line| !line.is_empty());
    McpTestTool {
        name: head_of(&tool.name, redact, TEXT_MAX_CHARS),
        description: description.map(|description| head_of(description, redact, TEXT_MAX_CHARS)),
        read_only: tool.annotations.read_only_hint,
        exposure: tool_exposure(config, &tool.name),
    }
}

/// What the server said about itself; pi-mcp checks that `name` and `version` are strings.
pub fn describe_server_info(
    info: &McpTestServerInfo,
    redact: &dyn Fn(&str) -> String,
) -> McpTestServerInfo {
    McpTestServerInfo {
        name: head_of(&info.name, redact, TEXT_MAX_CHARS),
        version: head_of(&info.version, redact, TEXT_MAX_CHARS),
        title: info
            .title
            .as_deref()
            .filter(|title| !title.is_empty())
            .map(|title| head_of(title, redact, TEXT_MAX_CHARS)),
    }
}

/// The SDK appends a stdio server's stderr tail to its message (`<message>\n<tail>`). The tail goes
/// to `stderr` on its own, from the transport, which may have received more since (at most 64 KiB);
/// the message keeps the part before it. Neither is masked or shortened yet.
pub fn split_stderr(message: &str, stderr_tail: Option<&str>) -> (String, Option<String>) {
    let full = stderr_tail.unwrap_or("").trim();
    if full.is_empty() {
        return (message.to_string(), None);
    }
    let mut search = message.find('\n');
    while let Some(index) = search {
        let tail = &message[index + 1..];
        if !tail.is_empty() && full.contains(tail) {
            return (message[..index].to_string(), Some(full.to_string()));
        }
        search = message[index + 1..]
            .find('\n')
            .map(|offset| index + 1 + offset);
    }
    (message.to_string(), Some(full.to_string()))
}

/// The timeout the connection uses: `min(config.timeout ?? 60, requestTimeoutMs / 1000)`.
pub fn entry_timeout(config: &ConfigValue, request_timeout_ms: u64) -> f64 {
    let configured = config
        .get("timeout")
        .and_then(|timeout| match timeout {
            ConfigValue::Number(value) => Some(*value),
            _ => None,
        })
        .unwrap_or(SDK_DEFAULT_TIMEOUT_SECONDS as f64);
    configured.min(request_timeout_ms as f64 / 1000.0)
}

/// `connection.state` as a test reports it.
pub fn connection_state(state: &str) -> &'static str {
    match state {
        "connected" => "connected",
        "needs-auth" => "needs-auth",
        _ => "failed",
    }
}

/// A run that never reached the server: `{ state: "failed", tools: [], toolCount: 0, durationMs: 0 }`.
pub fn not_run(timed_out: bool, queue_timed_out: bool, duration_ms: u64) -> McpTestRun {
    McpTestRun {
        state: "failed",
        timed_out,
        queue_timed_out,
        duration_ms,
        ..McpTestRun::default()
    }
}

/// The key under which presses on one entry join: the same file, name, content and folder, and the
/// same number of sign-outs (a press after a sign-out never joins a test started before it).
pub fn flight_key(target: &McpTestTarget, sign_outs: usize) -> String {
    [
        target.scope.to_string(),
        target.source_path.clone(),
        target.name.clone(),
        target.config_key.clone(),
        target.cwd.clone(),
        sign_outs.to_string(),
    ]
    .join("\0")
}

/// How often the entry's server was signed out: a press after a sign-out never joins a test started
/// before it. `0` when the entry's URL cannot be keyed, as `signOutsOf()` reads it.
pub fn sign_outs_of(target: &McpTestTarget, counts: &McpSignOutCounts) -> usize {
    let Some(url) = mcp_oauth_url(&target.config) else {
        return 0;
    };
    match mcp_sign_in_key(&target.name, &url) {
        Ok(key) => counts.count(&key),
        Err(_) => 0,
    }
}

/// The sign-out guard of a test of `target` starting now, for an entry that signs in with OAuth.
pub fn sign_out_guard_for<'a>(
    target: &McpTestTarget,
    counts: &'a McpSignOutCounts,
) -> Option<SignOutGuard<'a>> {
    let url = mcp_oauth_url(&target.config)?;
    counts.guard(&target.name, &url).ok()
}

/// Callers waiting on one test: `join()`'s bookkeeping. A caller without a signal never gives up;
/// when the last waiting caller leaves, the test is cancelled.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FlightCallers {
    waiting: usize,
    unbounded: bool,
    cancelled: bool,
}

impl FlightCallers {
    /// `join(signal)`: returns whether this join cancelled the test (the last caller left).
    pub fn join(&mut self, signal_aborted: bool) -> bool {
        self.waiting += 1;
        if signal_aborted {
            return self.leave();
        }
        false
    }

    /// A caller that gave up: the test is cancelled once nobody waits for it any more.
    pub fn leave(&mut self) -> bool {
        if self.waiting > 0 {
            self.waiting -= 1;
        }
        if self.waiting == 0 && !self.unbounded && !self.cancelled {
            self.cancelled = true;
            return true;
        }
        false
    }

    /// A caller that has no signal at all: from now on nothing cancels the test.
    pub fn join_unbounded(&mut self) {
        self.unbounded = true;
    }

    pub fn cancelled(&self) -> bool {
        self.cancelled
    }

    pub fn waiting(&self) -> usize {
        self.waiting
    }
}

/// A place in the queue of tests that run a shell command (`takeMcpCommandSlot()`): resolves once
/// every test ahead has released its place. A test that gives up releases its place at once; the
/// next one still waits for the ones ahead of it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CommandQueue {
    next: u64,
    waiting: Vec<u64>,
}

impl CommandQueue {
    /// A place at the end of the queue.
    pub fn take(&mut self) -> u64 {
        let ticket = self.next;
        self.next += 1;
        self.waiting.push(ticket);
        self.waiting.sort_unstable();
        ticket
    }

    /// Whether every place ahead has been released.
    pub fn is_turn(&self, ticket: u64) -> bool {
        self.waiting.first().is_some_and(|first| *first == ticket)
    }

    /// Releases a place: the next one may go on.
    pub fn release(&mut self, ticket: u64) {
        self.waiting.retain(|waiting| *waiting != ticket);
    }

    pub fn waiting(&self) -> usize {
        self.waiting.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(value: &str) -> ConfigValue {
        ConfigValue::String(value.to_string())
    }

    fn object(entries: Vec<(&str, ConfigValue)>) -> ConfigValue {
        ConfigValue::object(entries)
    }

    fn identity(text: &str) -> String {
        text.to_string()
    }

    /// The source's `parseJsonc`: no JSON parser is linked here.
    fn no_json(_text: &str) -> Result<ConfigValue, String> {
        Err("no JSON parser here".to_string())
    }

    fn target(config: ConfigValue) -> McpTestTarget {
        McpTestTarget {
            scope: "global",
            name: "docs".to_string(),
            source_path: "/home/me/.pi/mcp.json".to_string(),
            config_key: "key".to_string(),
            config,
            cwd: "/repo".to_string(),
        }
    }

    #[test]
    fn a_message_is_masked_before_it_is_cut() {
        assert_eq!(mask_status_error("boom", &identity), "boom");
        let long = "x".repeat(2_500);
        let error = mask_status_error(&long, &identity);
        assert_eq!(error.chars().count(), 2_000);
        assert!(error.ends_with('…'));
        // The end of a stderr tail is kept, whole, without an ellipsis.
        let stderr = format!("{}{}", "a".repeat(1_000), "b".repeat(2_000));
        let tail = mask_status_stderr(&stderr, &identity);
        assert_eq!(tail, "b".repeat(2_000));
        assert_eq!(
            tail_of("abc", &identity, 10),
            "abc",
            "a short tail is kept as it is"
        );
        assert_eq!(head_of("hello world", &identity, 5), "hell…");
    }

    #[test]
    fn a_shell_command_value_is_what_blocks_the_event_loop() {
        let config = object(vec![("env", object(vec![("TOKEN", s("!op read token"))]))]);
        assert!(runs_shell_command(&config));
        let config = object(vec![("env", object(vec![("TOKEN", s("${TOKEN}"))]))]);
        assert!(!runs_shell_command(&config));
        // Only the values pi resolves are read: an `!command` in `cwd` is not one.
        let config = object(vec![("cwd", s("!pwd"))]);
        assert!(!runs_shell_command(&config));
    }

    #[test]
    fn a_resolved_secret_is_masked_in_a_message() {
        let config = object(vec![("env", object(vec![("API_KEY", s("${API_KEY}"))]))]);
        let transports = vec![TransportOptions {
            env: vec![("API_KEY".to_string(), "supersecret123".to_string())],
            headers: Vec::new(),
        }];
        let redactor = TestRedactor::new(&config, &transports, &[], &no_json);
        assert_eq!(
            redactor.redact("token supersecret123 here"),
            "token ••• here"
        );
        // A reference in the entry is kept as written: pi resolves it, it is no secret.
        let redactor = TestRedactor::new(&config, &[], &[], &no_json);
        assert_eq!(redactor.redact("token ${API_KEY}"), "token ${API_KEY}");
        // What a transport resolved it to is a secret, whatever it spells.
        let transports = vec![TransportOptions {
            env: vec![("API_KEY".to_string(), "${API_KEY}".to_string())],
            headers: Vec::new(),
        }];
        let redactor = TestRedactor::new(&config, &transports, &[], &no_json);
        assert_eq!(redactor.redact("token ${API_KEY}"), "token •••");
    }

    #[test]
    fn a_word_of_a_secret_is_masked_only_as_a_word() {
        let config = object(vec![("url", s("https://example.com/mcp"))]);
        let transports = vec![TransportOptions {
            headers: vec![("Authorization".to_string(), "Bearer abcdefgh".to_string())],
            ..TransportOptions::default()
        }];
        let redactor = TestRedactor::new(&config, &transports, &[], &no_json);
        assert_eq!(
            redactor.redact("x abcdefghx and abcdefgh"),
            "x abcdefghx and •••",
            "a longer word keeps its letters"
        );
        assert_eq!(
            redactor.redact("Bearer abcdefgh"),
            "•••",
            "the whole value goes first"
        );
        // The scheme itself is not a secret.
        assert_eq!(redactor.redact("Bearer"), "Bearer");
    }

    #[test]
    fn a_failed_shell_command_is_masked_where_the_sdk_quotes_it() {
        let config = object(vec![("env", object(vec![("TOKEN", s("!op read token"))]))]);
        let redactor = TestRedactor::new(&config, &[], &[], &no_json);
        assert_eq!(
            redactor.redact("failed from shell command: op read token"),
            "failed from shell command: •••"
        );
        assert_eq!(redactor.redact("op read token"), "•••");
        // The SDK's own `env "TOKEN"` is untouched.
        assert_eq!(
            redactor.redact("env \"TOKEN\" exited"),
            "env \"TOKEN\" exited"
        );
    }

    #[test]
    fn a_urls_credentials_are_masked() {
        let url = "https://user:password123@example.com/mcp?token=abcdefgh";
        let config = object(vec![("url", s(url))]);
        let redactor = TestRedactor::new(&config, &[], &[], &no_json);
        let redacted = redactor.redact(url);
        assert!(!redacted.contains("password123"));
        assert!(!redacted.contains("abcdefgh"));
        assert!(
            redacted.starts_with("https://•••@example.com/mcp"),
            "the userinfo is masked whole, as `maskUrl()` masks it: {redacted}"
        );
        assert_eq!(redactor.redact("password123"), "•••");
    }

    #[test]
    fn a_command_and_its_arguments_are_masked() {
        let config = object(vec![
            ("command", s("deploy")),
            (
                "args",
                ConfigValue::Array(vec![s("--token"), s("abcdefgh")]),
            ),
        ]);
        let redactor = TestRedactor::new(&config, &[], &[], &no_json);
        assert_eq!(
            redactor.redact("ran deploy --token abcdefgh"),
            "ran deploy --token •••"
        );
    }

    #[test]
    fn a_tools_exposure_is_read_from_the_overrides_then_the_server() {
        let config = object(vec![
            ("exposure", s("deferred")),
            ("toolExposure", object(vec![("search", s("direct"))])),
        ]);
        assert_eq!(tool_exposure(&config, "search"), "direct");
        assert_eq!(tool_exposure(&config, "other"), "deferred");
        // A tool named like an `Object.prototype` member gets nothing from the prototype.
        assert_eq!(tool_exposure(&config, "constructor"), "deferred");
        let config = object(vec![("toolExposure", object(vec![("search", s("nope"))]))]);
        assert_eq!(tool_exposure(&config, "search"), "codemode");
        let config = object(vec![("exposure", s("hidden"))]);
        assert_eq!(tool_exposure(&config, "search"), "hidden");
    }

    #[test]
    fn a_tool_is_described_from_its_first_line() {
        let config = object(vec![("exposure", s("codemode"))]);
        let tool = TestTool {
            name: "search".to_string(),
            description: Some("\n   Search the docs  \nsecond line".to_string()),
            title: Some("Search".to_string()),
            annotations: ToolAnnotations {
                title: Some("S".to_string()),
                read_only_hint: true,
            },
        };
        let described = describe_tool(&tool, &config, &identity);
        assert_eq!(described.name, "search");
        assert_eq!(described.description.as_deref(), Some("Search the docs"));
        assert!(described.read_only);
        assert_eq!(described.exposure, "codemode");
        // The title stands in when there is no description.
        let tool = TestTool {
            description: None,
            ..tool
        };
        assert_eq!(
            describe_tool(&tool, &config, &identity)
                .description
                .as_deref(),
            Some("Search")
        );
        // A blank name is no description at all.
        let tool = TestTool {
            description: Some("\n\n".to_string()),
            title: None,
            annotations: ToolAnnotations::default(),
            ..tool
        };
        assert_eq!(describe_tool(&tool, &config, &identity).description, None);
    }

    #[test]
    fn a_servers_info_is_described_without_an_empty_title() {
        let info = McpTestServerInfo {
            name: "docs".to_string(),
            version: "1.0".to_string(),
            title: Some(String::new()),
        };
        let described = describe_server_info(&info, &identity);
        assert_eq!(described.title, None);
        let info = McpTestServerInfo {
            title: Some("Docs".to_string()),
            ..info
        };
        assert_eq!(
            describe_server_info(&info, &identity).title.as_deref(),
            Some("Docs")
        );
    }

    #[test]
    fn the_stderr_tail_the_sdk_appended_comes_off_the_message() {
        let (error, stderr) =
            split_stderr("boom\nchild failed\nmore", Some("child failed\nmore\n"));
        assert_eq!(error, "boom");
        assert_eq!(stderr.as_deref(), Some("child failed\nmore"));
        // Nothing from the transport: the message is all there is.
        assert_eq!(split_stderr("boom", None), ("boom".to_string(), None));
        assert_eq!(
            split_stderr("boom", Some("   ")),
            ("boom".to_string(), None)
        );
        // A tail the message does not quote stays with the message, and the tail is still reported.
        let (error, stderr) = split_stderr("boom", Some("other"));
        assert_eq!(error, "boom");
        assert_eq!(stderr.as_deref(), Some("other"));
        // A message that only ends in a newline has nothing to cut.
        assert_eq!(
            split_stderr("boom\n", Some("x")),
            ("boom\n".to_string(), Some("x".to_string()))
        );
    }

    #[test]
    fn a_requests_timeout_is_the_entrys_or_the_panels() {
        assert_eq!(
            entry_timeout(&object(vec![]), MCP_TEST_REQUEST_TIMEOUT_MS),
            15.0
        );
        assert_eq!(
            entry_timeout(
                &object(vec![("timeout", ConfigValue::Number(5.0))]),
                MCP_TEST_REQUEST_TIMEOUT_MS
            ),
            5.0
        );
        assert_eq!(
            entry_timeout(&object(vec![]), 30_000),
            30.0,
            "the SDK's 60 s is still the entry's own limit"
        );
        assert_eq!(
            entry_timeout(
                &object(vec![("timeout", s("nope"))]),
                MCP_TEST_REQUEST_TIMEOUT_MS
            ),
            15.0,
            "a value that is not a number falls back to the SDK's default"
        );
    }

    #[test]
    fn a_connection_state_is_reported_as_the_panel_shows_it() {
        assert_eq!(connection_state("connected"), "connected");
        assert_eq!(connection_state("needs-auth"), "needs-auth");
        assert_eq!(connection_state("closed"), "failed");
        let run = not_run(true, false, 0);
        assert_eq!(run.state, "failed");
        assert!(run.timed_out);
        assert!(run.tools.is_empty());
        assert_eq!(run.tool_count, 0);
        assert_eq!(run.duration_ms, 0);
    }

    #[test]
    fn a_press_joins_its_test_by_file_name_content_and_folder() {
        let config = object(vec![("url", s("https://example.com/mcp"))]);
        let entry = target(config);
        let key = flight_key(&entry, 0);
        assert_eq!(
            key,
            "global\0/home/me/.pi/mcp.json\0docs\0key\0/repo\00".to_string()
        );
        assert_ne!(flight_key(&entry, 0), flight_key(&entry, 1));
    }

    #[test]
    fn a_sign_out_after_the_test_started_stops_its_record() {
        let counts = McpSignOutCounts::new();
        let config = object(vec![("url", s("https://example.com/mcp"))]);
        let entry = target(config);
        assert_eq!(sign_outs_of(&entry, &counts), 0);
        let guard = sign_out_guard_for(&entry, &counts).expect("a guard");
        assert!(guard.check().is_ok());
        let key = mcp_sign_in_key("docs", "https://example.com/mcp").unwrap();
        counts.note_sign_out(&key);
        assert_eq!(sign_outs_of(&entry, &counts), 1);
        assert!(guard.check().is_err(), "the sign-out bars the write");
        // An entry without a URL signs in with nothing, so it has no guard.
        let entry = target(object(vec![("command", s("npx"))]));
        assert!(sign_out_guard_for(&entry, &counts).is_none());
        assert_eq!(sign_outs_of(&entry, &counts), 0);
    }

    #[test]
    fn the_last_caller_to_give_up_cancels_the_test() {
        let mut callers = FlightCallers::default();
        assert!(!callers.join(false));
        assert!(!callers.join(false));
        assert_eq!(callers.waiting(), 2);
        assert!(!callers.leave());
        assert!(callers.leave(), "the last caller left");
        assert!(callers.cancelled());
        // A caller without a signal never gives up.
        let mut callers = FlightCallers::default();
        callers.join_unbounded();
        assert!(!callers.join(true));
        assert!(!callers.cancelled());
        // A caller that arrives already aborted leaves at once.
        let mut callers = FlightCallers::default();
        assert!(callers.join(true));
        assert!(callers.cancelled());
    }

    #[test]
    fn a_shell_command_test_takes_its_turn_in_order() {
        let mut queue = CommandQueue::default();
        let first = queue.take();
        let second = queue.take();
        assert!(queue.is_turn(first));
        assert!(!queue.is_turn(second));
        assert_eq!(queue.waiting(), 2);
        queue.release(first);
        assert!(queue.is_turn(second));
        queue.release(second);
        assert_eq!(queue.waiting(), 0);
        assert!(!queue.is_turn(second), "a released place has no turn");
    }
}

#[cfg(test)]
mod mcp_test_depth_tests {
    //! The decisions `testMcpServer()` and `connectForTest()` make without the SDK: the entry's
    //! timeout, the state a connection reports, the run that never reached the server, the key
    //! presses join under, who is still waiting, and the queue of shell-command tests.
    use super::*;

    fn target(config: ConfigValue) -> McpTestTarget {
        McpTestTarget {
            scope: "project",
            name: "docs".to_string(),
            source_path: "/repo/.pi/mcp.json".to_string(),
            config_key: "key-1".to_string(),
            config,
            cwd: "/repo".to_string(),
        }
    }

    #[test]
    fn the_entry_timeout_is_the_shorter_of_its_own_and_the_request_limit() {
        // `Math.min(config.timeout ?? 60, requestTimeoutMs / 1000)`.
        let unset = ConfigValue::object(Vec::<(String, ConfigValue)>::new());
        assert_eq!(entry_timeout(&unset, MCP_TEST_REQUEST_TIMEOUT_MS), 15.0);
        let own = ConfigValue::object(vec![("timeout", ConfigValue::Number(5.0))]);
        assert_eq!(entry_timeout(&own, MCP_TEST_REQUEST_TIMEOUT_MS), 5.0);
        let long = ConfigValue::object(vec![("timeout", ConfigValue::Number(120.0))]);
        assert_eq!(entry_timeout(&long, MCP_TEST_REQUEST_TIMEOUT_MS), 15.0);
        // The SDK's own default is 60 seconds.
        assert_eq!(entry_timeout(&unset, 60_000), 60.0);
        assert_eq!(entry_timeout(&unset, 120_000), 60.0);
    }

    #[test]
    fn a_connection_state_is_connected_needs_auth_or_failed() {
        assert_eq!(connection_state("connected"), "connected");
        assert_eq!(connection_state("needs-auth"), "needs-auth");
        assert_eq!(connection_state("failed"), "failed");
        assert_eq!(connection_state("closed"), "failed");
        assert_eq!(connection_state(""), "failed");
    }

    #[test]
    fn a_run_that_never_reached_the_server_is_failed_and_empty() {
        let run = not_run(false, false, 0);
        assert_eq!(run.state, "failed");
        assert!(run.tools.is_empty());
        assert_eq!(run.tool_count, 0);
        assert_eq!(run.duration_ms, 0);
        assert!(!run.timed_out);
        assert!(!run.queue_timed_out);
        let timed_out = not_run(true, false, 1_200);
        assert!(timed_out.timed_out);
        assert_eq!(timed_out.duration_ms, 1_200);
        let queue = not_run(false, true, 0);
        assert!(queue.queue_timed_out);
        assert!(!queue.timed_out);
    }

    #[test]
    fn presses_join_under_file_name_content_folder_and_sign_outs() {
        let key = flight_key(&target(ConfigValue::object(Vec::<(String, ConfigValue)>::new())), 0);
        assert_eq!(
            key,
            [
                "project",
                "/repo/.pi/mcp.json",
                "docs",
                "key-1",
                "/repo",
                "0"
            ]
            .join("\0")
        );
        // A sign-out since the test started makes a new key: the press starts a test of its own.
        assert_ne!(key, flight_key(&target(ConfigValue::object(Vec::<(String, ConfigValue)>::new())), 1));
    }

    #[test]
    fn a_sign_out_count_is_read_through_the_sign_in_key() {
        let counts = McpSignOutCounts::new();
        let config = ConfigValue::object(vec![
            ("url", ConfigValue::String("https://x/mcp".to_string())),
            (
                "oauth",
                ConfigValue::object(vec![("clientId", ConfigValue::String("id".to_string()))]),
            ),
        ]);
        let target_entry = target(config);
        assert_eq!(sign_outs_of(&target_entry, &counts), 0);
        let key = mcp_sign_in_key("docs", "https://x/mcp").unwrap();
        counts.note_sign_out(&key);
        assert_eq!(sign_outs_of(&target_entry, &counts), 1);
        // An entry without an OAuth URL has no key: 0, not an error.
        let plain = target(ConfigValue::object(vec![(
            "command",
            ConfigValue::String("npx".to_string()),
        )]));
        assert_eq!(sign_outs_of(&plain, &counts), 0);
    }

    #[test]
    fn a_test_is_cancelled_when_its_last_waiting_caller_leaves() {
        let mut callers = FlightCallers::default();
        // A caller that joins with an aborted signal leaves at once; it was the only one.
        assert!(callers.join(true));
        assert!(callers.cancelled());
        // A second join on a cancelled test is not a new cancellation.
        assert!(!callers.join(true));
        // One caller without a signal never gives up, so leaving cancels nothing.
        let mut callers = FlightCallers::default();
        callers.join_unbounded();
        assert!(!callers.join(false));
        assert!(!callers.leave());
        assert!(!callers.cancelled());
        // Two waiting callers: only the second leaving cancels.
        let mut callers = FlightCallers::default();
        callers.join(false);
        callers.join(false);
        assert!(!callers.leave());
        assert_eq!(callers.waiting(), 1);
        assert!(callers.leave());
    }

    #[test]
    fn a_queue_place_waits_for_every_place_ahead() {
        let mut queue = CommandQueue::default();
        let first = queue.take();
        let second = queue.take();
        let third = queue.take();
        assert_eq!(queue.waiting(), 3);
        assert!(queue.is_turn(first));
        assert!(!queue.is_turn(second));
        queue.release(first);
        assert!(queue.is_turn(second));
        // A place that gave up while waiting releases without ever taking a turn.
        queue.release(second);
        assert!(queue.is_turn(third));
        queue.release(third);
        assert_eq!(queue.waiting(), 0);
        assert!(!queue.is_turn(third));
    }
}
