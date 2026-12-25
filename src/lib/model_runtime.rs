//! Translated from pi-web `lib/model-runtime.ts`: the extension-loaded `ModelRuntime` and the shared
//! entry the read-only routes reuse.
//!
//! A `ModelRuntime` that also includes providers registered by extensions (an extension that calls
//! `registerProvider` / `createProvider` during resource loading). A bare `ModelRuntime.create()` only
//! knows built-in providers plus models.json, so extension-registered providers were invisible to the
//! provider-listing and auth routes.
//!
//! The agent dir acts as cwd so project-local extensions stay out; global package extensions always
//! load. Every call runs every extension factory, so routes that only read the runtime use
//! `getModelRuntimeWithExtensions()`. The OAuth login stream and the catalog refresh build their own:
//! `login()` and a network `refresh()` change the runtime they run on, for seconds.

use crate::lib::key_serializer::{serialize_by_key, KeySerializer};
use crate::lib::project_trust::project_trust_reload_options;

pub const MODULE: &str = "lib/model-runtime.ts";

/// `SHARED_MODEL_RUNTIME_TTL_MS`: Pi Web's own plugin changes and reloads invalidate the entry, so the
/// TTL is only a backstop for changes made outside Pi Web: `pi install` from a terminal, an edited
/// extension file. A build blocks the event loop while it imports (13 s with 11 extensions, #1465), so
/// this stays rare; `/reload` applies such a change at once.
pub const SHARED_MODEL_RUNTIME_TTL_MS: f64 = 60.0 * 60_000.0;

/// `Symbol.for("pi-web:shared-model-runtime-refresh")`, the key of the shared refresh queue.
pub const REFRESH_QUEUE_KEY: &str = "pi-web:shared-model-runtime-refresh";

/// What a project's settings say about extensions and packages.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProjectSettings {
    pub extensions: Vec<String>,
    pub packages: Vec<String>,
}

/// `hasProjectExtensionOverrides()`: whether `cwd` is trusted and declares project-local extensions or
/// packages that require a per-cwd extension load instead of reusing the shared runtime.
///
/// `has_extensions_dir` is `existsSync(join(cwd, ".pi", "extensions"))`, and `trusted` is
/// `settingsManager.isProjectTrusted()`.
pub fn has_project_extension_overrides(
    cwd: &str,
    trusted: bool,
    project: &ProjectSettings,
    has_extensions_dir: bool,
) -> bool {
    if cwd.is_empty() || !trusted {
        return false;
    }
    !project.extensions.is_empty() || !project.packages.is_empty() || has_extensions_dir
}

/// `createSettingsManagerForCwd()`: a `SettingsManager` for `cwd` honouring project trust, without
/// loading extensions or scanning skills/prompts/themes. Trusted by the folder's decision, as a
/// session's settings are (`startRpcSession()`).
///
/// TODO(untranslated): `SettingsManager.create(cwd, agentDir, { projectTrusted })` is pi's SDK and
/// needs the settings store on disk; the crate has none. `getProjectTrustStatus(cwd, agentDir)` is
/// `crate::lib::project_trust::project_trust_status()` once the caller has read the trust store
/// (`StoreRead`), which is the file-system half. The caller supplies the resulting `trusted`.
pub fn create_settings_manager_for_cwd(
    _cwd: &str,
    _agent_dir: &str,
    project_trusted: bool,
) -> SettingsManagerOptions {
    SettingsManagerOptions { project_trusted }
}

/// `getModelRuntimeForCwd()`'s decision: which runtime the folder gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuntimeSource {
    /// `getModelRuntimeWithExtensions()`: the process-shared runtime, which refreshes
    /// `models.json`, `auth.json` and `models-store.json` offline without re-importing extensions.
    Shared,
    /// `createAgentSessionServices()` with the folder's settings: its own extension load.
    /// `reload_trust` is `projectTrustReloadOptions(cwd, agentDir)` — `Some(true)` makes the SDK's
    /// resolver answer `get(cwd) === true`; `None` passes no `resourceLoaderReloadOptions`.
    Project { reload_trust: Option<bool> },
}

