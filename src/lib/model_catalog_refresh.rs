//! Translated from pi-web `lib/model-catalog-refresh.ts`: the on-demand refresh of pi's remote provider
//! catalogs, behind the Models panel's refresh button.
//!
//! pi's built-in model lists are generated when the SDK is built and pi-web pins one SDK version, so a
//! model a provider ships after that release stays invisible until pi-web itself publishes a new
//! version (#914: Kimi for Coding's K2.8). The SDK already carries the missing half: every built-in
//! provider is wrapped in a pi.dev catalog overlay that `ModelRuntime.refresh()` fetches and persists to
//! `~/.pi/agent/models-store.json`, keyed by provider. Restoring that overlay needs no network, which is
//! why "run the pi CLI once" was the known workaround — the CLI refreshes with the network on, and every
//! pi-web request then reads what the CLI left behind. pi-web's own refresh paths ask for the offline
//! half only (`createAgentSessionServices()`, `set_model` in `lib/rpc-manager.ts` and the shared
//! runtime's per-call refresh in `lib/model-runtime.ts` pass `allowNetwork: false`; `lib/provider-usage.ts`
//! skips the refresh with `refreshOnCreate: false`), so pi-web never filled that file itself.
//!
//! This runs the network pass in pi-web. It only has to write `models-store.json`: the overlay reaches
//! the UI through the ordinary `/api/models` load, which builds a fresh runtime, and the
//! `/api/models/enabled` load, which refreshes the shared runtime offline; both restore the store.
//!
//! Deliberately never on an unrelated request's path. A pass fetches a catalog per authenticated
//! provider, and a save must not wait on a slow catalog — the same reason
//! `/api/auth/api-key/[provider]` stores the credential itself instead of going through
//! `ModelRuntime.login()`.

use crate::lib::models_cache::invalidate_models_cache;

pub const MODULE: &str = "lib/model-catalog-refresh.ts";

/// Bounded like the background refresh the CLI starts in RPC mode.
pub const CATALOG_REFRESH_TIMEOUT_MS: u64 = 15_000;

/// `CatalogModel`: the parts of a model that decide whether the Models panel has something new to show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogModel {
    pub id: String,
    pub name: String,
    pub provider: String,
}

/// `CatalogRefreshResult.reason`: set when the pass could not run at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CatalogRefreshReason {
    /// `PI_OFFLINE` is set.
    Offline,
    /// The runtime could not be built.
    Runtime,
}

impl CatalogRefreshReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Offline => "offline",
            Self::Runtime => "runtime",
        }
    }
}

/// `CatalogRefreshResult`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogRefreshResult {
    /// Every provider either refreshed or was skipped cleanly — nothing failed or was aborted.
    pub completed: bool,
    /// The visible model list moved, so cached `/api/models` payloads were dropped.
    pub changed: bool,
    pub reason: Option<CatalogRefreshReason>,
}

/// `CatalogRefreshOptions`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CatalogRefreshOptions {
    /// Restrict the pass to these provider ids. `None` means every refreshable provider.
    pub providers: Option<Vec<String>>,
    /// `AbortSignal` is the caller's; a host folds it into `refresh_model_catalogs()`'s `aborted`.
    pub has_signal: bool,
}

/// What `runtime.refresh()` answered.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CatalogRefreshOutcome {
    pub aborted: bool,
    /// `result.errors.size`.
    pub error_count: usize,
}

/// The `ModelRuntime` half of a pass.
///
/// TODO(untranslated): `createModelRuntimeWithExtensions()` (`lib/model-runtime.ts`) and
/// `runtime.refresh({ providers, force, signal })`, which fetches and persists the pi.dev catalog
/// overlays, are pi's SDK; the crate has no async runtime and no network. A host supplies both.
pub trait CatalogRefreshRuntime {
    /// `runtime.getModels()`.
    fn models(&self) -> Vec<CatalogModel>;
    /// `runtime.refresh()`.
    fn refresh(
        &self,
        providers: Option<&[String]>,
        force: bool,
        aborted: bool,
    ) -> Result<CatalogRefreshOutcome, String>;
}

/// Compare catalogs by what the model list actually exposes.
///
/// A successful revalidation rewrites `checkedAt` and `etag` in the store on every pass, so comparing
/// stored bytes would report a change each time.
pub fn model_catalog_signature(models: &[CatalogModel]) -> String {
    let mut lines: Vec<String> = models
        .iter()
        .map(|model| format!("{}\u{0}{}\u{0}{}", model.provider, model.id, model.name))
        .collect();
    lines.sort();
    lines.join("\n")
}

