//! Translated from pi-web `lib/models-cache.ts`: the per-folder model list cache behind
//! `/api/models`.

pub const MODULE: &str = "lib/models-cache.ts";

/// One entry of `modelList`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModelListItem {
    pub id: String,
    pub name: String,
    pub provider: String,
    pub provider_name: String,
    /// `input`, when pi describes it.
    pub input: Option<Vec<String>>,
}

/// `defaultModel`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DefaultModelRef {
    pub provider: String,
    pub model_id: String,
}

/// `ModelsData`: the answer `/api/models` gives.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModelsData {
    /// `models`: display name → provider, as the composer's selector reads it.
    pub models: Vec<(String, String)>,
    pub model_list: Vec<ModelListItem>,
    pub default_model: Option<DefaultModelRef>,
    /// Resolved thinking level a new session starts with when the user has not picked one.
    pub default_thinking_level: Option<String>,
    /// `defaultThinkingLevel` as saved in settings, which the reasoning selector's star marks.
    pub saved_default_thinking_level: Option<String>,
    pub thinking_levels: Vec<(String, Vec<String>)>,
    pub thinking_level_maps: Vec<(String, Vec<(String, Option<String>)>)>,
    /// `provider/modelId` → thinking level pinned by an `enabledModels` `:level` suffix.
    pub thinking_level_pins: Vec<(String, String)>,
    pub model_error: Option<String>,
    /// Warnings from resolving the `enabledModels` scope (e.g. a pattern matched nothing).
    pub model_scope_warnings: Option<Vec<String>>,
    /// True when enabledModels is active and restricting the model list.
    pub is_scoped: Option<bool>,
}

/// `MODELS_CACHE_TTL_MS`.
pub const MODELS_CACHE_TTL_MS: u64 = 60_000;

/// `MAX_MODELS_CACHE_ENTRIES`.
pub const MAX_MODELS_CACHE_ENTRIES: usize = 32;

/// `SAFE_MODEL_LOAD_FAILURE_MESSAGE`. Never interpolate the caught error here; SDK errors can contain
/// paths and provider details.
pub const SAFE_MODEL_LOAD_FAILURE_MESSAGE: &str =
    "Model list is temporarily unavailable. Check your configuration and try again.";

/// One cached answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelsCacheEntry {
    pub data: ModelsData,
    pub expires_at: u64,
}

/// A load that was started, so the cache can tell whether its answer is still the current one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelsLoadToken {
    pub cwd: String,
    /// `state.generation` when the load started.
    pub generation: u64,
    /// Which load of `cwd` this is: `state.inFlight.get(cwd) === loadPromise`, the identity the
    /// source compares before storing the answer and before dropping the in-flight marker. A caller
    /// that joins the load under way gets that load's id.
    pub id: u64,
}

/// `ModelsCacheState`: the global the source keeps on `globalThis`.
///
/// `entries` is a `Map` (insertion order is the eviction order), `inFlight` stands in for the
/// promises the source stores per folder.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModelsCacheState {
    pub entries: Vec<(String, ModelsCacheEntry)>,
    /// `inFlight`: the folder and the id of the load running for it.
    pub in_flight: Vec<(String, u64)>,
    pub generation: u64,
    next_load_id: u64,
}

impl ModelsCacheState {
    pub fn new() -> Self {
        Self::default()
    }

    fn entry(&self, cwd: &str) -> Option<&ModelsCacheEntry> {
        self.entries
            .iter()
            .find(|(key, _)| key == cwd)
            .map(|(_, entry)| entry)
    }

    fn set_entry(&mut self, cwd: &str, entry: ModelsCacheEntry) {
        match self.entries.iter_mut().find(|(key, _)| key == cwd) {
            // A Map keeps the position of a key it overwrites.
            Some(slot) => slot.1 = entry,
            None => self.entries.push((cwd.to_string(), entry)),
        }
    }

    fn delete_entry(&mut self, cwd: &str) {
        self.entries.retain(|(key, _)| key != cwd);
    }

    /// `invalidateModelsCache()`: every answer is dropped, and a load already running will not be
    /// stored.
    pub fn invalidate(&mut self) {
        self.generation += 1;
        self.entries.clear();
        self.in_flight.clear();
    }

    /// The cached answer for `cwd`, if it is still fresh. An expired answer is dropped.
    pub fn cached(&mut self, cwd: &str, now: u64) -> Option<ModelsData> {
        let entry = self.entry(cwd)?.clone();
        if entry.expires_at > now {
            return Some(entry.data);
        }
        self.delete_entry(cwd);
        None
    }