/// `getModelRuntimeForCwd()`: folders without trusted project extensions/packages reuse the
/// process-shared runtime; a folder that declares them gets its own extension load, with the trust
/// reload options when the folder has resources that require trust.
///
/// `requires_trust_resources` is `hasTrustRequiringProjectResources(cwd)`.
pub fn runtime_for_cwd(
    cwd: &str,
    trusted: bool,
    project: &ProjectSettings,
    has_extensions_dir: bool,
    requires_trust_resources: bool,
) -> RuntimeSource {
    if !has_project_extension_overrides(cwd, trusted, project, has_extensions_dir) {
        return RuntimeSource::Shared;
    }
    RuntimeSource::Project {
        reload_trust: project_trust_reload_options(!cwd.is_empty(), requires_trust_resources),
    }
}

/// The options `createSettingsManagerForCwd()` passes to pi.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SettingsManagerOptions {
    pub project_trusted: bool,
}

/// `SettingsManager`'s device-id half, as `createLoginOptions()` uses it.
pub trait LoginSettings {
    /// `settingsManager.getOrCreateDeviceId()`: this installation's device id, created on first use.
    fn get_or_create_device_id(&self) -> String;
    /// `settingsManager.flush()`: waits for the first write.
    fn flush(&self) -> Result<(), String>;
}

/// `createLoginOptions()`'s answer.
///
/// The options pi's TUI passes to `ModelRuntime.login()`. Sign in with ChatGPT (the `openai`
/// provider's OAuth) refuses to start without this installation's device ID; pi creates it on first
/// use and keeps it as `deviceId` in the global settings.json, so the TUI and Pi Web sign in as the
/// same host. `flush` waits for that first write.
pub struct LoginOptions<'a> {
    pub get_device_id: Box<dyn Fn() -> String + 'a>,
    pub flush: Box<dyn Fn() -> Result<(), String> + 'a>,
}

/// `createLoginOptions()`.
pub fn create_login_options(settings: &dyn LoginSettings) -> LoginOptions<'_> {
    LoginOptions {
        get_device_id: Box::new(move || settings.get_or_create_device_id()),
        flush: Box::new(move || settings.flush()),
    }
}

/// `SharedModelRuntime`: one extension-loaded runtime per agent dir, while it is being built and after.
#[derive(Clone, Debug, PartialEq)]
pub struct SharedModelRuntime {
    pub agent_dir: String,
    /// This entry's refresh queue, so a refresh stuck in an extension holds no later entry.
    pub queue_key: String,
    /// `Infinity` while the runtime is being built, so every caller joins that build.
    pub expires_at: f64,
}

/// `globalThis.__piWebSharedModelRuntime`: the entry the routes share.
///
/// One extension-loaded runtime per agent dir, shared by the routes that only read it: the provider
/// lists, the Models switches, the logout and API-key provider lookups and MCP Test's provider token
/// (#1226).
///
/// Building one runs every extension, and the SDK keeps its extension factory cache for one cwd only,
/// so a build at the agent dir after a session's build at its project re-imports every extension and
/// blocks the event loop while it does. Only the extension registrations are reused: each call
/// refreshes the runtime offline, which reads models.json, auth.json and models-store.json again, so
/// auth status is as fresh as a new runtime's. Extensions changed outside Pi Web show once the entry
/// expires; Pi Web's own plugin changes and reloads call `invalidate_model_runtime_with_extensions()`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SharedModelRuntimeState {
    pub entry: Option<SharedModelRuntime>,
}

impl SharedModelRuntimeState {
    pub fn new() -> Self {
        Self::default()
    }

