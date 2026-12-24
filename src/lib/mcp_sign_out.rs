//! Translated from pi-web `lib/mcp-sign-out.ts`.
//!
//! What a sign-out of an MCP server bars (ADR 0006, Settings › MCP sign-in): every connection Pi
//! Web opened for the server before the sign-out, a sign-in's (`lib/mcp-sign-in.ts`) and a Test's
//! (`lib/mcp-test.ts`), stores nothing in `mcp-auth.json` afterwards. A refresh already on its way
//! when the tokens are removed would otherwise save renewed ones right after, and sign the server
//! back in while the panel says signed out. `mcp-sign-in` imports `mcp-test`, so what both need
//! lives here. The SDK keys a server's credentials by its name and URL
//! (`mcpOAuthStoreKeys()`), so servers sharing a URL keep separate accounts, and so does
//! everything here.

use crate::lib::mcp_config_values::ConfigValue;
use crate::lib::mcp_import_core::{parse_url, url_to_string};

pub const MODULE: &str = "lib/mcp-sign-out.ts";

/// What a guarded store throws when it would write after its URL was signed out.
pub const MCP_SIGNED_OUT_MESSAGE: &str =
    "The server was signed out of while this connection was under way, so it stores nothing more";
pub const MCP_SIGNED_OUT_ERROR_NAME: &str = "McpSignedOutError";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpSignedOutError {
    pub name: &'static str,
    pub message: &'static str,
}

impl McpSignedOutError {
    pub fn new() -> Self {
        Self {
            name: MCP_SIGNED_OUT_ERROR_NAME,
            message: MCP_SIGNED_OUT_MESSAGE,
        }
    }
}

impl Default for McpSignedOutError {
    fn default() -> Self {
        Self::new()
    }
}

/// The keys `mcp-auth.json` stores a server's credentials under, as the SDK's store (`oauth.js`
/// storeKeys) spells them: `key` by the server's namespace (`mcp__<name>`, `-` as `_`) and URL,
/// and `legacy_key` by the URL alone, which older versions wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpOAuthStoreKeys {
    pub key: String,
    pub legacy_key: String,
}

/// The URL a server signs in at, by the SDK's rule (`runtime.js` usesOAuth / `oauthUrl`): an entry
/// with a `url`, no `auth` (which sends a pi provider's token instead) and no `Authorization`
/// header, in any case. `None` for a stdio server and for one that authenticates otherwise.
pub fn mcp_oauth_url(config: &ConfigValue) -> Option<String> {
    if config.as_object().is_none() {
        return None;
    }
    let url = config.get("url")?.as_str()?.to_string();
    // `config.auth` is truthy: anything but a falsy value.
    if let Some(auth) = config.get("auth") {
        if is_truthy(auth) {
            return None;
        }
    }
    let headers: Vec<String> = match config.get("headers") {
        Some(headers) if headers.as_object().is_some() => headers
            .entries()
            .into_iter()
            .map(|(name, _)| name)
            .collect(),
        _ => Vec::new(),
    };
    if headers
        .iter()
        .any(|header| header.to_ascii_lowercase() == "authorization")
    {
        return None;
    }
    Some(url)
}

/// JavaScript truthiness, as `if (config.auth)` reads it.
fn is_truthy(value: &ConfigValue) -> bool {
    match value {
        ConfigValue::Null | ConfigValue::Undefined => false,
        ConfigValue::Bool(value) => *value,
        ConfigValue::Number(number) => *number != 0.0 && !number.is_nan(),
        ConfigValue::String(text) => !text.is_empty(),
        ConfigValue::Array(items) => !items.is_empty(),
        ConfigValue::Object(entries) => !entries.is_empty(),
    }
}

/// The keys `mcp-auth.json` stores a server's credentials under. `Err` for a URL that does not
/// parse, which is what `new URL()` throwing means.
pub fn mcp_oauth_store_keys(name: &str, url: &str) -> Result<McpOAuthStoreKeys, String> {
    let parsed = parse_url(url).ok_or_else(|| format!("Invalid URL: {url}"))?;
    // `String(new URL(url))`: the URL as it normalizes.
    let legacy_key = url_to_string(&parsed);
    Ok(McpOAuthStoreKeys {
        key: format!("mcp__{}|{legacy_key}", name.replace('-', "_")),
        legacy_key,
    })
}

/// The key a server's sign-ins, sign-outs and guards are counted under: its `mcp-auth.json` key.
pub fn mcp_sign_in_key(name: &str, url: &str) -> Result<String, String> {
    Ok(mcp_oauth_store_keys(name, url)?.key)
}

