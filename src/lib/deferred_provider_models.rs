//! Translated from pi-web `lib/deferred-provider-models.ts`: extension provider and
//! virtual models seen in any `ModelRuntime` of this process, kept by provider so a
//! runtime that has not registered them yet still lists them.
//!
//! pi-web builds a runtime per `/api/models` load, and the Models panel's routes share one
//! that `lib/model-runtime.ts` builds again after a plugin change, a reload or its expiry.
//! Some extensions register their provider only in the first runtime of a process,
//! deferring later ones to `session_start` (pi-claude-bridge does, so a subagent sharing its
//! parent's registry does not overwrite the parent's stream function). A listing runtime
//! never starts a session, so after the first one those providers vanished from the model
//! picker, and a session could not start on them.
//!
//! TODO(untranslated): `withDeferredProviderModels` returns a `Proxy` that overrides
//! `getAvailable` and binds every other method to the target; `available_with_deferred`
//! is the overridden `getAvailable`, and the proxy itself has no counterpart.

pub const MODULE: &str = "lib/deferred-provider-models.ts";

/// `LLAMA_CPP_PROVIDER_ID` from `lib/provider-listing.ts`.
pub const LLAMA_CPP_PROVIDER_ID: &str = "llama.cpp";

/// The process-wide stores, `globalThis.__piWebProviderModelCatalog` and
/// `globalThis.__piWebProviderNameCatalog`.
pub const PROVIDER_MODEL_CATALOG_KEY: &str = "__piWebProviderModelCatalog";
pub const PROVIDER_NAME_CATALOG_KEY: &str = "__piWebProviderNameCatalog";

/// A model as a listing sees it: `provider` and `id` are what every reference uses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuntimeModel {
    pub provider: String,
    pub id: String,
}

impl RuntimeModel {
    pub fn new(provider: &str, id: &str) -> Self {
        Self {
            provider: provider.to_string(),
            id: id.to_string(),
        }
    }

    pub fn model_ref(&self) -> String {
        format!("{}/{}", self.provider, self.id)
    }
}

/// A provider as `runtime.getProviders()` reports it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuntimeProvider {
    pub id: String,
    pub name: String,
}

impl RuntimeProvider {
    pub fn new(id: &str, name: &str) -> Self {
        Self {
            id: id.to_string(),
            name: name.to_string(),
        }
    }
}

/// One `getAvailable()` entry, with the two runtime lookups `rememberProviderModels` makes
/// about it: whether the runtime knows the model (`getModel`) and whether it is physical
/// (`getPhysicalModel`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AvailableModel {
    pub model: RuntimeModel,
    pub has_model: bool,
    pub has_physical_model: bool,
}

impl AvailableModel {
    pub fn new(provider: &str, id: &str, has_model: bool, has_physical_model: bool) -> Self {
        Self {
            model: RuntimeModel::new(provider, id),
            has_model,
            has_physical_model,
        }
    }
}

/// `globalThis.__piWebProviderModelCatalog` and `__piWebProviderNameCatalog`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProviderModelCatalog {
    pub by_provider: Vec<(String, Vec<RuntimeModel>)>,
    pub names: Vec<(String, String)>,
}

impl ProviderModelCatalog {
    pub fn models_of(&self, provider: &str) -> Option<&[RuntimeModel]> {
        self.by_provider
            .iter()
            .find(|(id, _)| id == provider)
            .map(|(_, models)| models.as_slice())
    }

    pub fn name_of(&self, provider: &str) -> Option<&str> {
        self.names
            .iter()
            .find(|(id, _)| id == provider)
            .map(|(_, name)| name.as_str())
    }
}

/// Whether one `getAvailable()` entry is recorded for runtimes that have not registered its
/// provider yet.
///
/// The built-in registers at resource load. Its router may now be empty, or the project may
/// disable `builtin:llama.cpp`. Always use its live list. Only current virtual models
/// qualify without a provider registration: a concurrent refresh may have removed a
/// physical model while availability loaded.
pub fn should_remember(
    provider: &str,
    is_extension_provider: bool,
    has_model: bool,
    has_physical_model: bool,
) -> bool {
    if provider == LLAMA_CPP_PROVIDER_ID {
        return false;
    }
    if !is_extension_provider && (!has_model || has_physical_model) {
        return false;
    }
    true
}