    /// The entry to use for `agent_dir`: the shared one while it is fresh, else a new build.
    ///
    /// `build` is `createModelRuntimeWithExtensions()` and `queue_key` is
    /// `` `${agentDir}\0${randomUUID()}` ``.
    pub fn entry_for(&mut self, agent_dir: &str, now: f64, queue_key: &str) -> &SharedModelRuntime {
        let fresh = self
            .entry
            .as_ref()
            .is_some_and(|entry| entry.agent_dir == agent_dir && entry.expires_at > now);
        if !fresh {
            self.entry = Some(SharedModelRuntime {
                agent_dir: agent_dir.to_string(),
                queue_key: queue_key.to_string(),
                // A refresh runs extension providers' refreshModels(), which the SDK awaits with no
                // timeout: one stuck there blocks only this entry's queue, and the entry after an
                // invalidation starts its own.
                expires_at: f64::INFINITY,
            });
        }
        self.entry.as_ref().expect("an entry was just set")
    }

    /// `entry.runtime.then(() => { entry.expiresAt = Date.now() + TTL })`.
    pub fn build_finished(&mut self, agent_dir: &str, queue_key: &str, now: f64) {
        if let Some(entry) = self.entry.as_mut() {
            if entry.agent_dir == agent_dir && entry.queue_key == queue_key {
                entry.expires_at = now + SHARED_MODEL_RUNTIME_TTL_MS;
            }
        }
    }

    /// The rejection half of `entry.runtime.then(...)`: a failed build is not kept, the next caller
    /// tries again.
    pub fn build_failed(&mut self, agent_dir: &str, queue_key: &str) {
        let failed = self
            .entry
            .as_ref()
            .is_some_and(|entry| entry.agent_dir == agent_dir && entry.queue_key == queue_key);
        if failed {
            self.entry = None;
        }
    }

    /// `invalidateModelRuntimeWithExtensions()`: build the shared runtime again on its next use, after
    /// the extension set may have changed.
    pub fn invalidate(&mut self) {
        self.entry = None;
    }

    /// The refresh `getModelRuntimeWithExtensions()` runs before handing the runtime out: one refresh at
    /// a time, each started after its caller asked.
    ///
    /// When two overlap, the SDK keeps only the later availability pass, and the earlier caller
    /// returned the auth status from before both: a key saved a moment ago still read as missing. So
    /// the refresh is serialized on the entry's queue key.
    pub fn serialize_refresh(
        serializer: &mut KeySerializer,
        queue_key: &str,
        refresh: &dyn Fn() -> Result<(), String>,
    ) -> u64 {
        let ticket = serialize_by_key(serializer, REFRESH_QUEUE_KEY, queue_key);
        let _ = refresh();
        ticket
    }
}

/// The process-wide entry the source keeps on `globalThis`.
static SHARED_MODEL_RUNTIME: std::sync::Mutex<SharedModelRuntimeState> =
    std::sync::Mutex::new(SharedModelRuntimeState { entry: None });

/// `getModelRuntimeWithExtensions()`'s entry lookup against the process-wide state.
///
/// The source awaits `entry.runtime` outside the queue: a build stuck in an extension factory (the SDK
/// awaits each one with no timeout) would otherwise hold every later call, even after invalidation.
///
/// TODO(untranslated): `createAgentSessionServices()`, `createModelRuntimeWithExtensions()`,
/// `rememberProviderModels()`, `runtime.refresh({ allowNetwork: false })` and `randomUUID()` are pi's
/// SDK and `node:crypto`; the crate has no async runtime, no extension host and no file system here.
/// The caller builds the runtime and reports back with `build_finished()` / `build_failed()`; which
/// runtime a folder gets is `runtime_for_cwd()`, and the refresh queue is `serialize_refresh()`.
pub fn shared_model_runtime_entry(
    agent_dir: &str,
    now: f64,
    queue_key: &str,
) -> SharedModelRuntime {
    let mut state = SHARED_MODEL_RUNTIME
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    state.entry_for(agent_dir, now, queue_key).clone()
}