/// Called by a connection's store before every write to `mcp-auth.json`: throws
/// `McpSignedOutError` once the server was signed out after the connection's run started.
pub type McpSignInWriteGuard<'a> = &'a dyn Fn() -> Result<(), McpSignedOutError>;

/// Sign-in key → how often it was signed out in this process. Never pruned: one number per server
/// signed out of.
///
/// The source keeps the map on `globalThis` under `Symbol.for("pi-web:mcp-sign-outs")`, taking
/// over `Symbol.for("pi-web:mcp-sign-in")`.signOuts of a dev server that still holds the old
/// registry; the process keeps one of these instead.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct McpSignOutCounts {
    /// The map the source keeps: written by a sign-out, read by every guard.
    counts: std::cell::RefCell<Vec<(String, usize)>>,
}

impl McpSignOutCounts {
    pub fn new() -> Self {
        Self::default()
    }

    /// How often the sign-in key (`mcp_sign_in_key()`) was signed out in this process.
    pub fn count(&self, key: &str) -> usize {
        self.counts
            .borrow()
            .iter()
            .find(|(item, _)| item == key)
            .map(|(_, count)| *count)
            .unwrap_or(0)
    }

    /// Counts a sign-out of the sign-in key: every guard made before it throws from now on.
    pub fn note_sign_out(&self, key: &str) {
        let mut counts = self.counts.borrow_mut();
        if let Some(slot) = counts.iter_mut().find(|(item, _)| item == key) {
            slot.1 += 1;
        } else {
            counts.push((key.to_string(), 1));
        }
    }

    /// A guard for a run of server `name` at `url` starting now: it throws once the server is
    /// signed out after this call.
    pub fn guard<'a>(&'a self, name: &str, url: &str) -> Result<SignOutGuard<'a>, String> {
        let key = mcp_sign_in_key(name, url)?;
        Ok(SignOutGuard {
            counts: self,
            at_start: self.count(&key),
            key,
        })
    }

    /// Whether the guard of a run that started at `at_start` still holds for `key`.
    pub fn guard_holds(&self, key: &str, at_start: usize) -> bool {
        self.count(key) == at_start
    }
}

/// A guard for one run: it throws once the server is signed out after the run started.
pub struct SignOutGuard<'a> {
    counts: &'a McpSignOutCounts,
    key: String,
    at_start: usize,
}

impl SignOutGuard<'_> {
    /// `guard()`: `Err` once the sign-in key was signed out after this guard was made.
    pub fn check(&self) -> Result<(), McpSignedOutError> {
        if self.counts.count(&self.key) != self.at_start {
            Err(McpSignedOutError::new())
        } else {
            Ok(())
        }
    }
}

/// The SDK's `McpOAuthServerStore` for one server: `load`, `save` and `withRefreshLock`.
///
/// TODO(untranslated): `McpOAuthCredentialStore` / `McpOAuthServerStore` — the SDK's classes
/// (`pi-sdk-internals.ts`), which this crate cannot subclass. They are a trait here, so the
/// guarded store wraps any of them.
pub trait McpOAuthServerStore {
    fn load(&self) -> ConfigValue;
    fn save(&self, state: &ConfigValue);
    fn with_refresh_lock(&self, run: &dyn Fn());
}

/// The SDK's credential store over the same `mcp-auth.json`, whose writes call `guard` first: the
/// store a connection reads and refreshes tokens through, so a refresh that is still on its way
/// when the server is signed out cannot store the renewed tokens after they were removed. `guard`
/// runs in the same synchronous step as the SDK's write, so no removal fits between. A load that
/// takes over legacy state moves what is already stored and is not guarded.
pub struct GuardedCredentialStore<'a> {
    pub inner: &'a dyn McpOAuthServerStore,
    pub guard: &'a dyn Fn() -> Result<(), McpSignedOutError>,
}