/// `AbortSignal.any([options.signal, AbortSignal.timeout(CATALOG_REFRESH_TIMEOUT_MS)])`: the pass
/// stops when the caller's signal or the 15 s limit fires.
pub fn pass_aborted(caller_aborted: bool, timeout_fired: bool) -> bool {
    caller_aborted || timeout_fired
}

/// Fetch the remote catalogs once and persist them.
///
/// `refresh()` is called without `allowNetwork` so the runtime applies its own `PI_OFFLINE` rule
/// instead of pi-web overriding it, and always with `force: true`: someone who pressed the button is
/// asking past the SDK's four-hour freshness window, which is the whole point of a manual refresh.
/// Never rejects — a provider that cannot be reached is reported, not thrown.
///
/// `offline` is `isPiOffline()`, `create_runtime` is `createModelRuntimeWithExtensions()`, and
/// `aborted` is whether the caller's signal or the 15 s timeout has fired.
pub fn refresh_model_catalogs(
    options: &CatalogRefreshOptions,
    offline: bool,
    create_runtime: &dyn Fn() -> Result<Box<dyn CatalogRefreshRuntime>, ()>,
    aborted: bool,
) -> CatalogRefreshResult {
    if offline {
        return CatalogRefreshResult {
            completed: false,
            changed: false,
            reason: Some(CatalogRefreshReason::Offline),
        };
    }
    let runtime = match create_runtime() {
        Ok(runtime) => runtime,
        Err(()) => {
            return CatalogRefreshResult {
                completed: false,
                changed: false,
                reason: Some(CatalogRefreshReason::Runtime),
            }
        }
    };
    // `createAgentSessionServices()` has already restored the stored overlay, so this is exactly the
    // list the panel is showing right now.
    let before = model_catalog_signature(&runtime.models());
    let completed = match runtime.refresh(options.providers.as_deref(), true, aborted) {
        Ok(outcome) => !outcome.aborted && outcome.error_count == 0,
        Err(_) => false,
    };
    // A pass that failed for one provider can still have persisted another's catalog, so compare
    // regardless of the outcome.
    let changed = model_catalog_signature(&runtime.models()) != before;
    if changed {
        invalidate_models_cache();
    }
    CatalogRefreshResult {
        completed,
        changed,
        reason: None,
    }
}

/// A pass that is running, so a second caller joins it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CatalogRefreshPasses {
    pub passes: Vec<(String, u64)>,
    next_id: u64,
}

impl CatalogRefreshPasses {
    pub fn new() -> Self {
        Self::default()
    }

    /// `options.providers ? [...options.providers].sort().join(",") : ""`.
    pub fn key_for(providers: Option<&[String]>) -> String {
        match providers {
            Some(providers) => {
                let mut sorted: Vec<&str> =
                    providers.iter().map(|provider| provider.as_str()).collect();
                sorted.sort();
                sorted.join(",")
            }
            None => String::new(),
        }
    }

    /// Run a pass, or join the one already running for the same providers: a double-click, or two
    /// browser tabs on the same panel, must not start two passes racing over the same store file.
    /// Passes for different providers are independent, so they are keyed rather than globally
    /// serialized.
    ///
    /// The answer is the pass's handle and whether this caller started it.
    pub fn begin(&mut self, key: &str) -> (u64, bool) {
        if let Some((_, id)) = self.passes.iter().find(|(name, _)| name == key) {
            return (*id, false);
        }
        self.next_id += 1;
        let id = self.next_id;
        self.passes.push((key.to_string(), id));
        (id, true)
    }

    /// `.finally()`: the pass stops being running, unless a newer one replaced it.
    pub fn finish(&mut self, key: &str, id: u64) {
        self.passes
            .retain(|(name, current)| !(name == key && *current == id));
    }

    pub fn is_running(&self, key: &str) -> bool {
        self.passes.iter().any(|(name, _)| name == key)
    }
}

/// `globalThis.__piModelCatalogRefreshPasses`.
static CATALOG_REFRESH_PASSES: std::sync::Mutex<CatalogRefreshPasses> =
    std::sync::Mutex::new(CatalogRefreshPasses {
        passes: Vec::new(),
        next_id: 0,
    });

