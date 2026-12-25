//! Translated from pi-web lib/prism-languages.ts, function by function:
//! `moduleOf(name)` (a language name that is a key of `PRISM_LANGUAGE_MODULES`
//! is itself; else an alias name maps through `PRISM_LANGUAGE_ALIASES`; else
//! `undefined` — per `Object.hasOwn`, so prototype keys never count),
//! `prismLanguageReady(lang)` (`!lang` is ready; a language `refractor`
//! already registered is ready; a name with no module — plain text, or a name
//! Prism lacks, shown as text — is ready; otherwise the module is ready only
//! once `loaded` holds it), and `loadPrismLanguage(lang)` (already ready →
//! resolved; else the module is looked up, a shared in-flight promise per
//! module (`loads` map) is reused, the loader's `default` export is registered
//! into the same core instance `PrismLight` renders with and the module marked
//! loaded; a failed load deletes the map entry so it may be retried, and the
//! error is rethrown).
//!
//! The header's own measurement: `refractor/all` registers about 300 languages
//! at module evaluation, ~650 ms of the first render at 4x CPU throttling on
//! every page load, code on screen or not; registering all of them on the
//! first fence still took 116 ms at 1x (525 ms at 4x), against about 1 ms for
//! one. A language registers the ones it builds on (tsx → jsx and typescript)
//! into the same core instance, so every language and alias works as before.
//!
//! TODO(untranslated): `refractor.register`/`refractor.registered` and the
//! dynamic `import()` chunks — the prism runtime and bundler; the lookup, the
//! share-a-promise rule and the failure policy are below.
//! Integration: `PRISM_LANGUAGE_MODULES` and `PRISM_LANGUAGE_ALIASES` live in
//! lib/prism-language-table.ts (this same line); they are passed in as maps.

pub const MODULE: &str = "lib/prism-languages.ts";

/// The alias map's shape: alias name → module name.
pub type AliasMap = &'static [(&'static str, &'static str)];

/// `moduleOf(name)`: the language's own key when the table has it, else its
/// alias's module, else `None` (a name Prism lacks, shown as text).
pub fn module_of<'a>(name: &str, modules: &[&'a str], aliases: &AliasMap) -> Option<&'a str> {
    if modules.contains(&name) {
        return modules
            .iter()
            .find(|module| **module == name)
            .copied();
    }
    aliases
        .iter()
        .find(|(alias, _)| *alias == name)
        .map(|(_, module)| *module)
}

/// `prismLanguageReady(lang)`: an empty language, an already registered one,
/// a name with no module, and a module already loaded are all ready.
pub fn prism_language_ready(
    lang: Option<&str>,
    registered: impl Fn(&str) -> bool,
    modules: &[&str],
    aliases: &AliasMap,
    loaded: &[String],
) -> bool {
    let Some(lang) = lang else {
        return true;
    };
    if lang.is_empty() {
        return true;
    }
    if registered(lang) {
        return true;
    }
    match module_of(lang, modules, aliases) {
        None => true,
        Some(source) => loaded.iter().any(|name| name == source),
    }
}

/// The load bookkeeping: the modules loaded and the in-flight promise per
/// module (`loads` map).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PrismLoadState {
    pub loaded: Vec<String>,
    pub in_flight: Vec<String>,
    /// Every module whose load was started, in order (for tests).
    pub started: Vec<String>,
}

impl PrismLoadState {
    /// `loadPrismLanguage`'s decision for one language: `None` when it is
    /// already ready (a resolved promise), else the module to load and whether
    /// a load was already in flight for it (so the caller joins it instead of
    /// starting a second one).
    pub fn begin(
        &mut self,
        lang: Option<&str>,
        registered: impl Fn(&str) -> bool,
        modules: &[&str],
        aliases: &AliasMap,
    ) -> Option<(String, bool)> {
        if prism_language_ready(lang, registered, modules, aliases, &self.loaded) {
            return None;
        }
        let lang = lang.expect("not ready means a language was given");
        let source = module_of(lang, modules, aliases).expect("not ready means a module");
        let joined = self.in_flight.iter().any(|name| name == source);
        if !joined {
            self.in_flight.push(source.to_string());
            self.started.push(source.to_string());
        }
        Some((source.to_string(), joined))
    }

    /// The chunk loaded: `refractor.register(default)` and the module marked
    /// loaded, the in-flight entry cleared.
    pub fn finish(&mut self, module: &str) {
        self.in_flight.retain(|name| name != module);
        if !self.loaded.iter().any(|name| name == module) {
            self.loaded.push(module.to_string());
        }
    }

    /// The chunk failed: the in-flight entry is deleted so a later call
    /// retries, and the error propagates.
    pub fn fail(&mut self, module: &str) {
        self.in_flight.retain(|name| name != module);
    }
}

