//! Translated from pi-web lib/session-liveness.ts, function by function.
//!
//! Extensions register session-scoped work that must survive pi-web's automatic
//! idle eviction. The source keeps the registry on `globalThis` under
//! `Symbol.for("@agegr/pi-web/session-liveness/v1")` so a hot reload and the
//! separate route bundles share one; here the host owns one
//! [`SessionLivenessRegistry`] value and passes it in.
//!
//! The protocol contract (`version`, `register`, `hasActiveProvider`) is kept so
//! an older registry can still be recognised: [`is_compatible_registry`].

/// `SESSION_LIVENESS_PROTOCOL_VERSION`.
pub const SESSION_LIVENESS_PROTOCOL_VERSION: u32 = 1;

/// `SESSION_LIVENESS_REGISTRY_KEY`.
pub const SESSION_LIVENESS_REGISTRY_KEY: &str = "@agegr/pi-web/session-liveness/v1";

/// `/^[A-Za-z0-9_-]{1,64}$/`.
pub const LIVENESS_HOLDER_MAX_LENGTH: usize = 64;

/// `interface SessionLivenessProvider`. The source's `isActive()` may throw or
/// return a non-boolean; both arrive here as `Err`.
pub trait SessionLivenessProvider {
    fn name(&self) -> &str;
    fn session_id(&self) -> &str;
    fn session_file(&self) -> Option<&str>;
    fn is_active(&self) -> Result<bool, String>;
}

/// `interface SessionIdentity`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SessionIdentity {
    pub session_id: String,
    pub session_file: Option<String>,
}

/// A registered provider as `list()` reports it; `isActive` calls the
/// provider's own, so the entry carries only the identity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListedLivenessProvider {
    pub name: String,
    pub session_id: String,
    pub session_file: Option<String>,
}

/// `active` in `listSessionLivenessProviders()`: a boolean, or `"error"` when the
/// provider threw or did not answer with a boolean.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LivenessAnswer {
    Active,
    Inactive,
    Error,
}

/// `DebugLivenessProvider & { sessionId, sessionFile }`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListedLivenessState {
    pub name: String,
    pub session_id: String,
    pub session_file: Option<String>,
    pub active: LivenessAnswer,
    /// The session matched by file only, not by id.
    pub by_file: bool,
}

/// `"Session liveness provider must be an object"` — unreachable behind Rust's
/// type system, kept for the error-text parity of `validateProvider()`.
pub const PROVIDER_NOT_OBJECT: &str = "Session liveness provider must be an object";

/// `"Session liveness provider isActive must be a function"` — the trait method
/// exists by construction; kept for the same reason as [`PROVIDER_NOT_OBJECT`].
pub const PROVIDER_IS_ACTIVE_NOT_FUNCTION: &str =
    "Session liveness provider isActive must be a function";

/// `assertNonEmptyString()`: the source's message, with the field name.
pub fn non_empty_string_error(field: &str) -> String {
    format!("Session liveness provider {} must be a non-empty string", field)
}

/// `validateProvider()` without the object/function checks Rust makes
/// impossible: name, sessionId and, when present, sessionFile are non-empty
/// after trimming.
pub fn validate_provider_fields(
    name: &str,
    session_id: &str,
    session_file: Option<&str>,
) -> Result<(), String> {
    if name.trim().is_empty() {
        return Err(non_empty_string_error("name"));
    }
    if session_id.trim().is_empty() {
        return Err(non_empty_string_error("sessionId"));
    }
    if let Some(file) = session_file {
        if file.trim().is_empty() {
            return Err(non_empty_string_error("sessionFile"));
        }
    }
    Ok(())
}

/// `isValidLivenessHolder()`: a page id, the label of its event streams.
pub fn is_valid_liveness_holder(value: Option<&str>) -> bool {
    let Some(value) = value else { return false };
    if value.is_empty() || value.chars().count() > LIVENESS_HOLDER_MAX_LENGTH {
        return false;
    }
    value
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')
}