/// `shareModelCatalogRefresh()`'s registry: the process-wide passes.
///
/// TODO(untranslated): the source returns a `Promise` and its `finally()` runs on the event loop; the
/// crate has no async runtime. A host calls `begin()` with the pass it starts, runs
/// `refresh_model_catalogs()`, then `finish()`.
pub fn share_catalog_refresh_begin(providers: Option<&[String]>) -> (String, u64, bool) {
    let key = CatalogRefreshPasses::key_for(providers);
    let mut passes = CATALOG_REFRESH_PASSES
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let (id, started) = passes.begin(&key);
    (key, id, started)
}

/// `share_catalog_refresh_begin()`'s other half.
pub fn share_catalog_refresh_finish(key: &str, id: u64) {
    let mut passes = CATALOG_REFRESH_PASSES
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    passes.finish(key, id);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn model(provider: &str, id: &str, name: &str) -> CatalogModel {
        CatalogModel {
            id: id.to_string(),
            name: name.to_string(),
            provider: provider.to_string(),
        }
    }

    /// The models and the recorded refresh calls, shared with the test so it can look at them after
    /// the pass.
    type Shared<T> = std::rc::Rc<RefCell<T>>;

    /// A runtime whose catalog gains `new_model` when it refreshes, as the store would.
    struct FakeRuntime {
        models: Shared<Vec<CatalogModel>>,
        new_model: Option<CatalogModel>,
        outcome: Result<CatalogRefreshOutcome, String>,
        refreshes: Shared<Vec<(Option<Vec<String>>, bool, bool)>>,
    }

    impl FakeRuntime {
        fn new(models: Vec<CatalogModel>, outcome: Result<CatalogRefreshOutcome, String>) -> Self {
            Self {
                models: std::rc::Rc::new(RefCell::new(models)),
                new_model: None,
                outcome,
                refreshes: std::rc::Rc::new(RefCell::new(Vec::new())),
            }
        }

        fn gaining(mut self, model: CatalogModel) -> Self {
            self.new_model = Some(model);
            self
        }

        /// A second runtime on the same model list, which the pass gets.
        fn runtime(&self) -> Self {
            Self {
                models: self.models.clone(),
                new_model: self.new_model.clone(),
                outcome: self.outcome.clone(),
                refreshes: self.refreshes.clone(),
            }
        }
    }

    impl CatalogRefreshRuntime for FakeRuntime {
        fn models(&self) -> Vec<CatalogModel> {
            self.models.borrow().clone()
        }

        fn refresh(
            &self,
            providers: Option<&[String]>,
            force: bool,
            aborted: bool,
        ) -> Result<CatalogRefreshOutcome, String> {
            self.refreshes.borrow_mut().push((
                providers.map(|providers| providers.to_vec()),
                force,
                aborted,
            ));
            if let Some(model) = &self.new_model {
                self.models.borrow_mut().push(model.clone());
            }
            // The SDK's own answer when the signal fired before the pass started.
            match &self.outcome {
                Ok(outcome) if aborted => Ok(CatalogRefreshOutcome {
                    aborted: true,
                    ..*outcome
                }),
                other => other.clone(),
            }
        }
    }

    fn ok() -> Result<CatalogRefreshOutcome, String> {
        Ok(CatalogRefreshOutcome::default())
    }

    #[test]
    fn a_signature_compares_what_the_list_exposes() {
        let models = vec![model("acme", "b", "B"), model("acme", "a", "A")];
        assert_eq!(
            model_catalog_signature(&models),
            "acme\u{0}a\u{0}A\nacme\u{0}b\u{0}B",
            "sorted, so the order does not matter"
        );
        let reversed = vec![model("acme", "a", "A"), model("acme", "b", "B")];
        assert_eq!(
            model_catalog_signature(&models),
            model_catalog_signature(&reversed)
        );
        assert_eq!(model_catalog_signature(&[]), "");
        assert_ne!(
            model_catalog_signature(&models),
            model_catalog_signature(&[model("acme", "a", "A"), model("acme", "b", "B2")])
        );
    }

    #[test]
    fn an_offline_pass_does_not_run() {
        let result = refresh_model_catalogs(
            &CatalogRefreshOptions::default(),
            true,
            &|| panic!("no runtime is built offline"),
            false,
        );
        assert_eq!(
            result,
            CatalogRefreshResult {
                completed: false,
                changed: false,
                reason: Some(CatalogRefreshReason::Offline)
            }
        );
        assert_eq!(result.reason.map(|reason| reason.as_str()), Some("offline"));
    }

    #[test]
    fn a_runtime_that_cannot_be_built_is_reported() {
        let result =
            refresh_model_catalogs(&CatalogRefreshOptions::default(), false, &|| Err(()), false);
        assert_eq!(result.reason, Some(CatalogRefreshReason::Runtime));
        assert!(!result.completed);
        assert!(!result.changed);
        assert_eq!(result.reason.map(|reason| reason.as_str()), Some("runtime"));
    }

    #[test]
    fn a_pass_refreshes_with_force_and_reports_what_moved() {
        let runtime = FakeRuntime::new(vec![model("acme", "fast", "Fast")], ok())
            .gaining(model("acme", "slow", "Slow"));
        let result = refresh_model_catalogs(
            &CatalogRefreshOptions::default(),
            false,
            &|| Ok(Box::new(runtime.runtime())),
            false,
        );
        assert!(result.completed);
        assert!(result.changed, "the new model reached the list");
        assert_eq!(result.reason, None);
    }

    #[test]
    fn a_pass_passes_its_providers_through_and_always_forces() {
        let runtime = FakeRuntime::new(Vec::new(), ok());
        let options = CatalogRefreshOptions {
            providers: Some(vec!["acme".to_string()]),
            has_signal: true,
        };
        refresh_model_catalogs(&options, false, &|| Ok(Box::new(runtime.runtime())), false);
        assert_eq!(
            runtime.refreshes.borrow().as_slice(),
            &[(Some(vec!["acme".to_string()]), true, false)],
            "the providers are passed, `force` is always true, and the signal was not fired"
        );
        // A pass over every provider passes nothing.
        refresh_model_catalogs(
            &CatalogRefreshOptions::default(),
            false,
            &|| Ok(Box::new(runtime.runtime())),
            true,
        );
        assert_eq!(runtime.refreshes.borrow().as_slice()[1], (None, true, true));
    }

    #[test]
    fn a_pass_that_failed_or_was_aborted_is_not_completed() {
        for (outcome, aborted) in [
            (
                Ok(CatalogRefreshOutcome {
                    aborted: false,
                    error_count: 1,
                }),
                false,
            ),
            (
                Ok(CatalogRefreshOutcome {
                    aborted: true,
                    error_count: 0,
                }),
                false,
            ),
            (Err("network down".to_string()), false),
            (Ok(CatalogRefreshOutcome::default()), true),
        ] {
            let runtime = FakeRuntime::new(Vec::new(), outcome.clone());
            let result = refresh_model_catalogs(
                &CatalogRefreshOptions::default(),
                false,
                &|| Ok(Box::new(runtime.runtime())),
                aborted,
            );
            assert!(!result.completed, "{outcome:?} {aborted}");
            assert_eq!(result.reason, None, "the pass did run");
        }
        // A pass that failed for one provider still reports another's catalog change.
        let runtime = FakeRuntime::new(
            Vec::new(),
            Ok(CatalogRefreshOutcome {
                aborted: false,
                error_count: 1,
            }),
        )
        .gaining(model("acme", "fast", "Fast"));
        let result = refresh_model_catalogs(
            &CatalogRefreshOptions::default(),
            false,
            &|| Ok(Box::new(runtime.runtime())),
            false,
        );
        assert!(!result.completed);
        assert!(result.changed);
    }

    #[test]
    fn a_second_caller_joins_the_running_pass() {
        let mut passes = CatalogRefreshPasses::new();
        let key = CatalogRefreshPasses::key_for(Some(&["other".to_string(), "acme".to_string()]));
        assert_eq!(key, "acme,other", "the key is sorted");
        assert_eq!(CatalogRefreshPasses::key_for(None), "");
        let (id, started) = passes.begin(&key);
        assert!(started);
        assert!(passes.is_running(&key));
        // A second viewer joins it instead of starting a second pass.
        let (joined, started) = passes.begin(&key);
        assert_eq!(joined, id);
        assert!(!started);
        // Another provider's pass is independent.
        let (other, started) = passes.begin("");
        assert!(started);
        assert_ne!(other, id);
        // Only the current pass clears the key.
        passes.finish(&key, id + 100);
        assert!(passes.is_running(&key));
        passes.finish(&key, id);
        assert!(!passes.is_running(&key));
        assert!(passes.is_running(""));
    }

    #[test]
    fn the_shared_registry_is_the_process_wide_one() {
        let (key, id, started) = share_catalog_refresh_begin(Some(&["acme".to_string()]));
        assert!(started);
        let (joined, joined_id, joined_started) =
            share_catalog_refresh_begin(Some(&["acme".to_string()]));
        assert_eq!(joined, key);
        assert_eq!(joined_id, id);
        assert!(!joined_started);
        share_catalog_refresh_finish(&key, id);
        let (_, again, started) = share_catalog_refresh_begin(Some(&["acme".to_string()]));
        assert!(started, "the pass is gone");
        assert_ne!(again, id);
        share_catalog_refresh_finish(&key, again);
        assert_eq!(CATALOG_REFRESH_TIMEOUT_MS, 15_000);
    }
}