    /// Whether a load for `cwd` is already running: the source hands its promise to the second
    /// caller instead of loading twice.
    pub fn load_in_flight(&self, cwd: &str) -> bool {
        self.in_flight.iter().any(|(key, _)| key == cwd)
    }

    /// The id of the load running for `cwd`, if any.
    pub fn in_flight_id(&self, cwd: &str) -> Option<u64> {
        self.in_flight
            .iter()
            .find(|(key, _)| key == cwd)
            .map(|(_, id)| *id)
    }

    /// `state.inFlight.set(cwd, loadPromise)`: the caller now owns the load for `cwd`. A caller
    /// that joins the load under way gets that load's token, as it gets its promise.
    pub fn begin_load(&mut self, cwd: &str) -> ModelsLoadToken {
        let id = match self.in_flight_id(cwd) {
            Some(id) => id,
            None => {
                self.next_load_id += 1;
                let id = self.next_load_id;
                self.in_flight.push((cwd.to_string(), id));
                id
            }
        };
        ModelsLoadToken {
            cwd: cwd.to_string(),
            generation: self.generation,
            id,
        }
    }

    /// The load's answer: stored when it is still the current one (a newer `invalidate()` or a newer
    /// load for the same folder wins), after sweeping the expired answers and making room.
    pub fn commit_load(
        &mut self,
        token: &ModelsLoadToken,
        data: ModelsData,
        now: u64,
    ) -> ModelsData {
        // `state.inFlight.get(cwd) === loadPromise`: this load, not a newer one for the same folder.
        let current = self
            .in_flight
            .iter()
            .any(|(cwd, id)| cwd == &token.cwd && *id == token.id);
        if self.generation == token.generation && current {
            self.entries.retain(|(_, entry)| entry.expires_at > now);
            while self.entries.len() >= MAX_MODELS_CACHE_ENTRIES {
                let Some(oldest) = self.entries.first().map(|(key, _)| key.clone()) else {
                    break;
                };
                self.delete_entry(&oldest);
            }
            self.set_entry(
                &token.cwd,
                ModelsCacheEntry {
                    data: data.clone(),
                    expires_at: now + MODELS_CACHE_TTL_MS,
                },
            );
        }
        data
    }

    /// `.finally()`: the load stops being in flight, unless a newer one replaced it.
    pub fn finish_load(&mut self, token: &ModelsLoadToken) {
        self.in_flight
            .retain(|(cwd, id)| !(cwd == &token.cwd && *id == token.id));
    }
}

/// The process-wide state the source keeps on `globalThis.__piModelsCacheState`.
static MODELS_CACHE: std::sync::Mutex<Option<ModelsCacheState>> = std::sync::Mutex::new(None);

/// The state `getModelsCacheState()` returns, created on first use.
pub fn with_models_cache_state<R>(f: impl FnOnce(&mut ModelsCacheState) -> R) -> R {
    let mut guard = MODELS_CACHE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let state = guard.get_or_insert_with(ModelsCacheState::new);
    f(state)
}

/// `invalidateModelsCache()`.
pub fn invalidate_models_cache() {
    with_models_cache_state(|state| state.invalidate());
}

/// `withModelRuntimeError()`.
pub fn with_model_runtime_error(data: ModelsData, model_error: Option<String>) -> ModelsData {
    match model_error {
        Some(model_error) => ModelsData {
            model_error: Some(model_error),
            ..data
        },
        None => data,
    }
}

/// `withSafeModelLoadFailure()`.
pub fn with_safe_model_load_failure(data: ModelsData) -> ModelsData {
    ModelsData {
        model_error: Some(SAFE_MODEL_LOAD_FAILURE_MESSAGE.to_string()),
        ..data
    }
}