/// `invalidateModelRuntimeWithExtensions()`.
pub fn invalidate_model_runtime_with_extensions() {
    let mut state = SHARED_MODEL_RUNTIME
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    state.invalidate();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(device_id: &'static str) -> impl LoginSettings {
        struct Fixed(&'static str);
        impl LoginSettings for Fixed {
            fn get_or_create_device_id(&self) -> String {
                self.0.to_string()
            }
            fn flush(&self) -> Result<(), String> {
                Ok(())
            }
        }
        Fixed(device_id)
    }

    #[test]
    fn a_project_needs_trust_and_its_own_extensions() {
        let project = ProjectSettings::default();
        assert!(!has_project_extension_overrides(
            "/work", true, &project, false
        ));
        // Untrusted, or no folder: never.
        let project = ProjectSettings {
            extensions: vec!["ext.ts".to_string()],
            ..ProjectSettings::default()
        };
        assert!(!has_project_extension_overrides(
            "/work", false, &project, false
        ));
        assert!(!has_project_extension_overrides("", true, &project, false));
        // Any of the three makes it a per-cwd load.
        assert!(has_project_extension_overrides(
            "/work", true, &project, false
        ));
        let packages = ProjectSettings {
            packages: vec!["npm:acme".to_string()],
            ..ProjectSettings::default()
        };
        assert!(has_project_extension_overrides(
            "/work", true, &packages, false
        ));
        assert!(has_project_extension_overrides(
            "/work",
            true,
            &ProjectSettings::default(),
            true
        ));
    }

    #[test]
    fn a_settings_manager_is_built_with_the_folders_trust() {
        assert_eq!(
            create_settings_manager_for_cwd("/work", "/home/me/.pi", true),
            SettingsManagerOptions {
                project_trusted: true
            }
        );
        assert!(!create_settings_manager_for_cwd("/work", "/home/me/.pi", false).project_trusted);
    }

    #[test]
    fn the_login_options_read_the_device_id_when_asked() {
        let settings = settings("device-1");
        let options = create_login_options(&settings);
        assert_eq!((options.get_device_id)(), "device-1");
        assert_eq!((options.flush)(), Ok(()));
    }

    #[test]
    fn a_shared_entry_is_reused_until_it_expires_or_the_folder_changes() {
        let mut state = SharedModelRuntimeState::new();
        let entry = state.entry_for("/home/me/.pi", 0.0, "queue-1").clone();
        assert_eq!(entry.expires_at, f64::INFINITY, "still being built");
        // While it is being built every caller joins that build.
        assert_eq!(state.entry_for("/home/me/.pi", 0.0, "queue-2"), &entry);
        state.build_finished("/home/me/.pi", "queue-1", 0.0);
        let built = state.entry_for("/home/me/.pi", 0.0, "queue-3").clone();
        assert_eq!(built.queue_key, "queue-1");
        assert_eq!(built.expires_at, SHARED_MODEL_RUNTIME_TTL_MS);
        // Past the TTL, or in another agent dir: a new entry.
        let next = state
            .entry_for("/home/me/.pi", SHARED_MODEL_RUNTIME_TTL_MS, "queue-4")
            .clone();
        assert_eq!(next.queue_key, "queue-4");
        let other = state.entry_for("/other/.pi", 0.0, "queue-5").clone();
        assert_eq!(other.agent_dir, "/other/.pi");
    }

    #[test]
    fn a_failed_build_is_not_kept() {
        let mut state = SharedModelRuntimeState::new();
        state.entry_for("/a", 0.0, "queue-1");
        // A build that is not this entry's leaves it alone.
        state.build_failed("/a", "queue-other");
        assert!(state.entry.is_some());
        state.build_failed("/a", "queue-1");
        assert!(state.entry.is_none());
        // And the next caller builds again.
        assert_eq!(state.entry_for("/a", 0.0, "queue-2").queue_key, "queue-2");
    }

    #[test]
    fn the_entry_is_invalidated_on_demand() {
        invalidate_model_runtime_with_extensions();
        let entry = shared_model_runtime_entry("/a", 0.0, "queue-1");
        assert_eq!(entry.queue_key, "queue-1");
        invalidate_model_runtime_with_extensions();
        assert_eq!(
            shared_model_runtime_entry("/a", 0.0, "queue-2").queue_key,
            "queue-2"
        );
        assert_eq!(REFRESH_QUEUE_KEY, "pi-web:shared-model-runtime-refresh");
        assert_eq!(SHARED_MODEL_RUNTIME_TTL_MS, 3_600_000.0);
    }

    #[test]
    fn a_refresh_is_serialized_on_the_entrys_queue() {
        let mut serializer = KeySerializer::default();
        let first =
            SharedModelRuntimeState::serialize_refresh(&mut serializer, "queue-1", &|| Ok(()));
        let second =
            SharedModelRuntimeState::serialize_refresh(&mut serializer, "queue-1", &|| Ok(()));
        assert!(second > first, "the second refresh runs after the first");
        let other =
            SharedModelRuntimeState::serialize_refresh(&mut serializer, "queue-2", &|| Ok(()));
        assert!(other > second);
    }
}

#[cfg(test)]
mod model_runtime_depth_tests {
    //! `getModelRuntimeForCwd()`'s decision (`runtime_for_cwd()`): the shared runtime unless the
    //! folder is trusted and declares its own extensions or packages, and the trust reload options
    //! it then gets.
    use super::*;

    fn project(extensions: &[&str], packages: &[&str]) -> ProjectSettings {
        ProjectSettings {
            extensions: extensions.iter().map(|value| value.to_string()).collect(),
            packages: packages.iter().map(|value| value.to_string()).collect(),
        }
    }

    #[test]
    fn a_folder_without_its_own_extensions_reuses_the_shared_runtime() {
        // `!cwd || !settingsManager.isProjectTrusted()`: never a per-cwd load.
        assert_eq!(
            runtime_for_cwd("", true, &project(&["ext.ts"], &[]), true, true),
            RuntimeSource::Shared
        );
        assert_eq!(
            runtime_for_cwd("/work", false, &project(&["ext.ts"], &[]), true, true),
            RuntimeSource::Shared
        );
        assert_eq!(
            runtime_for_cwd("/work", true, &ProjectSettings::default(), false, true),
            RuntimeSource::Shared
        );
    }

    #[test]
    fn a_trusted_folder_with_its_own_extensions_builds_its_own() {
        // A declared extension, a declared package, or a `.pi/extensions` directory.
        for (project, has_dir) in [
            (project(&["ext.ts"], &[]), false),
            (project(&[], &["npm:acme"]), false),
            (ProjectSettings::default(), true),
        ] {
            assert_eq!(
                runtime_for_cwd("/work", true, &project, has_dir, false),
                RuntimeSource::Project { reload_trust: None }
            );
        }
    }

    #[test]
    fn the_trust_reload_options_follow_the_folder_resources() {
        // `projectTrustReloadOptions(cwd, agentDir)`: undefined without a cwd or without
        // trust-requiring resources, else the resolver answering `get(cwd) === true`.
        assert_eq!(
            runtime_for_cwd("/work", true, &project(&["ext.ts"], &[]), false, true),
            RuntimeSource::Project {
                reload_trust: Some(true)
            }
        );
        assert_eq!(
            runtime_for_cwd("/work", true, &project(&["ext.ts"], &[]), false, false),
            RuntimeSource::Project { reload_trust: None }
        );
    }

    #[test]
    fn the_shared_entry_is_one_per_process_and_agent_dir() {
        // `entry.agentDir !== agentDir`: another folder's entry is not reused.
        let mut state = SharedModelRuntimeState::new();
        let entry = state.entry_for("/a/.pi", 10.0, "queue-1").clone();
        assert_eq!(entry.expires_at, f64::INFINITY);
        assert_eq!(
            state.entry_for("/b/.pi", 10.0, "queue-2").agent_dir,
            "/b/.pi"
        );
        // `build_finished` extends only the entry it belongs to.
        let mut state = SharedModelRuntimeState::new();
        state.entry_for("/a/.pi", 10.0, "queue-1");
        state.build_finished("/a/.pi", "queue-1", 10.0);
        assert_eq!(
            state.entry.as_ref().unwrap().expires_at,
            10.0 + SHARED_MODEL_RUNTIME_TTL_MS
        );
        // `expiresAt <= Date.now()`: at the deadline the entry is replaced.
        assert_eq!(
            state
                .entry_for("/a/.pi", 10.0 + SHARED_MODEL_RUNTIME_TTL_MS, "queue-2")
                .queue_key,
            "queue-2"
        );
    }
}