#[cfg(test)]
mod model_catalog_refresh_depth_tests {
    //! `modelCatalogSignature()` and `refreshModelCatalogs()` from the source's body: a pass that
    //! joins the one under way, the reasons a pass cannot run, and a change measured by the
    //! signature rather than the stored bytes.
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    fn model(provider: &str, id: &str, name: &str) -> CatalogModel {
        CatalogModel {
            id: id.to_string(),
            name: name.to_string(),
            provider: provider.to_string(),
        }
    }

    struct Fake {
        models: Rc<RefCell<Vec<CatalogModel>>>,
        added: Vec<CatalogModel>,
        outcome: Result<CatalogRefreshOutcome, String>,
        calls: Rc<RefCell<Vec<(Option<Vec<String>>, bool, bool)>>>,
    }

    impl Default for Fake { fn default() -> Self { Self { models: Rc::new(RefCell::new(Vec::new())), added: Vec::new(), outcome: Err(String::new()), calls: Rc::new(RefCell::new(Vec::new())) } } }

    impl Fake {
        fn new(models: Vec<CatalogModel>, outcome: Result<CatalogRefreshOutcome, String>) -> Self {
            Self {
                models: Rc::new(RefCell::new(models)),
                added: Vec::new(),
                outcome,
                calls: Rc::new(RefCell::new(Vec::new())),
            }
        }