/// Whether a language registers more than one module (the comment's `tsx`
/// example: jsx and typescript) — the dependencies come from the language's
/// own chunk, so this is informational only.
pub const LANGUAGE_DEPENDENCY_EXAMPLE: &str = "tsx: jsx and typescript";
/// The `PrismLight` core this module registers into.
pub const PRISM_CORE_EXPORT: &str = "refractor/core";
/// The alias table and module table the two functions read.
pub const PRISM_TABLE_MODULE: &str = "./prism-language-table";

#[cfg(test)]
mod tests {
    use super::*;

    const MODULES: [&str; 3] = ["javascript", "typescript", "tsx"];
    const ALIASES: AliasMap = &[("js", "javascript"), ("ts", "typescript")];

    #[test]
    fn the_module_lookup_matches_source() {
        assert_eq!(module_of("tsx", &MODULES, &ALIASES), Some("tsx"));
        assert_eq!(module_of("js", &MODULES, &ALIASES), Some("javascript"));
        assert_eq!(module_of("ts", &MODULES, &ALIASES), Some("typescript"));
        // A name Prism lacks has no module.
        assert_eq!(module_of("nope", &MODULES, &ALIASES), None);
        // Prototype keys never count as names.
        assert_eq!(module_of("constructor", &MODULES, &ALIASES), None);
        assert_eq!(
            module_of("toString", &MODULES, &ALIASES),
            None
        );
    }

    #[test]
    fn readiness_matches_source() {
        let registered = |lang: &str| lang == "json";
        let loaded: Vec<String> = Vec::new();
        // No language, or an empty one, is ready.
        assert!(prism_language_ready(None, registered, &MODULES, &ALIASES, &loaded));
        assert!(prism_language_ready(Some(""), registered, &MODULES, &ALIASES, &loaded));
        // Already registered.
        assert!(prism_language_ready(Some("json"), registered, &MODULES, &ALIASES, &loaded));
        // A name Prism lacks is shown as text, so it is ready.
        assert!(prism_language_ready(Some("nope"), registered, &MODULES, &ALIASES, &loaded));
        // A known but unloaded language is not ready.
        assert!(!prism_language_ready(Some("tsx"), registered, &MODULES, &ALIASES, &loaded));
        assert!(!prism_language_ready(Some("js"), registered, &MODULES, &ALIASES, &loaded));
        // Once its module is loaded it is.
        let loaded = vec!["tsx".to_string()];
        assert!(prism_language_ready(Some("tsx"), registered, &MODULES, &ALIASES, &loaded));
        // An alias is ready when its module is loaded.
        let loaded = vec!["javascript".to_string()];
        assert!(prism_language_ready(Some("js"), registered, &MODULES, &ALIASES, &loaded));
        assert!(!prism_language_ready(Some("ts"), registered, &MODULES, &ALIASES, &loaded));
    }
}

#[cfg(test)]
mod prism_languages_extra_tests {
    use super::*;

    const MODULES: [&str; 3] = ["javascript", "typescript", "tsx"];
    const ALIASES: AliasMap = &[("js", "javascript"), ("ts", "typescript")];

    #[test]
    fn a_ready_language_starts_no_load() {
        let mut state = PrismLoadState::default();
        let registered = |_: &str| false;
        assert_eq!(state.begin(None, registered, &MODULES, &ALIASES), None);
        assert_eq!(
            state.begin(Some("nope"), registered, &MODULES, &ALIASES),
            None
        );
        assert!(state.started.is_empty());
    }

    #[test]
    fn one_load_per_module_is_shared() {
        let mut state = PrismLoadState::default();
        let registered = |_: &str| false;
        // The language and its alias name the same module: the second call
        // joins the first load instead of starting another.
        let first = state.begin(Some("js"), registered, &MODULES, &ALIASES);
        assert_eq!(first, Some(("javascript".to_string(), false)));
        let second = state.begin(Some("javascript"), registered, &MODULES, &ALIASES);
        assert_eq!(second, Some(("javascript".to_string(), true)));
        assert_eq!(state.started, vec!["javascript".to_string()]);

        // Once it loaded, both names are ready.
        state.finish("javascript");
        assert_eq!(state.begin(Some("js"), registered, &MODULES, &ALIASES), None);
        assert_eq!(
            state.begin(Some("javascript"), registered, &MODULES, &ALIASES),
            None
        );
        assert!(state.in_flight.is_empty());
    }