/// What `rememberProviderModels()` did: the models it recorded, the provider names it
/// learned, and whether a provider was new (which invalidates a cached listing).
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct RememberedModels {
    pub by_provider: Vec<(String, Vec<RuntimeModel>)>,
    pub names: Vec<(String, String)>,
    pub added_providers: Vec<String>,
}

impl RememberedModels {
    /// A listing cached before this provider was known would hide it for the cache
    /// lifetime.
    pub fn invalidates_listing(&self) -> bool {
        !self.added_providers.is_empty()
    }
}

/// `rememberProviderModels()`: record extension providers and virtual models for runtimes
/// that have not registered them yet.
pub fn remember_provider_models(
    catalog: &mut ProviderModelCatalog,
    available: &[AvailableModel],
    extension_providers: &[String],
    providers: &[RuntimeProvider],
) -> RememberedModels {
    let mut by_provider: Vec<(String, Vec<RuntimeModel>)> = Vec::new();
    for entry in available {
        let provider = &entry.model.provider;
        if !should_remember(
            provider,
            extension_providers.contains(provider),
            entry.has_model,
            entry.has_physical_model,
        ) {
            continue;
        }
        match by_provider.iter_mut().find(|(id, _)| id == provider) {
            Some((_, models)) => models.push(entry.model.clone()),
            None => by_provider.push((provider.clone(), vec![entry.model.clone()])),
        }
    }

    let mut names: Vec<(String, String)> = Vec::new();
    for provider in providers {
        let has_models = by_provider.iter().any(|(id, _)| *id == provider.id);
        let trimmed = provider.name.trim();
        if has_models && !trimmed.is_empty() {
            match names.iter_mut().find(|(id, _)| *id == provider.id) {
                Some((_, name)) => *name = trimmed.to_string(),
                None => names.push((provider.id.clone(), trimmed.to_string())),
            }
        }
    }

    let added: Vec<String> = by_provider
        .iter()
        .filter(|(provider, _)| catalog.models_of(provider).is_none())
        .map(|(provider, _)| provider.clone())
        .collect();
    for (provider, models) in &by_provider {
        match catalog
            .by_provider
            .iter_mut()
            .find(|(id, _)| id.as_str() == provider.as_str())
        {
            Some((_, current)) => *current = models.clone(),
            None => catalog.by_provider.push((provider.clone(), models.clone())),
        }
    }
    for (id, name) in &names {
        match catalog
            .names
            .iter_mut()
            .find(|(name_id, _)| name_id.as_str() == id.as_str())
        {
            Some((_, current)) => *current = name.clone(),
            None => catalog.names.push((id.clone(), name.clone())),
        }
    }

    RememberedModels {
        by_provider,
        names,
        added_providers: added,
    }
}

/// Remembered models of providers this runtime does not know at all. A provider the runtime
/// registered but cannot use (signed out, no key) is never added back: only a registration
/// that has not happened yet in this runtime is filled in.
pub fn deferred_provider_models(
    catalog: &ProviderModelCatalog,
    registered_providers: &[String],
) -> Vec<RuntimeModel> {
    catalog
        .by_provider
        .iter()
        .filter(|(provider, _)| !registered_providers.contains(provider))
        .flat_map(|(_, models)| models.clone())
        .collect()
}

/// Display names by provider id: this runtime's, then a deferred provider's remembered one,
/// so its heading does not flip to the id.
pub fn provider_display_names(
    catalog: &ProviderModelCatalog,
    providers: &[RuntimeProvider],
) -> Vec<(String, String)> {
    let mut names = catalog.names.clone();
    for provider in providers {
        let trimmed = provider.name.trim();
        let display = if trimmed.is_empty() {
            provider.id.clone()
        } else {
            trimmed.to_string()
        };
        match names.iter_mut().find(|(id, _)| *id == provider.id) {
            Some((_, current)) => *current = display,
            None => names.push((provider.id.clone(), display)),
        }
    }
    names
}