        fn gaining(mut self, model: CatalogModel) -> Self {
            self.added.push(model);
            self
        }

        fn boxed(&self) -> Box<dyn CatalogRefreshRuntime> {
            Box::new(Handle {
                models: self.models.clone(),
                added: self.added.clone(),
                outcome: self.outcome.clone(),
                calls: self.calls.clone(),
            })
        }
    }

    struct Handle {
        models: Rc<RefCell<Vec<CatalogModel>>>,
        added: Vec<CatalogModel>,
        outcome: Result<CatalogRefreshOutcome, String>,
        calls: Rc<RefCell<Vec<(Option<Vec<String>>, bool, bool)>>>,
    }

    impl CatalogRefreshRuntime for Handle {
        fn models(&self) -> Vec<CatalogModel> {
            self.models.borrow().clone()
        }

        fn refresh(
            &self,
            providers: Option<&[String]>,
            force: bool,
            aborted: bool,
        ) -> Result<CatalogRefreshOutcome, String> {
            self.calls.borrow_mut().push((
                providers.map(|providers| providers.to_vec()),
                force,
                aborted,
            ));
            for model in &self.added {
                self.models.borrow_mut().push(model.clone());
            }
            self.outcome.clone()
        }
    }

    #[test]
    fn the_signature_is_the_exposed_fields_sorted() {
        // `${provider}\0${id}\0${name}`, sorted, joined by "\n": stored `checkedAt` / `etag` never
        // enter it.
        let a = model("acme", "fast", "Fast");
        let b = model("acme", "slow", "Slow");
        assert_eq!(
            model_catalog_signature(&[a.clone(), b.clone()]),
            "acme\u{0}fast\u{0}Fast\nacme\u{0}slow\u{0}Slow"
        );
        assert_eq!(
            model_catalog_signature(&[a.clone(), b.clone()]),
            model_catalog_signature(&[b, a.clone()]),
            "order does not matter"
        );
        assert_ne!(
            model_catalog_signature(&[a.clone()]),
            model_catalog_signature(&[model("acme", "fast", "Faster")]),
            "a renamed model is a change"
        );
        assert_eq!(model_catalog_signature(&[]), "");
    }