    #[test]
    fn a_failed_load_can_be_retried() {
        let mut state = PrismLoadState::default();
        let registered = |_: &str| false;
        assert_eq!(
            state.begin(Some("tsx"), registered, &MODULES, &ALIASES),
            Some(("tsx".to_string(), false))
        );
        state.fail("tsx");
        // Not loaded, and not in flight: the next call starts a fresh load.
        assert!(!prism_language_ready(Some("tsx"), registered, &MODULES, &ALIASES, &state.loaded));
        assert_eq!(
            state.begin(Some("tsx"), registered, &MODULES, &ALIASES),
            Some(("tsx".to_string(), false))
        );
        assert_eq!(state.started, vec!["tsx".to_string(), "tsx".to_string()]);
    }

    #[test]
    fn a_registered_language_is_ready_without_a_module() {
        let mut state = PrismLoadState::default();
        let registered = |lang: &str| lang == "json";
        assert_eq!(
            state.begin(Some("json"), registered, &MODULES, &ALIASES),
            None
        );
    }
}

#[cfg(test)]
mod prism_languages_depth_tests {
    use super::*;

    const MODULES: [&str; 3] = ["javascript", "typescript", "tsx"];
    const ALIASES: AliasMap = &[("js", "javascript"), ("ts", "typescript")];

    #[test]
    fn the_module_lookup_matches_source() {
        assert_eq!(module_of("tsx", &MODULES, &ALIASES), Some("tsx"));
        assert_eq!(module_of("js", &MODULES, &ALIASES), Some("javascript"));
        assert_eq!(module_of("ts", &MODULES, &ALIASES), Some("typescript"));
        // A name Prism lacks has no module.
        assert_eq!(module_of("nope", &MODULES, &ALIASES), None);
        // Prototype keys never count as names.
        assert_eq!(module_of("constructor", &MODULES, &ALIASES), None);
        assert_eq!(module_of("toString", &MODULES, &ALIASES), None);
    }

    #[test]
    fn readiness_matches_source() {
        let registered = |lang: &str| lang == "json";
        let loaded: Vec<String> = Vec::new();
        // No language, or an empty one, is ready.
        assert!(prism_language_ready(None, registered, &MODULES, &ALIASES, &loaded));
        assert!(prism_language_ready(Some(""), registered, &MODULES, &ALIASES, &loaded));
        // Already registered.
        assert!(prism_language_ready(Some("json"), registered, &MODULES, &ALIASES, &loaded));
        // A name Prism lacks is shown as text, so it is ready.
        assert!(prism_language_ready(Some("nope"), registered, &MODULES, &ALIASES, &loaded));
        // A known but unloaded language is not ready.
        assert!(!prism_language_ready(Some("tsx"), registered, &MODULES, &ALIASES, &loaded));
        assert!(!prism_language_ready(Some("js"), registered, &MODULES, &ALIASES, &loaded));
        // Once its module is loaded it is.
        let loaded = vec!["tsx".to_string()];
        assert!(prism_language_ready(Some("tsx"), registered, &MODULES, &ALIASES, &loaded));
        // An alias is ready when its module is loaded.
        let loaded = vec!["javascript".to_string()];
        assert!(prism_language_ready(Some("js"), registered, &MODULES, &ALIASES, &loaded));
        assert!(!prism_language_ready(Some("ts"), registered, &MODULES, &ALIASES, &loaded));
    }

    #[test]
    fn one_load_per_module_is_shared() {
        let mut state = PrismLoadState::default();
        let registered = |_: &str| false;
        // The language and its alias name the same
        // module: the second call joins the first
        // load instead of starting another.
        let first = state.begin(Some("js"), registered, &MODULES, &ALIASES);
        assert_eq!(first, Some(("javascript".to_string(), false)));
        let second = state.begin(Some("javascript"), registered, &MODULES, &ALIASES);
        assert_eq!(second, Some(("javascript".to_string(), true)));
        assert_eq!(state.started, vec!["javascript".to_string()]);

        // Once it loaded, both names are ready.
        state.finish("javascript");
        assert_eq!(state.begin(Some("js"), registered, &MODULES, &ALIASES), None);
        assert_eq!(state.begin(Some("javascript"), registered, &MODULES, &ALIASES), None);
        assert!(state.in_flight.is_empty());
    }

    #[test]
    fn a_failed_load_can_be_retried() {
        let mut state = PrismLoadState::default();
        let registered = |_: &str| false;
        assert_eq!(
            state.begin(Some("tsx"), registered, &MODULES, &ALIASES),
            Some(("tsx".to_string(), false))
        );
        state.fail("tsx");
        // Not loaded, and not in flight: the next
        // call starts a fresh load.
        assert!(!prism_language_ready(Some("tsx"), registered, &MODULES, &ALIASES, &state.loaded));
        assert_eq!(
            state.begin(Some("tsx"), registered, &MODULES, &ALIASES),
            Some(("tsx".to_string(), false))
        );
        assert_eq!(state.started, vec!["tsx".to_string(), "tsx".to_string()]);
    }
}