/// The runtime as a model listing should see it: its own available models plus deferred
/// ones. `provider_filter` is `getAvailable()`'s optional provider argument.
pub fn available_with_deferred(
    available: &[RuntimeModel],
    deferred: &[RuntimeModel],
    provider_filter: Option<&str>,
) -> Vec<RuntimeModel> {
    let mut models = available.to_vec();
    models.extend(
        deferred
            .iter()
            .filter(|model| match provider_filter {
                None => true,
                Some(provider) => model.provider == provider,
            })
            .cloned(),
    );
    models
}

/// A remembered model whose provider this runtime has not registered yet.
pub fn find_deferred_model(
    catalog: &ProviderModelCatalog,
    registered_providers: &[String],
    provider: &str,
    model_id: &str,
) -> Option<RuntimeModel> {
    deferred_provider_models(catalog, registered_providers)
        .into_iter()
        .find(|model| model.provider == provider && model.id == model_id)
}

/// `selectInitialModelScope()`'s answer, as this module reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InitialModelScopeSelection {
    pub provider: String,
    pub id: String,
    pub thinking_level: Option<String>,
}

/// The options `findDeferredStartupModel` takes: the requested model, else the default when
/// in scope, else the scope's first model.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct InitialModelScopeOptions {
    pub requested: Option<(String, String)>,
    pub default_model: Option<(String, String)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StartupPick {
    pub model: RuntimeModel,
    pub thinking_level_pin: Option<String>,
}