    #[test]
    fn an_offline_or_unbuildable_pass_never_runs() {
        let options = CatalogRefreshOptions::default();
        let result = refresh_model_catalogs(&options, true, &|| panic!("no runtime"), false);
        assert_eq!(
            result,
            CatalogRefreshResult {
                completed: false,
                changed: false,
                reason: Some(CatalogRefreshReason::Offline),
            }
        );
        let result = refresh_model_catalogs(&options, false, &|| Err(()), false);
        assert_eq!(
            result.reason,
            Some(CatalogRefreshReason::Runtime),
            "the runtime could not be built"
        );
        assert_eq!(result.reason.unwrap().as_str(), "runtime");
        assert_eq!(CatalogRefreshReason::Offline.as_str(), "offline");
    }

    #[test]
    fn the_pass_forces_the_refresh_and_reports_a_change_it_persisted() {
        let fake = Fake::new(
            vec![model("acme", "fast", "Fast")],
            Ok(CatalogRefreshOutcome::default()),
        )
        .gaining(model("acme", "slow", "Slow"));
        let options = CatalogRefreshOptions {
            providers: Some(vec!["acme".to_string()]),
            has_signal: false,
        };
        let result = refresh_model_catalogs(&options, false, &|| Ok(fake.boxed()), false);
        assert_eq!(
            result,
            CatalogRefreshResult {
                completed: true,
                changed: true,
                reason: None,
            }
        );
        // `refresh({ providers, force: true, signal })`.
        assert_eq!(
            fake.calls.borrow().as_slice(),
            &[(Some(vec!["acme".to_string()]), true, false)]
        );
    }

    #[test]
    fn a_pass_that_changed_nothing_is_not_a_change() {
        let fake = Fake::new(
            vec![model("acme", "fast", "Fast")],
            Ok(CatalogRefreshOutcome::default()),
        );
        let result = refresh_model_catalogs(
            &CatalogRefreshOptions::default(),
            false,
            &|| Ok(fake.boxed()),
            false,
        );
        assert!(result.completed);
        assert!(!result.changed);
        // No providers option: `refresh` is asked for every provider.
        assert_eq!(fake.calls.borrow()[0].0, None);
    }

    #[test]
    fn a_failed_or_aborted_pass_is_not_completed_but_is_still_compared() {
        // `result.aborted` or one provider's error leaves the pass incomplete...
        for outcome in [
            Ok(CatalogRefreshOutcome {
                aborted: true,
                error_count: 0,
            }),
            Ok(CatalogRefreshOutcome {
                aborted: false,
                error_count: 1,
            }),
            Err("fetch failed".to_string()),
        ] {
            let fake = Fake::new(vec![model("acme", "fast", "Fast")], outcome)
                .gaining(model("acme", "slow", "Slow"));
            let result = refresh_model_catalogs(
                &CatalogRefreshOptions::default(),
                false,
                &|| Ok(fake.boxed()),
                false,
            );
            assert!(!result.completed);
            // ...but another provider's catalog may still have been persisted.
            assert!(result.changed);
        }
    }

    #[test]
    fn the_caller_and_the_time_limit_both_abort() {
        assert!(!pass_aborted(false, false));
        assert!(pass_aborted(true, false));
        assert!(pass_aborted(false, true));
        assert!(pass_aborted(true, true));
    }

    #[test]
    fn a_second_caller_joins_the_pass_under_way() {
        // `key = providers ? [...providers].sort().join(",") : ""`: the order of the ids does not
        // make a second key.
        assert_eq!(CatalogRefreshPasses::key_for(None), "");
        assert_eq!(
            CatalogRefreshPasses::key_for(Some(&["b".to_string(), "a".to_string()])),
            "a,b"
        );
        assert_eq!(
            CatalogRefreshPasses::key_for(Some(&["a".to_string(), "b".to_string()])),
            "a,b"
        );
        let mut passes = CatalogRefreshPasses::new();
        let (id, started) = passes.begin("a,b");
        assert!(started);
        let (joined, started) = passes.begin("a,b");
        assert_eq!(joined, id);
        assert!(!started, "the second caller joins");
        assert!(passes.is_running("a,b"));
        // `.finally()`: the pass stops being running.
        passes.finish("a,b", id);
        assert!(!passes.is_running("a,b"));
        let (next, started) = passes.begin("a,b");
        assert!(started);
        assert_ne!(next, id);
        // A finish of the old handle does not drop the new pass.
        passes.finish("a,b", id);
        assert!(passes.is_running("a,b"));
    }
}