/// `isCompatibleRegistry()`: an older registry from a hot reload is reused when
/// it still speaks version 1 and has `register` and `hasActiveProvider`.
pub fn is_compatible_registry(
    version: u32,
    has_register: bool,
    has_has_active_provider: bool,
) -> bool {
    version == SESSION_LIVENESS_PROTOCOL_VERSION && has_register && has_has_active_provider
}

/// The registry `createRegistry()` builds: providers in registration order, each
/// registration its own token, so disposing one does not drop a replacement.
pub struct SessionLivenessRegistry {
    providers: Vec<(u64, Box<dyn SessionLivenessProvider>)>,
    next_token: u64,
}

/// A registration's token; [`SessionLivenessRegistry::dispose`] is idempotent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LivenessRegistration {
    pub token: u64,
}

impl Default for SessionLivenessRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl SessionLivenessRegistry {
    pub fn new() -> Self {
        Self {
            providers: Vec::new(),
            next_token: 0,
        }
    }

    pub fn version(&self) -> u32 {
        SESSION_LIVENESS_PROTOCOL_VERSION
    }

    pub fn len(&self) -> usize {
        self.providers.len()
    }

    pub fn is_empty(&self) -> bool {
        self.providers.is_empty()
    }

    /// `register()`: validates, stores under a fresh token and returns the token
    /// its disposer uses.
    pub fn register(
        &mut self,
        provider: Box<dyn SessionLivenessProvider>,
    ) -> Result<LivenessRegistration, String> {
        validate_provider_fields(
            provider.name(),
            provider.session_id(),
            provider.session_file(),
        )?;
        let token = self.next_token;
        self.next_token += 1;
        self.providers.push((token, provider));
        Ok(LivenessRegistration { token })
    }

    /// The disposer `register()` returns. The source's closure sets a `disposed`
    /// flag and deletes its token; deleting an already-gone token is the same
    /// no-op, so repeating the call keeps a replacement registration alive.
    pub fn dispose(&mut self, registration: LivenessRegistration) -> bool {
        let before = self.providers.len();
        self.providers
            .retain(|(token, _)| *token != registration.token);
        self.providers.len() != before
    }

    /// `hasActiveProvider()`: matched by session id or session file, asked in
    /// registration order. A provider that throws or answers a non-boolean
    /// preserves the session (the source logs and returns `true`).
    pub fn has_active_provider(&self, session: &SessionIdentity) -> bool {
        for (_, provider) in &self.providers {
            if !matches_identity(provider, session) {
                continue;
            }
            match provider.is_active() {
                Ok(true) => return true,
                Ok(false) => continue,
                Err(_) => return true,
            }
        }
        false
    }

    /// `list()`: the registered identities, without asking any provider whether
    /// it is active.
    pub fn list(&self) -> Vec<ListedLivenessProvider> {
        self.providers
            .iter()
            .map(|(_, provider)| ListedLivenessProvider {
                name: provider.name().to_string(),
                session_id: provider.session_id().to_string(),
                session_file: provider.session_file().map(str::to_string),
            })
            .collect()
    }
}

fn identities_of(session: &SessionIdentity) -> Vec<&str> {
    let mut identities: Vec<&str> = Vec::new();
    if !session.session_id.is_empty() {
        identities.push(session.session_id.as_str());
    }
    if let Some(file) = session.session_file.as_deref() {
        if !file.is_empty() {
            identities.push(file);
        }
    }
    identities
}

fn matches_identity(provider: &Box<dyn SessionLivenessProvider>, session: &SessionIdentity) -> bool {
    let identities = identities_of(session);
    if identities.contains(&provider.session_id()) {
        return true;
    }
    match provider.session_file() {
        Some(file) => identities.contains(&file),
        None => false,
    }
}

/// `listRegisteredSessionLivenessProviders()`: `None` when the registry cannot
/// list (the source's older registry without `list`).
pub fn list_registered_session_liveness_providers(
    registry: Option<&SessionLivenessRegistry>,
) -> Option<Vec<ListedLivenessProvider>> {
    registry.map(|registry| registry.list())
}