/// `loadModelsWithCache()`: the cached answer when there is a fresh one, else the running load for
/// `cwd`, else a new one.
///
/// The source returns a `Promise`; the cache state machine above is what it runs on, so a caller here
/// takes the token and reports the answer back with `commit_load()` / `finish_load()`. The promise's
/// identity (`state.inFlight.get(cwd) === loadPromise`) is the token's `id`.
///
/// TODO(untranslated): `Promise.resolve().then(loader).finally()` is the JavaScript event loop — the
/// loader runs on a microtask, and a rejection propagates to every caller that joined it; the crate
/// has no async runtime. `loader` is the caller's load, run between `begin_load()` and
/// `commit_load()`, and its failure is the caller's to report (there is no cache to poison).
pub fn load_models_with_cache(
    state: &mut ModelsCacheState,
    cwd: &str,
    now: u64,
) -> Result<ModelsLoadToken, ModelsData> {
    if let Some(cached) = state.cached(cwd, now) {
        return Err(cached);
    }
    // A caller that joins the load already running for this folder gets that load's token, as the
    // source hands it the same promise.
    Ok(state.begin_load(cwd))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data(name: &str) -> ModelsData {
        ModelsData {
            models: vec![(name.to_string(), "acme".to_string())],
            ..ModelsData::default()
        }
    }

    fn load(state: &mut ModelsCacheState, cwd: &str, now: u64, name: &str) -> ModelsData {
        let token = load_models_with_cache(state, cwd, now).expect("a load starts");
        let data = data(name);
        let stored = state.commit_load(&token, data.clone(), now);
        state.finish_load(&token);
        assert_eq!(stored, data);
        data
    }

    #[test]
    fn an_answer_is_cached_for_a_minute() {
        let mut state = ModelsCacheState::new();
        load(&mut state, "/work", 1_000, "fast");
        assert_eq!(state.cached("/work", 1_001), Some(data("fast")));
        assert_eq!(
            state.cached("/work", 60_999),
            Some(data("fast")),
            "a minute later"
        );
        // At the expiry instant the answer is already stale: `expiresAt > Date.now()` is false.
        assert_eq!(state.cached("/work", 61_000), None);
        assert!(state.entries.is_empty());
    }

    #[test]
    fn a_folder_loads_once() {
        let mut state = ModelsCacheState::new();
        let token = load_models_with_cache(&mut state, "/work", 1_000).expect("a load starts");
        // The second caller gets the running load, not a second one.
        let joined = load_models_with_cache(&mut state, "/work", 1_000).expect("a load starts");
        assert_eq!(joined.generation, token.generation);
        assert_eq!(state.in_flight, vec![("/work".to_string(), token.id)]);
        state.commit_load(&token, data("fast"), 1_000);
        state.finish_load(&token);
        assert!(state.in_flight.is_empty());
        // Once stored, the answer comes from the cache.
        assert!(load_models_with_cache(&mut state, "/work", 1_000).is_err());
    }

    #[test]
    fn an_invalidated_load_is_not_stored() {
        let mut state = ModelsCacheState::new();
        let token = load_models_with_cache(&mut state, "/work", 1_000).expect("a load starts");
        state.invalidate();
        assert_eq!(state.generation, 1);
        let returned = state.commit_load(&token, data("fast"), 1_000);
        assert_eq!(returned, data("fast"), "the caller still gets its answer");
        assert!(state.entries.is_empty(), "but nothing is cached");
        state.finish_load(&token);
        assert!(state.in_flight.is_empty());
    }

    #[test]
    fn the_oldest_answer_is_evicted() {
        let mut state = ModelsCacheState::new();
        for index in 0..MAX_MODELS_CACHE_ENTRIES {
            load(&mut state, &format!("/work{index}"), 1_000, "fast");
        }
        assert_eq!(state.entries.len(), MAX_MODELS_CACHE_ENTRIES);
        // The 33rd answer evicts the first one.
        load(&mut state, "/extra", 1_000, "fast");
        assert_eq!(state.entries.len(), MAX_MODELS_CACHE_ENTRIES);
        assert!(!state.entries.iter().any(|(key, _)| key == "/work0"));
        assert!(state.entries.iter().any(|(key, _)| key == "/extra"));
    }

    #[test]
    fn an_expired_answer_is_swept_before_the_next_one_is_stored() {
        let mut state = ModelsCacheState::new();
        load(&mut state, "/old", 1_000, "fast");
        load(&mut state, "/new", 100_000, "fast");
        assert_eq!(state.entries.len(), 1);
        assert!(state.entries.iter().any(|(key, _)| key == "/new"));
    }

    #[test]
    fn a_load_error_is_reported_safely() {
        let base = data("fast");
        assert_eq!(
            with_model_runtime_error(
                base.clone(),
                Some("models.json is not valid JSON".to_string())
            )
            .model_error
            .as_deref(),
            Some("models.json is not valid JSON")
        );
        assert_eq!(with_model_runtime_error(base.clone(), None), base);
        let safe = with_safe_model_load_failure(base.clone());
        assert_eq!(
            safe.model_error.as_deref(),
            Some("Model list is temporarily unavailable. Check your configuration and try again.")
        );
        assert_eq!(safe.models, base.models, "everything else is kept");
        assert_eq!(SAFE_MODEL_LOAD_FAILURE_MESSAGE, safe.model_error.unwrap());
    }

    #[test]
    fn the_global_state_is_created_once_and_can_be_invalidated() {
        invalidate_models_cache();
        let generation = with_models_cache_state(|state| {
            state.begin_load("/work");
            state.generation
        });
        invalidate_models_cache();
        with_models_cache_state(|state| {
            assert_eq!(state.generation, generation + 1);
            assert!(state.entries.is_empty());
            assert!(state.in_flight.is_empty());
        });
    }

    #[test]
    fn the_limits_are_the_sources() {
        assert_eq!(MODELS_CACHE_TTL_MS, 60_000);
        assert_eq!(MAX_MODELS_CACHE_ENTRIES, 32);
    }
}