/// pi's startup pick for a new session with deferred providers counted in, as
/// `/api/models` makes it for the model picker (#1240).
///
/// `select_initial` is `selectInitialModelScope(resolveVisibleModels(...), options)`, with
/// `enabled_models` already applied by the caller's resolver; `Err` is the requested model
/// out of scope. Returns the pick with its `enabledModels` thinking pin when it is a
/// deferred model; `None` when it is one this runtime has (the session already starts on it)
/// or the requested model is out of scope.
pub fn find_deferred_startup_model(
    catalog: &ProviderModelCatalog,
    registered_providers: &[String],
    enabled_models: Option<&[String]>,
    select_initial: impl Fn(
        &[RuntimeModel],
        Option<&[String]>,
        &InitialModelScopeOptions,
    ) -> Result<Option<InitialModelScopeSelection>, ()>,
    options: &InitialModelScopeOptions,
) -> Option<StartupPick> {
    let deferred = deferred_provider_models(catalog, registered_providers);
    if deferred.is_empty() {
        return None;
    }
    let selected = select_initial(&deferred, enabled_models, options).ok()??;
    let model = find_deferred_model(catalog, registered_providers, &selected.provider, &selected.id)?;
    Some(StartupPick {
        model,
        thinking_level_pin: selected.thinking_level,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalog_with(entries: &[(&str, &[(&str, &str)])]) -> ProviderModelCatalog {
        let mut catalog = ProviderModelCatalog::default();
        for (provider, models) in entries {
            catalog.by_provider.push((
                provider.to_string(),
                models
                    .iter()
                    .map(|(model_provider, id)| RuntimeModel::new(model_provider, id))
                    .collect(),
            ));
        }
        catalog
    }

    #[test]
    fn llama_cpp_and_physical_models_are_never_remembered() {
        assert!(!should_remember(LLAMA_CPP_PROVIDER_ID, true, true, false));
        assert!(!should_remember("openai", false, true, true));
        assert!(!should_remember("openai", false, false, false));
        // A virtual model of a provider the runtime did not register.
        assert!(should_remember("openai", false, true, false));
        // An extension provider is remembered whatever the lookups say.
        assert!(should_remember("ext", true, false, false));
        assert!(should_remember("ext", true, true, true));
        assert_eq!(PROVIDER_MODEL_CATALOG_KEY, "__piWebProviderModelCatalog");
        assert_eq!(PROVIDER_NAME_CATALOG_KEY, "__piWebProviderNameCatalog");
    }

    #[test]
    fn remembering_keeps_virtual_models_and_learns_names() {
        let mut catalog = ProviderModelCatalog::default();
        let remembered = remember_provider_models(
            &mut catalog,
            &[
                AvailableModel::new("ext", "v1", true, false),
                AvailableModel::new("ext", "v2", true, false),
                AvailableModel::new(LLAMA_CPP_PROVIDER_ID, "local", true, false),
                AvailableModel::new("openai", "physical", true, true),
            ],
            &["ext".to_string()],
            &[RuntimeProvider::new("ext", "  Extension  "), RuntimeProvider::new("other", "Other")],
        );
        assert_eq!(
            remembered.by_provider,
            vec![(
                "ext".to_string(),
                vec![RuntimeModel::new("ext", "v1"), RuntimeModel::new("ext", "v2")]
            )]
        );
        assert_eq!(remembered.names, vec![("ext".to_string(), "Extension".to_string())]);
        assert_eq!(remembered.added_providers, vec!["ext".to_string()]);
        assert!(remembered.invalidates_listing());
        assert_eq!(catalog.name_of("ext"), Some("Extension"));
        assert_eq!(catalog.models_of("ext").map(|models| models.len()), Some(2));
    }

    #[test]
    fn a_known_provider_is_not_new_again() {
        let mut catalog = catalog_with(&[("ext", &[("ext", "v1")])]);
        let remembered = remember_provider_models(
            &mut catalog,
            &[AvailableModel::new("ext", "v2", true, false)],
            &["ext".to_string()],
            &[],
        );
        assert!(remembered.added_providers.is_empty());
        assert!(!remembered.invalidates_listing());
        assert_eq!(catalog.models_of("ext").unwrap().len(), 1, "the recorded list replaces");
        assert_eq!(catalog.models_of("ext").unwrap()[0], RuntimeModel::new("ext", "v2"));
    }

    #[test]
    fn deferred_models_are_the_unregistered_providers() {
        let catalog = catalog_with(&[
            ("ext", &[("ext", "v1")]),
            ("known", &[("known", "m1")]),
        ]);
        assert_eq!(
            deferred_provider_models(&catalog, &["known".to_string()]),
            vec![RuntimeModel::new("ext", "v1")]
        );
        assert_eq!(
            deferred_provider_models(&catalog, &[]).len(),
            2,
            "a provider the runtime knows nothing about is deferred"
        );
    }

    #[test]
    fn a_provider_name_falls_back_to_its_id() {
        let mut catalog = catalog_with(&[("ext", &[("ext", "v1")])]);
        catalog.names.push(("remembered".to_string(), "Remembered".to_string()));
        let names = provider_display_names(
            &catalog,
            &[
                RuntimeProvider::new("ext", " "),
                RuntimeProvider::new("remembered", "Runtime"),
            ],
        );
        assert_eq!(
            names,
            vec![
                ("remembered".to_string(), "Runtime".to_string()),
                ("ext".to_string(), "ext".to_string())
            ]
        );
    }

    #[test]
    fn the_deferred_models_are_appended_after_the_runtimes_own() {
        let available = vec![RuntimeModel::new("known", "m1")];
        let deferred = vec![RuntimeModel::new("ext", "v1"), RuntimeModel::new("other", "v2")];
        assert_eq!(
            available_with_deferred(&available, &deferred, None),
            vec![
                RuntimeModel::new("known", "m1"),
                RuntimeModel::new("ext", "v1"),
                RuntimeModel::new("other", "v2")
            ]
        );
        assert_eq!(
            available_with_deferred(&available, &deferred, Some("ext")),
            vec![RuntimeModel::new("known", "m1"), RuntimeModel::new("ext", "v1")]
        );
    }

    #[test]
    fn a_deferred_model_is_found_by_provider_and_id() {
        let catalog = catalog_with(&[("ext", &[("ext", "v1")]), ("known", &[("known", "m1")])]);
        assert_eq!(
            find_deferred_model(&catalog, &["known".to_string()], "ext", "v1"),
            Some(RuntimeModel::new("ext", "v1"))
        );
        assert_eq!(
            find_deferred_model(&catalog, &["known".to_string()], "known", "m1"),
            None,
            "a model of the runtime's own provider is not deferred"
        );
        assert_eq!(find_deferred_model(&catalog, &[], "ext", "nope"), None);
    }

    #[test]
    fn the_startup_pick_only_counts_a_deferred_model() {
        let catalog = catalog_with(&[("ext", &[("ext", "v1")]), ("known", &[("known", "m1")])]);
        let options = InitialModelScopeOptions {
            requested: Some(("ext".to_string(), "v1".to_string())),
            default_model: None,
        };
        let pick = find_deferred_startup_model(
            &catalog,
            &["known".to_string()],
            None,
            |models, _enabled, _options| {
                assert_eq!(models.len(), 1);
                Ok(Some(InitialModelScopeSelection {
                    provider: "ext".to_string(),
                    id: "v1".to_string(),
                    thinking_level: Some("high".to_string()),
                }))
            },
            &options,
        );
        assert_eq!(
            pick,
            Some(StartupPick {
                model: RuntimeModel::new("ext", "v1"),
                thinking_level_pin: Some("high".to_string()),
            })
        );

        // A model this runtime has is not a deferred pick: the session already starts on it.
        let known = find_deferred_startup_model(
            &catalog,
            &["known".to_string()],
            None,
            |_, _, _| {
                Ok(Some(InitialModelScopeSelection {
                    provider: "known".to_string(),
                    id: "m1".to_string(),
                    thinking_level: None,
                }))
            },
            &options,
        );
        assert_eq!(known, None);

        // A requested model out of scope: `selectInitialModelScope` throws, which is `None`.
        let out_of_scope = find_deferred_startup_model(
            &catalog,
            &[],
            None,
            |_, _, _| Err(()),
            &options,
        );
        assert_eq!(out_of_scope, None);

        // Nothing deferred: the selector is never asked.
        let empty = find_deferred_startup_model(
            &catalog_with(&[]),
            &[],
            None,
            |_, _, _| panic!("not called"),
            &options,
        );
        assert_eq!(empty, None);
    }

    #[test]
    fn the_enabled_patterns_reach_the_selector() {
        let catalog = catalog_with(&[("ext", &[("ext", "v1")])]);
        let enabled = vec!["ext/*".to_string()];
        let picked = find_deferred_startup_model(
            &catalog,
            &[],
            Some(&enabled),
            |_models, patterns, _options| {
                assert_eq!(patterns, Some(&enabled[..]));
                Ok(Some(InitialModelScopeSelection {
                    provider: "ext".to_string(),
                    id: "v1".to_string(),
                    thinking_level: None,
                }))
            },
            &InitialModelScopeOptions::default(),
        );
        assert_eq!(
            picked,
            Some(StartupPick {
                model: RuntimeModel::new("ext", "v1"),
                thinking_level_pin: None,
            })
        );
        assert_eq!(MODULE, "lib/deferred-provider-models.ts");
    }
}


#[cfg(test)]
mod deferred_provider_models_depth_tests {
    use super::*;

    #[test]
    fn a_new_catalog_entry_invalidates_the_listing_once() {
        let mut catalog = ProviderModelCatalog::default();
        let models = vec![
            AvailableModel::new("ext", "model-a", true, false),
            AvailableModel::new("ext", "model-b", true, false),
            AvailableModel::new(LLAMA_CPP_PROVIDER_ID, "llama", true, false),
        ];
        let providers = vec![
            RuntimeProvider::new("ext", "  Extension  "),
            RuntimeProvider::new("other", "Other"),
        ];
        let remembered = remember_provider_models(&mut catalog, &models, &["ext".to_string()], &providers);
        assert!(remembered.invalidates_listing());
        assert_eq!(remembered.added_providers, vec!["ext".to_string()]);
        assert_eq!(remembered.names, vec![("ext".to_string(), "Extension".to_string())]);
        assert_eq!(catalog.name_of("ext"), Some("Extension"));
        assert_eq!(catalog.models_of("ext").unwrap().len(), 2);
        assert!(catalog.models_of(LLAMA_CPP_PROVIDER_ID).is_none());

        let remembered_again = remember_provider_models(&mut catalog, &models, &["ext".to_string()], &providers);
        assert!(!remembered_again.invalidates_listing());
        assert!(remembered_again.added_providers.is_empty());
    }

    #[test]
    fn a_physical_model_without_registration_is_not_remembered() {
        assert!(should_remember("ext", true, true, true));
        assert!(should_remember("custom", false, true, false));
        assert!(!should_remember("custom", false, true, true));
        let mut catalog = ProviderModelCatalog::default();
        let available = vec![
            AvailableModel::new("custom", "virtual", true, false),
            AvailableModel::new("custom", "physical", true, true),
        ];
        let remembered = remember_provider_models(&mut catalog, &available, &[], &[]);
        assert_eq!(remembered.by_provider.len(), 1);
        assert_eq!(remembered.by_provider[0].1, vec![RuntimeModel::new("custom", "virtual")]);
    }

    #[test]
    fn deferred_models_are_filtered_by_the_requested_provider() {
        let catalog = ProviderModelCatalog {
            by_provider: vec![
                ("deferred".to_string(), vec![RuntimeModel::new("deferred", "one")]),
                ("registered".to_string(), vec![RuntimeModel::new("registered", "two")]),
            ],
            names: Vec::new(),
        };
        let registered = vec!["registered".to_string()];
        let deferred = deferred_provider_models(&catalog, &registered);
        assert_eq!(deferred, vec![RuntimeModel::new("deferred", "one")]);
        let listed = available_with_deferred(
            &[RuntimeModel::new("registered", "local")],
            &deferred,
            Some("deferred"),
        );
        assert_eq!(
            listed,
            vec![
                RuntimeModel::new("registered", "local"),
                RuntimeModel::new("deferred", "one")
            ]
        );
        let none = available_with_deferred(
            &[RuntimeModel::new("registered", "local")],
            &deferred,
            Some("other"),
        );
        assert_eq!(none, vec![RuntimeModel::new("registered", "local")]);
    }

    #[test]
    fn local_provider_names_override_remembered_ones() {
        let catalog = ProviderModelCatalog {
            by_provider: Vec::new(),
            names: vec![("p".to_string(), "Remembered".to_string())],
        };
        let providers = vec![
            RuntimeProvider::new("p", "  Local  "),
            RuntimeProvider::new("q", "   "),
        ];
        let names = provider_display_names(&catalog, &providers);
        assert_eq!(names[0], ("p".to_string(), "Local".to_string()));
        assert_eq!(names[1], ("q".to_string(), "q".to_string()));
    }

    #[test]
    fn startup_pick_only_returns_deferred_models_and_keeps_the_pin() {
        let catalog = ProviderModelCatalog {
            by_provider: vec![(
                "deferred".to_string(),
                vec![RuntimeModel::new("deferred", "one")],
            )],
            names: Vec::new(),
        };
        let registered = vec!["registered".to_string()];
        let options = InitialModelScopeOptions {
            requested: Some(("deferred".to_string(), "one".to_string())),
            default_model: None,
        };
        let pick = find_deferred_startup_model(
            &catalog,
            &registered,
            None,
            |_models, _enabled, _options| {
                Ok(Some(InitialModelScopeSelection {
                    provider: "deferred".to_string(),
                    id: "one".to_string(),
                    thinking_level: Some("high".to_string()),
                }))
            },
            &options,
        )
        .unwrap();
        assert_eq!(pick.model, RuntimeModel::new("deferred", "one"));
        assert_eq!(pick.thinking_level_pin.as_deref(), Some("high"));

        let missing = find_deferred_startup_model(
            &catalog,
            &registered,
            None,
            |_models, _enabled, _options| {
                Ok(Some(InitialModelScopeSelection {
                    provider: "registered".to_string(),
                    id: "local".to_string(),
                    thinking_level: None,
                }))
            },
            &options,
        );
        assert!(missing.is_none());
    }
}