impl McpOAuthServerStore for GuardedCredentialStore<'_> {
    /// `load` is not guarded: a load that takes over legacy state moves what is already stored.
    fn load(&self) -> ConfigValue {
        self.inner.load()
    }

    fn save(&self, state: &ConfigValue) {
        // A sign-out after this run started keeps the tokens removed.
        if (self.guard)().is_ok() {
            self.inner.save(state);
        }
    }

    fn with_refresh_lock(&self, run: &dyn Fn()) {
        self.inner.with_refresh_lock(run)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(value: &str) -> ConfigValue {
        ConfigValue::String(value.to_string())
    }

    #[test]
    fn a_url_signs_in_only_without_another_authentication() {
        let plain = ConfigValue::object(vec![("url", text("https://mcp.example.com/mcp"))]);
        assert_eq!(
            mcp_oauth_url(&plain).as_deref(),
            Some("https://mcp.example.com/mcp")
        );
        let with_auth = ConfigValue::object(vec![
            ("url", text("https://mcp.example.com/mcp")),
            (
                "auth",
                ConfigValue::object(vec![("provider", text("openai"))]),
            ),
        ]);
        assert_eq!(mcp_oauth_url(&with_auth), None, "a provider token instead");
        let with_header = ConfigValue::object(vec![
            ("url", text("https://mcp.example.com/mcp")),
            (
                "headers",
                ConfigValue::object(vec![("authorization", text("Bearer x"))]),
            ),
        ]);
        assert_eq!(
            mcp_oauth_url(&with_header),
            None,
            "an Authorization header, in any case, turns OAuth off"
        );
        let stdio = ConfigValue::object(vec![("command", text("npx"))]);
        assert_eq!(mcp_oauth_url(&stdio), None);
        let falsy_auth = ConfigValue::object(vec![
            ("url", text("https://x")),
            ("auth", ConfigValue::Bool(false)),
        ]);
        assert_eq!(
            mcp_oauth_url(&falsy_auth).as_deref(),
            Some("https://x"),
            "a falsy auth sends no provider token"
        );
        assert_eq!(mcp_oauth_url(&ConfigValue::Array(vec![])), None);
    }

    #[test]
    fn the_keys_are_the_sdks() {
        let keys = mcp_oauth_store_keys("my-server", "https://mcp.example.com/mcp").unwrap();
        assert_eq!(keys.key, "mcp__my_server|https://mcp.example.com/mcp");
        assert_eq!(keys.legacy_key, "https://mcp.example.com/mcp");
        assert_eq!(
            mcp_sign_in_key("docs", "https://x/").unwrap(),
            "mcp__docs|https://x/"
        );
        assert!(
            mcp_oauth_store_keys("docs", "not a url").is_err(),
            "the SDK's `new URL()` throws"
        );
    }

    #[test]
    fn a_sign_out_makes_every_earlier_guard_throw() {
        let counts = McpSignOutCounts::new();
        let key = mcp_sign_in_key("docs", "https://x/").unwrap();
        assert_eq!(counts.count(&key), 0);
        let guard = counts.guard("docs", "https://x/").unwrap();
        assert_eq!(guard.check(), Ok(()), "nothing was signed out yet");
        counts.note_sign_out(&key);
        assert_eq!(counts.count(&key), 1);
        let error = guard.check().unwrap_err();
        assert_eq!(error.name, "McpSignedOutError");
        assert_eq!(
            error.message,
            "The server was signed out of while this connection was under way, so it stores nothing more"
        );
        // A guard made after the sign-out compares against the new count.
        let later = counts.guard("docs", "https://x/").unwrap();
        assert_eq!(later.check(), Ok(()));
        counts.note_sign_out(&key);
        assert_eq!(counts.count(&key), 2);
        assert!(later.check().is_err());
        assert!(counts.guard("docs", "not a url").is_err());
    }

    struct RecordingStore {
        loads: std::cell::Cell<usize>,
        saves: std::cell::Cell<usize>,
        locked: std::cell::Cell<usize>,
    }

    impl McpOAuthServerStore for RecordingStore {
        fn load(&self) -> ConfigValue {
            self.loads.set(self.loads.get() + 1);
            ConfigValue::Null
        }

        fn save(&self, _state: &ConfigValue) {
            self.saves.set(self.saves.get() + 1);
        }

        fn with_refresh_lock(&self, run: &dyn Fn()) {
            self.locked.set(self.locked.get() + 1);
            run();
        }
    }

    #[test]
    fn a_guarded_store_does_not_save_after_a_sign_out() {
        let counts = McpSignOutCounts::new();
        let key = mcp_sign_in_key("docs", "https://x/").unwrap();
        let inner = RecordingStore {
            loads: std::cell::Cell::new(0),
            saves: std::cell::Cell::new(0),
            locked: std::cell::Cell::new(0),
        };
        let guard = counts.guard("docs", "https://x/").unwrap();
        let store = GuardedCredentialStore {
            inner: &inner,
            guard: &|| guard.check(),
        };
        let _ = store.load();
        store.save(&ConfigValue::Null);
        store.with_refresh_lock(&|| {});
        assert_eq!(
            (inner.loads.get(), inner.saves.get(), inner.locked.get()),
            (1, 1, 1)
        );
        counts.note_sign_out(&key);
        store.save(&ConfigValue::Null);
        assert_eq!(
            inner.saves.get(),
            1,
            "a write after the sign-out stores nothing more"
        );
        let _ = store.load();
        assert_eq!(inner.loads.get(), 2, "a load is not guarded");
    }
}