/// `listSessionLivenessProviders()`: the providers for one session, each asked
/// whether it is active. A throw or a non-boolean reads `Error` and is not
/// logged: the idle timer's own check reports it when it matters.
pub fn list_session_liveness_providers(
    registry: Option<&SessionLivenessRegistry>,
    session: &SessionIdentity,
) -> Option<Vec<ListedLivenessState>> {
    let registry = registry?;
    let identities = identities_of(session);
    let listed: Vec<ListedLivenessState> = registry
        .providers
        .iter()
        .filter(|(_, provider)| {
            identities.contains(&provider.session_id())
                || provider
                    .session_file()
                    .is_some_and(|file| identities.contains(&file))
        })
        .map(|(_, provider)| {
            let active = match provider.is_active() {
                Ok(true) => LivenessAnswer::Active,
                Ok(false) => LivenessAnswer::Inactive,
                Err(_) => LivenessAnswer::Error,
            };
            ListedLivenessState {
                name: provider.name().to_string(),
                session_id: provider.session_id().to_string(),
                session_file: provider.session_file().map(str::to_string),
                active,
                by_file: !identities.contains(&provider.session_id()),
            }
        })
        .collect();
    Some(listed)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestProvider {
        name: String,
        session_id: String,
        session_file: Option<String>,
        active: Result<bool, String>,
    }

    impl TestProvider {
        fn new(name: &str, session_id: &str, active: Result<bool, String>) -> Box<Self> {
            Box::new(Self {
                name: name.into(),
                session_id: session_id.into(),
                session_file: None,
                active,
            })
        }
    }

    impl SessionLivenessProvider for TestProvider {
        fn name(&self) -> &str {
            &self.name
        }
        fn session_id(&self) -> &str {
            &self.session_id
        }
        fn session_file(&self) -> Option<&str> {
            self.session_file.as_deref()
        }
        fn is_active(&self) -> Result<bool, String> {
            self.active.clone()
        }
    }

    fn identity(session_id: &str, session_file: Option<&str>) -> SessionIdentity {
        SessionIdentity {
            session_id: session_id.into(),
            session_file: session_file.map(str::to_string),
        }
    }

    #[test]
    fn the_registry_key_and_version_are_the_documented_contract() {
        assert_eq!(SESSION_LIVENESS_REGISTRY_KEY, "@agegr/pi-web/session-liveness/v1");
        assert_eq!(SESSION_LIVENESS_PROTOCOL_VERSION, 1);
        assert!(is_compatible_registry(1, true, true));
        assert!(!is_compatible_registry(2, true, true));
        assert!(!is_compatible_registry(1, false, true));
        assert!(!is_compatible_registry(1, true, false));
    }

    #[test]
    fn providers_are_matched_by_exact_session_id_or_file() {
        let mut registry = SessionLivenessRegistry::new();
        let mut provider = TestProvider::new("test-provider", "session-a", Ok(true));
        provider.session_file = Some("/tmp/session-a.jsonl".into());
        registry.register(provider).unwrap();

        assert!(registry.has_active_provider(&identity("session-a", None)));
        assert!(registry.has_active_provider(&identity("alias", Some("/tmp/session-a.jsonl"))));
        assert!(!registry.has_active_provider(&identity("session", None)));
        assert!(!registry.has_active_provider(&identity("session-a-suffix", None)));
    }

    #[test]
    fn each_registration_has_an_independent_idempotent_disposer() {
        let mut registry = SessionLivenessRegistry::new();
        let old = registry
            .register(TestProvider::new("reloadable", "session-reload", Ok(true)))
            .unwrap();
        let replacement = registry
            .register(TestProvider::new("reloadable", "session-reload", Ok(true)))
            .unwrap();

        registry.dispose(old);
        registry.dispose(old);
        assert!(registry.has_active_provider(&identity("session-reload", None)));

        registry.dispose(replacement);
        assert!(!registry.has_active_provider(&identity("session-reload", None)));
    }

    #[test]
    fn malformed_registrations_are_rejected() {
        let mut registry = SessionLivenessRegistry::new();
        let error = registry
            .register(TestProvider::new("invalid-provider", "", Ok(true)))
            .err()
            .unwrap();
        assert_eq!(
            error,
            "Session liveness provider sessionId must be a non-empty string"
        );
        let error = registry
            .register(TestProvider::new("  ", "session", Ok(true)))
            .err()
            .unwrap();
        assert_eq!(error, "Session liveness provider name must be a non-empty string");
        assert!(registry.is_empty());
    }

    #[test]
    fn provider_failures_preserve_the_matching_session() {
        let mut registry = SessionLivenessRegistry::new();
        registry
            .register(TestProvider::new("broken", "session-broken", Err("boom".into())))
            .unwrap();
        assert!(registry.has_active_provider(&identity("session-broken", None)));

        let mut registry = SessionLivenessRegistry::new();
        registry
            .register(TestProvider::new("idle", "session-idle", Ok(false)))
            .unwrap();
        assert!(!registry.has_active_provider(&identity("session-idle", None)));
    }

    #[test]
    fn holders_are_a_1_to_64_character_page_id() {
        assert!(is_valid_liveness_holder(Some("mvth86th-nw4hseqy")));
        assert!(is_valid_liveness_holder(Some("a")));
        assert!(!is_valid_liveness_holder(Some("")));
        assert!(!is_valid_liveness_holder(None));
        assert!(!is_valid_liveness_holder(Some("<x>")));
        assert!(!is_valid_liveness_holder(Some("has space")));
        assert!(is_valid_liveness_holder(Some(&"a".repeat(64))));
        assert!(!is_valid_liveness_holder(Some(&"a".repeat(65))));
    }

    #[test]
    fn listing_never_asks_and_state_listing_asks_without_logging() {
        let mut registry = SessionLivenessRegistry::new();
        let mut file_matched = TestProvider::new("by-file", "session-file", Err("boom".into()));
        file_matched.session_file = Some("/tmp/f.jsonl".into());
        registry.register(file_matched).unwrap();
        registry
            .register(TestProvider::new("idle", "session-idle", Ok(false)))
            .unwrap();

        let listed = list_registered_session_liveness_providers(Some(&registry)).unwrap();
        assert_eq!(listed.len(), 2);
        assert_eq!(listed[0].name, "by-file");
        assert_eq!(listed[0].session_file.as_deref(), Some("/tmp/f.jsonl"));
        assert!(list_registered_session_liveness_providers(None).is_none());

        let states =
            list_session_liveness_providers(Some(&registry), &identity("alias", Some("/tmp/f.jsonl")))
                .unwrap();
        assert_eq!(states.len(), 1);
        assert_eq!(states[0].active, LivenessAnswer::Error);
        assert!(states[0].by_file);

        let states =
            list_session_liveness_providers(Some(&registry), &identity("session-idle", None)).unwrap();
        assert_eq!(states.len(), 1);
        assert_eq!(states[0].active, LivenessAnswer::Inactive);
        assert!(!states[0].by_file);
        assert!(list_session_liveness_providers(None, &identity("x", None)).is_none());
    }

    #[test]
    fn provider_error_texts_match_the_source() {
        assert_eq!(PROVIDER_NOT_OBJECT, "Session liveness provider must be an object");
        assert_eq!(
            PROVIDER_IS_ACTIVE_NOT_FUNCTION,
            "Session liveness provider isActive must be a function"
        );
        assert_eq!(
            validate_provider_fields("n", "s", Some(" ")).unwrap_err(),
            "Session liveness provider sessionFile must be a non-empty string"
        );
        assert!(validate_provider_fields("n", "s", Some("/tmp/x")).is_ok());
    }
}

/// `registerSessionLivenessProvider`: register on the shared registry; the
/// returned token is the disposer.
pub fn register_session_liveness_provider(
    registry: &mut SessionLivenessRegistry,
    provider: Box<dyn SessionLivenessProvider>,
) -> Result<LivenessRegistration, String> {
    registry.register(provider)
}

/// `hasActiveSessionLivenessProvider`.
pub fn has_active_session_liveness_provider(
    registry: &SessionLivenessRegistry,
    session: &SessionIdentity,
) -> bool {
    registry.has_active_provider(session)
}