#[cfg(test)]
mod models_cache_depth_tests {
    //! The identity the source compares (`state.inFlight.get(cwd) === loadPromise`), the eviction at
    //! the cap, and the two error wrappers, from `models-cache.ts`.
    use super::*;

    fn data(name: &str) -> ModelsData {
        ModelsData {
            models: vec![(name.to_string(), "acme".to_string())],
            ..ModelsData::default()
        }
    }

    #[test]
    fn only_the_load_that_started_may_store_and_finish() {
        let mut state = ModelsCacheState::new();
        let first = load_models_with_cache(&mut state, "/work", 1_000).expect("a load starts");
        // A second caller joins the same load: the same token, as the source hands it the promise.
        let joined = load_models_with_cache(&mut state, "/work", 1_000).expect("a load starts");
        assert_eq!(joined, first);
        // A new load for the folder after an invalidation is a different load.
        state.invalidate();
        let second = state.begin_load("/work");
        assert_ne!(second.id, first.id);
        // The old token stores nothing and leaves the new load in flight.
        assert_eq!(
            state.commit_load(&first, data("stale"), 1_000),
            data("stale")
        );
        state.finish_load(&first);
        assert!(state.entries.is_empty());
        assert_eq!(state.in_flight_id("/work"), Some(second.id));
        // The current one stores and finishes.
        state.commit_load(&second, data("fast"), 1_000);
        assert_eq!(state.cached("/work", 1_001), Some(data("fast")));
        state.finish_load(&second);
        assert!(!state.load_in_flight("/work"));
    }

    #[test]
    fn a_finish_from_an_older_load_does_not_drop_the_newer_marker() {
        let mut state = ModelsCacheState::new();
        let first = state.begin_load("/work");
        // `invalidate()` clears the in-flight map; a new load takes the folder.
        state.in_flight.clear();
        let second = state.begin_load("/work");
        assert_ne!(second.id, first.id);
        state.finish_load(&first);
        assert_eq!(state.in_flight_id("/work"), Some(second.id));
    }

    #[test]
    fn the_cache_holds_at_most_the_cap_and_evicts_the_oldest() {
        let mut state = ModelsCacheState::new();
        for index in 0..(MAX_MODELS_CACHE_ENTRIES + 2) {
            let cwd = format!("/w{index}");
            let token = state.begin_load(&cwd);
            state.commit_load(&token, data(&format!("m{index}")), 0);
            state.finish_load(&token);
        }
        assert_eq!(state.entries.len(), MAX_MODELS_CACHE_ENTRIES);
        // `state.entries.keys().next()`: the first inserted goes.
        assert_eq!(state.cached("/w0", 0), None);
        assert_eq!(state.cached("/w1", 0), None);
        assert_eq!(
            state.cached(&format!("/w{}", MAX_MODELS_CACHE_ENTRIES + 1), 0),
            Some(data(&format!("m{}", MAX_MODELS_CACHE_ENTRIES + 1)))
        );
    }

    #[test]
    fn an_expired_answer_is_swept_when_a_new_one_is_stored() {
        let mut state = ModelsCacheState::new();
        let old = state.begin_load("/old");
        state.commit_load(&old, data("old"), 0);
        state.finish_load(&old);
        // Still there (but stale) before the new load stores its answer.
        let token = state.begin_load("/new");
        state.commit_load(&token, data("new"), MODELS_CACHE_TTL_MS);
        assert_eq!(state.cached("/old", MODELS_CACHE_TTL_MS), None);
        assert!(state.entries.iter().all(|(cwd, _)| cwd != "/old"));
    }

    #[test]
    fn the_error_wrappers_keep_the_data_and_the_safe_message() {
        let data = data("fast");
        let with_error = with_model_runtime_error(data.clone(), Some("boom".to_string()));
        assert_eq!(with_error.model_error.as_deref(), Some("boom"));
        assert_eq!(with_error.models, data.models);
        // No error: the same data.
        assert_eq!(with_model_runtime_error(data.clone(), None), data);
        let safe = with_safe_model_load_failure(data.clone());
        assert_eq!(
            safe.model_error.as_deref(),
            Some("Model list is temporarily unavailable. Check your configuration and try again.")
        );
        assert_eq!(safe.models, data.models);
        assert_eq!(MODELS_CACHE_TTL_MS, 60_000);
        assert_eq!(MAX_MODELS_CACHE_ENTRIES, 32);
    }
}
