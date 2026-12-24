//! Translated from pi-web `lib/enabled-models.ts`: editing of the `enabledModels`
//! setting for the Models panel.
//!
//! `enabledModels` is a whitelist of pi `--models` patterns, so turning one model off
//! implies spelling out everything that stays on. pi's TUI rewrites the whole list from
//! the models it can see right now; pi-web must not, because `getAvailable()` only
//! returns models of providers with configured auth, and a full rewrite while the user
//! is logged out of a provider would silently delete every entry they had for it, and it
//! would also flatten hand-written globs and drop `:thinkingLevel` pins.
//!
//! Every operation here is therefore a *minimal edit* of the existing pattern list: a
//! pattern that matches no available model is never touched, only the pattern that
//! actually covers a model being switched off is expanded in place into explicit
//! `provider/modelId` entries that keep the original `:level` suffix, and entry order is
//! preserved because it is pi's model cycling order and the fallback for the initial
//! model of a new session.
//!
//! The functions are pure: pattern matching itself (minimatch globs, fuzzy matching,
//! alias preference, `:level` suffixes) belongs to the SDK resolver and reaches this
//! module as a pre-computed `PatternResolution[]` (see `lib/enabled-models-runtime.ts`).

use crate::lib::thinking_levels::is_thinking_level;

pub const MODULE: &str = "lib/enabled-models.ts";

/// How one configured pattern resolves against the available models.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PatternResolution {
    /// The pattern exactly as stored in settings.
    pub pattern: String,
    /// `provider/modelId` references the pattern matches, in resolver order.
    pub matched: Vec<String>,
    /// Thinking level pinned by a `:level` suffix, when the pattern carries one.
    pub pin: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnabledModelsInput {
    /// `enabledModels` as stored; `None` means every model is enabled.
    pub patterns: Option<Vec<String>>,
    /// Every available `provider/modelId`, grouped by provider in display order.
    pub available_refs: Vec<String>,
    /// Resolution of each entry of `patterns`, index-aligned.
    pub resolutions: Vec<PatternResolution>,
    /// Per provider, a glob **verified** to match exactly that provider's available
    /// models — nothing more, nothing less.
    ///
    /// Never assume `provider/*` here: minimatch's `*` does not cross `/`, so that glob
    /// silently misses every model whose id contains a slash
    /// (`commandcode/sakana/fugu-ultra`, most OpenRouter ids).
    pub provider_globs: Vec<(String, String)>,
}

impl EnabledModelsInput {
    pub fn new(
        patterns: Option<Vec<String>>,
        available_refs: Vec<String>,
        resolutions: Vec<PatternResolution>,
    ) -> Self {
        Self {
            patterns,
            available_refs,
            resolutions,
            provider_globs: Vec::new(),
        }
    }

    pub fn provider_glob(&self, provider: &str) -> Option<&str> {
        self.provider_globs
            .iter()
            .find(|(id, _)| id == provider)
            .map(|(_, glob)| glob.as_str())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnabledModelsState {
    /// True when no pattern narrows the list, so the selector shows everything.
    pub all_enabled: bool,
    /// Enabled references, restricted to what is available right now.
    pub enabled: Vec<String>,
    /// `provider/modelId` → thinking level pinned by a `:level` pattern.
    pub pins: Vec<(String, String)>,
    /// Patterns that match no available model. Preserved by every edit but `prune`.
    pub stale_patterns: Vec<String>,
}

impl EnabledModelsState {
    pub fn pin(&self, reference: &str) -> Option<&str> {
        self.pins
            .iter()
            .find(|(ref_id, _)| ref_id == reference)
            .map(|(_, level)| level.as_str())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnabledModelsModelView {
    pub id: String,
    pub name: String,
    /// `provider/modelId`, the reference used by every edit.
    pub reference: String,
    pub enabled: bool,
    /// The context budget currently resolved by pi, including models.json overrides.
    pub context_window: Option<u64>,
    /// Thinking level pinned by a `:level` pattern; read-only in pi-web.
    pub thinking_pin: Option<String>,
}

/// `builtin` covers pi's own providers and any provider an extension registered; both own
/// their model lists, so individual models can only be hidden through `enabledModels`.
/// `custom` providers come from models.json, where a model can simply be deleted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProviderKind {
    Builtin,
    Custom,
}

impl ProviderKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Builtin => "builtin",
            Self::Custom => "custom",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnabledModelsProviderView {
    pub id: String,
    pub name: String,
    pub kind: ProviderKind,
    pub enabled_count: usize,
    pub models: Vec<EnabledModelsModelView>,
}

/// Payload of `GET`/`PUT /api/models/enabled`, shared with the browser.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnabledModelsView {
    pub all_enabled: bool,
    pub patterns: Option<Vec<String>>,
    pub stale_patterns: Vec<String>,
    pub enabled_total: usize,
    pub available_total: usize,
    pub providers: Vec<EnabledModelsProviderView>,
    /// Which settings file the effective value comes from.
    pub scope: &'static str,
    /// That file's path, shortened for display, e.g. `~/.pi/agent/settings.json`.
    pub settings_path: String,
    /// False when project settings shadow the global value pi-web can write.
    pub editable: bool,
    pub model_error: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EnabledModelsEdit {
    Ok {
        patterns: Option<Vec<String>>,
        changed: bool,
    },
    LastModel,
}

impl EnabledModelsEdit {
    pub fn ok(patterns: Option<Vec<String>>, changed: bool) -> Self {
        Self::Ok { patterns, changed }
    }

    pub fn patterns(&self) -> Option<&[String]> {
        match self {
            Self::Ok { patterns, .. } => patterns.as_deref(),
            Self::LastModel => None,
        }
    }
}

/// Provider id of a `provider/modelId` reference (model ids may contain `/`).
pub fn model_ref_provider(reference: &str) -> &str {
    match reference.find('/') {
        Some(at) => &reference[..at],
        None => reference,
    }
}

/// Working copy of one configured pattern.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
    pattern: String,
    matched: Vec<String>,
    pin: Option<String>,
}

fn to_entries(resolutions: &[PatternResolution]) -> Vec<Entry> {
    resolutions
        .iter()
        .map(|resolution| Entry {
            pattern: resolution.pattern.clone(),
            matched: resolution.matched.clone(),
            pin: resolution.pin.clone(),
        })
        .collect()
}

fn enabled_refs(entries: &[Entry]) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    for entry in entries {
        for reference in &entry.matched {
            if seen.contains(reference) {
                continue;
            }
            seen.push(reference.clone());
        }
    }
    seen
}

fn format_entry(reference: &str, pin: Option<&str>) -> String {
    match pin {
        Some(pin) => format!("{reference}:{pin}"),
        None => reference.to_string(),
    }
}

fn provider_order(available_refs: &[String]) -> Vec<String> {
    let mut providers: Vec<String> = Vec::new();
    for reference in available_refs {
        let provider = model_ref_provider(reference).to_string();
        if !providers.contains(&provider) {
            providers.push(provider);
        }
    }
    providers
}

fn refs_of_provider(available_refs: &[String], provider: &str) -> Vec<String> {
    available_refs
        .iter()
        .filter(|reference| model_ref_provider(reference) == provider)
        .cloned()
        .collect()
}

/// Make the current selection explicit so a single toggle can edit it.
///
/// "Everything enabled" is stored as no patterns at all (or as patterns that all went
/// stale). Materializing it as one verified glob per provider keeps the written setting
/// short and lets models added later stay enabled, unlike the TUI, which writes out every
/// model id. A provider without such a glob falls back to one entry per model.
fn materialize_entries(input: &EnabledModelsInput) -> Vec<Entry> {
    let mut entries = to_entries(&input.resolutions);
    if !enabled_refs(&entries).is_empty() {
        return entries;
    }
    for provider in provider_order(&input.available_refs) {
        let refs = refs_of_provider(&input.available_refs, &provider);
        match input.provider_glob(&provider) {
            Some(glob) => entries.push(Entry {
                pattern: glob.to_string(),
                matched: refs,
                pin: None,
            }),
            None => {
                for reference in refs {
                    entries.push(Entry {
                        pattern: reference.clone(),
                        matched: vec![reference],
                        pin: None,
                    });
                }
            }
        }
    }
    entries
}

fn is_subset(entry: &Entry, provider_set: &[String]) -> bool {
    !entry.matched.is_empty()
        && entry
            .matched
            .iter()
            .all(|reference| provider_set.contains(reference))
}

/// Replace the entries of a fully enabled provider with its verified glob.
///
/// Skipped when the provider has no glob covering exactly its models, when it has fewer
/// than two entries to merge, when any pattern touching the provider pins a thinking level
/// (a glob cannot carry per-model pins), and when a wider pattern already covers the
/// provider, where rewriting would gain nothing.
fn collapse_provider(entries: Vec<Entry>, input: &EnabledModelsInput, provider: &str) -> Vec<Entry> {
    let Some(provider_glob) = input.provider_glob(provider) else {
        return entries;
    };
    let provider_refs = refs_of_provider(&input.available_refs, provider);
    if provider_refs.is_empty() {
        return entries;
    }

    let involved: Vec<&Entry> = entries
        .iter()
        .filter(|entry| entry.matched.iter().any(|reference| provider_refs.contains(reference)))
        .collect();
    if involved.iter().any(|entry| entry.pin.is_some()) {
        return entries;
    }

    let covered: Vec<String> = involved
        .iter()
        .flat_map(|entry| {
            entry
                .matched
                .iter()
                .filter(|reference| provider_refs.contains(reference))
                .cloned()
        })
        .collect();
    if provider_refs.iter().any(|reference| !covered.contains(reference)) {
        return entries;
    }

    // Merging needs at least two entries. A lone exact reference is a deliberate pick, not
    // an enumeration to tidy up, even when it is the only model the provider offers today.
    let subset_count = entries
        .iter()
        .filter(|entry| is_subset(entry, &provider_refs))
        .count();
    if subset_count < 2 {
        return entries;
    }
    let Some(first_subset) = entries
        .iter()
        .position(|entry| is_subset(entry, &provider_refs))
    else {
        return entries;
    };

    // A `**` or a cross-provider pattern already covering everything makes the provider's
    // own entries redundant; leave that list alone.
    let wider: Vec<String> = involved
        .iter()
        .filter(|entry| !is_subset(entry, &provider_refs))
        .flat_map(|entry| entry.matched.clone())
        .collect();
    if provider_refs.iter().all(|reference| wider.contains(reference)) {
        return entries;
    }

    let glob = Entry {
        pattern: provider_glob.to_string(),
        matched: provider_refs.clone(),
        pin: None,
    };
    entries
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            if index == first_subset {
                glob.clone()
            } else {
                entry.clone()
            }
        })
        .filter(|entry| entry.pattern == provider_glob || !is_subset(entry, &provider_refs))
        .collect()
}

/// Write every fully enabled provider as its glob, not just the edited one.
///
/// An explicit list is equivalent to the glob today and rots tomorrow: pi refreshes
/// provider catalogs from the network into `models-store.json`, and a rename leaves dead
/// entries behind while the new model stays off, even though the user had asked for the
/// whole provider. Normalizing on each write lets such a list heal itself. Providers that
/// are only partly enabled keep their explicit entries, and stale entries are never
/// touched.
fn normalize_provider_globs(entries: Vec<Entry>, input: &EnabledModelsInput) -> Vec<Entry> {
    let mut normalized = entries;
    for provider in provider_order(&input.available_refs) {
        normalized = collapse_provider(normalized, input, &provider);
    }
    normalized
}

fn serialize(entries: &[Entry], input: &EnabledModelsInput) -> Option<Vec<String>> {
    let has_stale = entries.iter().any(|entry| entry.matched.is_empty());
    let has_pins = entries.iter().any(|entry| entry.pin.is_some());
    let enabled = enabled_refs(entries);
    let covers_everything = input
        .available_refs
        .iter()
        .all(|reference| enabled.contains(reference));
    // Drop the setting entirely once it stops narrowing anything, like the TUI — but never
    // when it would discard stale entries or a thinking pin.
    if covers_everything && !has_stale && !has_pins {
        return None;
    }
    Some(entries.iter().map(|entry| entry.pattern.clone()).collect())
}

fn same_patterns(a: Option<&[String]>, b: Option<&[String]>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => a == b,
        _ => false,
    }
}

/// Current selection derived from the configured patterns.
pub fn compute_enabled_models_state(input: &EnabledModelsInput) -> EnabledModelsState {
    let entries = to_entries(&input.resolutions);
    let enabled = enabled_refs(&entries);
    let mut pins: Vec<(String, String)> = Vec::new();
    for entry in &entries {
        let Some(pin) = &entry.pin else {
            continue;
        };
        // The resolver keeps the first occurrence of a model, so its pin wins.
        for reference in &entry.matched {
            if !pins.iter().any(|(ref_id, _)| ref_id == reference) {
                pins.push((reference.clone(), pin.clone()));
            }
        }
    }
    // pi falls back to every available model when the patterns resolve to nothing, so a
    // fully stale list reads as "all enabled" here too.
    let all_enabled = enabled.is_empty();
    EnabledModelsState {
        all_enabled,
        enabled: if all_enabled {
            input.available_refs.clone()
        } else {
            enabled
        },
        pins,
        stale_patterns: entries
            .iter()
            .filter(|entry| entry.matched.is_empty())
            .map(|entry| entry.pattern.clone())
            .collect(),
    }
}

/// Turn `refs` on or off with the smallest possible edit of the pattern list.
///
/// Returns `LastModel` when the edit would leave no enabled model: pi treats an empty
/// scope as "no scope" and shows every model again, so disabling the last one would
/// silently mean the opposite.
pub fn set_models_enabled(
    input: &EnabledModelsInput,
    refs: &[String],
    enabled: bool,
) -> EnabledModelsEdit {
    let mut targets: Vec<String> = Vec::new();
    for reference in refs {
        if input.available_refs.contains(reference) && !targets.contains(reference) {
            targets.push(reference.clone());
        }
    }
    if targets.is_empty() {
        return EnabledModelsEdit::ok(input.patterns.clone(), false);
    }

    let mut entries = materialize_entries(input);

    if enabled {
        let mut current = enabled_refs(&entries);
        for reference in targets {
            if current.contains(&reference) {
                continue;
            }
            current.push(reference.clone());
            entries.push(Entry {
                pattern: reference.clone(),
                matched: vec![reference],
                pin: None,
            });
        }
    } else {
        let mut next: Vec<Entry> = Vec::new();
        for entry in &entries {
            if !entry.matched.iter().any(|reference| targets.contains(reference)) {
                next.push(entry.clone());
                continue;
            }
            // Expand only this pattern, keeping its thinking pin on each survivor.
            for reference in entry
                .matched
                .iter()
                .filter(|reference| !targets.contains(reference))
            {
                next.push(Entry {
                    pattern: format_entry(reference, entry.pin.as_deref()),
                    matched: vec![reference.clone()],
                    pin: entry.pin.clone(),
                });
            }
        }
        if enabled_refs(&next).is_empty() {
            return EnabledModelsEdit::LastModel;
        }
        entries = next;
    }

    let patterns = serialize(&normalize_provider_globs(entries, input), input);
    let changed = !same_patterns(patterns.as_deref(), input.patterns.as_deref());
    EnabledModelsEdit::ok(patterns, changed)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProviderRename {
    pub from: String,
    pub to: String,
}

fn applicable_renames(renames: &[ProviderRename]) -> Vec<&ProviderRename> {
    renames
        .iter()
        .filter(|rename| !rename.from.is_empty() && !rename.to.is_empty() && rename.from != rename.to)
        .collect()
}

/// Point renamed models' entries at their new reference.
///
/// A model renamed in the panel is a known fact, not the kind of mismatch worth preserving:
/// leaving `stepfun/ddd` behind after it became `stepfun/ddd1` loses the selection, and
/// when it was the only entry the whole scope resolves to nothing — which pi reads as "no
/// scope", silently enabling every model.
///
/// Applied before the provider rewrite, so `from` is the reference as the settings file
/// still spells it and `to` is where it ends up.
pub fn rename_model_patterns(
    patterns: Option<Vec<String>>,
    renames: &[ProviderRename],
) -> Option<Vec<String>> {
    let Some(patterns) = patterns else {
        return None;
    };
    let applicable = applicable_renames(renames);
    if applicable.is_empty() {
        return Some(patterns);
    }
    Some(
        patterns
            .into_iter()
            .map(|pattern| {
                for rename in &applicable {
                    if pattern == rename.from {
                        return rename.to.clone();
                    }
                    let prefix = format!("{}:", rename.from);
                    // Model ids may contain colons, so only a known level is a pin suffix.
                    if !pattern.starts_with(&prefix) {
                        continue;
                    }
                    let suffix = &pattern[rename.from.len() + 1..];
                    // A reasoning-level suffix `format_entry()` may have appended carries over.
                    if is_thinking_level(suffix) {
                        return format!("{}:{}", rename.to, suffix);
                    }
                }
                pattern
            })
            .collect(),
    )
}

/// Point a renamed provider's entries at its new id.
///
/// A pure prefix rewrite, so a `:thinkingLevel` suffix and the entry order both survive.
/// The result is only the *intent*: the same glob can mean something else under the new
/// id, so it must be resolved again and passed through `constrainProviderEntries()` before
/// it is stored.
pub fn rename_provider_patterns(
    patterns: Option<Vec<String>>,
    renames: &[ProviderRename],
) -> Option<Vec<String>> {
    let Some(patterns) = patterns else {
        return None;
    };
    let applicable = applicable_renames(renames);
    if applicable.is_empty() {
        return Some(patterns);
    }
    Some(
        patterns
            .into_iter()
            .map(|pattern| {
                match applicable
                    .iter()
                    .find(|rename| pattern.starts_with(&format!("{}/", rename.from)))
                {
                    Some(rename) => format!("{}{}", rename.to, &pattern[rename.from.len()..]),
                    None => pattern,
                }
            })
            .collect(),
    )
}

/// Cut entries back to the provider their prefix names.
///
/// pi matches a pattern against both `provider/modelId` **and** the bare `modelId`, so
/// `stepfun/*` also matches another provider's model whose id happens to be
/// `stepfun/Step-5-Preview`. A glob is verified against the catalog when it is written, but
/// models.json can change under it: renaming a provider to `stepfun` made its glob reach
/// into `commandcode`, which silently enabled three of its models.
///
/// An entry that still matches nothing inside its own provider is left alone — it may be a
/// bare model id that only looks like a prefix.
pub fn constrain_provider_entries(input: &EnabledModelsInput) -> EnabledModelsEdit {
    let providers = provider_order(&input.available_refs);
    let mut next: Vec<Entry> = Vec::new();
    let mut cut_back = false;
    for entry in to_entries(&input.resolutions) {
        let slash = entry.pattern.find('/');
        let prefix = match slash {
            Some(at) if at > 0 => &entry.pattern[..at],
            _ => "",
        };
        let inside: Vec<String> = if providers.iter().any(|provider| provider == prefix) {
            entry
                .matched
                .iter()
                .filter(|reference| model_ref_provider(reference) == prefix)
                .cloned()
                .collect()
        } else {
            Vec::new()
        };
        if inside.is_empty() || inside.len() == entry.matched.len() {
            next.push(entry);
            continue;
        }
        cut_back = true;
        for reference in inside {
            next.push(Entry {
                pattern: format_entry(&reference, entry.pin.as_deref()),
                matched: vec![reference],
                pin: entry.pin.clone(),
            });
        }
    }
    // Repair only. Whether the setting can be dropped altogether is for the operation that
    // actually edits the selection to decide.
    if !cut_back {
        return EnabledModelsEdit::ok(input.patterns.clone(), false);
    }
    let patterns = serialize(&next, input);
    let changed = !same_patterns(patterns.as_deref(), input.patterns.as_deref());
    EnabledModelsEdit::ok(patterns, changed)
}

/// Drop the entries that match no available model.
///
/// Every other operation preserves them, because an entry usually goes unmatched for a
/// reason that can reverse itself (a provider signed out, a catalog not refreshed yet).
/// This one is the user saying they are gone for good.
pub fn prune_stale_enabled_models(input: &EnabledModelsInput) -> EnabledModelsEdit {
    let kept: Vec<Entry> = to_entries(&input.resolutions)
        .into_iter()
        .filter(|entry| !entry.matched.is_empty())
        .collect();
    if kept.len() == input.resolutions.len() {
        return EnabledModelsEdit::ok(input.patterns.clone(), false);
    }
    // Nothing left to narrow with: drop the key instead of writing an empty list.
    let patterns = if kept.is_empty() {
        None
    } else {
        serialize(&kept, input)
    };
    let changed = !same_patterns(patterns.as_deref(), input.patterns.as_deref());
    EnabledModelsEdit::ok(patterns, changed)
}

/// Remove the scope entirely so every model is enabled again. This is the one operation
/// that also drops stale patterns: keeping them would re-narrow the selector the moment
/// they match again.
pub fn clear_enabled_models(input: &EnabledModelsInput) -> EnabledModelsEdit {
    EnabledModelsEdit::ok(None, input.patterns.is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn resolution(pattern: &str, matched: &[&str], pin: Option<&str>) -> PatternResolution {
        PatternResolution {
            pattern: pattern.to_string(),
            matched: matched.iter().map(|reference| reference.to_string()).collect(),
            pin: pin.map(|pin| pin.to_string()),
        }
    }

    fn input(
        patterns: Option<&[&str]>,
        available: &[&str],
        resolutions: Vec<PatternResolution>,
    ) -> EnabledModelsInput {
        EnabledModelsInput::new(
            patterns.map(|patterns| patterns.iter().map(|p| p.to_string()).collect()),
            available.iter().map(|reference| reference.to_string()).collect(),
            resolutions,
        )
    }

    fn patterns(edit: &EnabledModelsEdit) -> Option<Vec<String>> {
        edit.patterns().map(|patterns| patterns.to_vec())
    }

    #[test]
    fn a_reference_is_split_at_its_first_slash() {
        assert_eq!(model_ref_provider("openai/gpt-5"), "openai");
        assert_eq!(model_ref_provider("commandcode/sakana/fugu-ultra"), "commandcode");
        assert_eq!(model_ref_provider("bare"), "bare");
        assert_eq!(model_ref_provider(""), "");
    }

    #[test]
    fn the_state_reads_the_patterns_as_pi_does() {
        let state = compute_enabled_models_state(&input(
            Some(&["openai/*", "x/y:high"]),
            &["openai/a", "openai/b"],
            vec![
                resolution("openai/*", &["openai/a", "openai/b"], None),
                resolution("x/y:high", &["x/y"], Some("high")),
            ],
        ));
        assert!(!state.all_enabled);
        assert_eq!(state.enabled, vec!["openai/a", "openai/b", "x/y"]);
        assert_eq!(state.pins, vec![("x/y".to_string(), "high".to_string())]);
        assert!(state.stale_patterns.is_empty());
        assert_eq!(state.pin("x/y"), Some("high"));
        assert_eq!(state.pin("openai/a"), None);
    }

    #[test]
    fn a_list_that_resolves_to_nothing_reads_as_all_enabled() {
        let state = compute_enabled_models_state(&input(
            Some(&["gone/*"]),
            &["openai/a"],
            vec![resolution("gone/*", &[], None)],
        ));
        assert!(state.all_enabled);
        assert_eq!(state.enabled, vec!["openai/a"]);
        assert_eq!(state.stale_patterns, vec!["gone/*"]);
    }

    #[test]
    fn the_first_pin_of_a_model_wins() {
        let state = compute_enabled_models_state(&input(
            None,
            &["x/y"],
            vec![
                resolution("x/y:high", &["x/y"], Some("high")),
                resolution("x/y:low", &["x/y"], Some("low")),
            ],
        ));
        assert_eq!(state.pin("x/y"), Some("high"));
    }

    #[test]
    fn turning_a_model_off_expands_only_the_pattern_that_covers_it() {
        let edit = set_models_enabled(
            &input(
                Some(&["openai/*", "keep/one"]),
                &["openai/a", "openai/b", "keep/one"],
                vec![
                    resolution("openai/*", &["openai/a", "openai/b"], None),
                    resolution("keep/one", &["keep/one"], None),
                ],
            ),
            &["openai/b".to_string()],
            false,
        );
        assert_eq!(
            patterns(&edit),
            Some(vec![
                "openai/a".to_string(),
                "keep/one".to_string()
            ])
        );
        assert_eq!(edit, EnabledModelsEdit::ok(patterns(&edit), true));
    }

    #[test]
    fn a_pinned_pattern_keeps_its_level_on_every_survivor() {
        let edit = set_models_enabled(
            &input(
                Some(&["openai/*:high"]),
                &["openai/a", "openai/b"],
                vec![resolution("openai/*:high", &["openai/a", "openai/b"], Some("high"))],
            ),
            &["openai/b".to_string()],
            false,
        );
        assert_eq!(patterns(&edit), Some(vec!["openai/a:high".to_string()]));
    }

    #[test]
    fn the_last_model_cannot_be_switched_off() {
        let edit = set_models_enabled(
            &input(
                Some(&["only/one"]),
                &["only/one"],
                vec![resolution("only/one", &["only/one"], None)],
            ),
            &["only/one".to_string()],
            false,
        );
        assert_eq!(edit, EnabledModelsEdit::LastModel);
    }

    #[test]
    fn switching_on_an_unknown_model_changes_nothing() {
        let edit = set_models_enabled(
            &input(Some(&["a/b"]), &["a/b"], vec![resolution("a/b", &["a/b"], None)]),
            &["a/unknown".to_string()],
            true,
        );
        assert_eq!(patterns(&edit), Some(vec!["a/b".to_string()]));
        assert_eq!(edit, EnabledModelsEdit::ok(patterns(&edit), false));
    }

    #[test]
    fn a_model_switched_on_is_appended() {
        let edit = set_models_enabled(
            &input(
                Some(&["a/b"]),
                &["a/b", "a/c", "a/d"],
                vec![resolution("a/b", &["a/b"], None)],
            ),
            &["a/c".to_string()],
            true,
        );
        assert_eq!(patterns(&edit), Some(vec!["a/b".to_string(), "a/c".to_string()]));
    }

    #[test]
    fn everything_enabled_is_materialized_from_the_verified_globs() {
        let mut given = input(
            None,
            &["a/one", "a/two", "b/three"],
            Vec::new(),
        );
        given.provider_globs = vec![("a".to_string(), "a/*".to_string())];
        let edit = set_models_enabled(&given, &["a/two".to_string()], false);
        // `a/*` is expanded to the one model that stays on; `b` keeps its explicit entry.
        assert_eq!(
            patterns(&edit),
            Some(vec!["a/one".to_string(), "b/three".to_string()])
        );
    }

    #[test]
    fn a_fully_enabled_provider_collapses_to_its_glob() {
        let mut given = input(
            Some(&["a/one", "a/two", "b/three"]),
            &["a/one", "a/two", "b/three", "b/four"],
            vec![
                resolution("a/one", &["a/one"], None),
                resolution("a/two", &["a/two"], None),
                resolution("b/three", &["b/three"], None),
            ],
        );
        given.provider_globs = vec![
            ("a".to_string(), "a/*".to_string()),
            ("b".to_string(), "b/*".to_string()),
        ];
        // Switching nothing off, but writing: the whole provider becomes its glob.
        let edit = set_models_enabled(&given, &["a/one".to_string()], true);
        // `a` has two entries and a verified glob, so it collapses; `b` has only one.
        assert_eq!(
            patterns(&edit),
            Some(vec!["a/*".to_string(), "b/three".to_string()])
        );
    }

    #[test]
    fn a_lone_exact_reference_is_not_tidied_up() {
        let mut given = input(
            Some(&["a/one"]),
            &["a/one", "a/two"],
            vec![resolution("a/one", &["a/one"], None)],
        );
        given.provider_globs = vec![("a".to_string(), "a/*".to_string())];
        let edit = set_models_enabled(&given, &["a/one".to_string()], true);
        assert_eq!(patterns(&edit), Some(vec!["a/one".to_string()]));
        assert_eq!(edit, EnabledModelsEdit::ok(Some(vec!["a/one".to_string()]), false));
    }

    #[test]
    fn a_pin_keeps_a_provider_from_collapsing() {
        let mut given = input(
            Some(&["a/one:high", "a/two"]),
            &["a/one", "a/two"],
            vec![
                resolution("a/one:high", &["a/one"], Some("high")),
                resolution("a/two", &["a/two"], None),
            ],
        );
        given.provider_globs = vec![("a".to_string(), "a/*".to_string())];
        let edit = set_models_enabled(&given, &["a/two".to_string()], true);
        assert_eq!(
            patterns(&edit),
            Some(vec!["a/one:high".to_string(), "a/two".to_string()])
        );
    }

    #[test]
    fn a_setting_that_narrows_nothing_is_dropped() {
        let edit = set_models_enabled(
            &input(
                Some(&["a/*"]),
                &["a/one"],
                vec![resolution("a/*", &["a/one"], None)],
            ),
            &["a/one".to_string()],
            true,
        );
        assert_eq!(patterns(&edit), None);
        assert!(edit == EnabledModelsEdit::ok(None, true));
    }

    #[test]
    fn stale_patterns_are_kept_by_every_edit_but_prune() {
        let given = input(
            Some(&["a/one", "gone/*"]),
            &["a/one", "a/two"],
            vec![
                resolution("a/one", &["a/one"], None),
                resolution("gone/*", &[], None),
            ],
        );
        let edit = set_models_enabled(&given, &["a/two".to_string()], true);
        assert_eq!(
            patterns(&edit),
            Some(vec!["a/one".to_string(), "gone/*".to_string(), "a/two".to_string()])
        );
        let pruned = prune_stale_enabled_models(&given);
        // The stale entry goes; the survivor stays exactly as it was.
        assert_eq!(patterns(&pruned), Some(vec!["a/one".to_string()]));
        assert!(matches!(pruned, EnabledModelsEdit::Ok { changed: true, .. }));
    }

    #[test]
    fn pruning_a_fully_stale_list_drops_the_key() {
        let given = input(Some(&["gone/*"]), &["a/one"], vec![resolution("gone/*", &[], None)]);
        assert_eq!(prune_stale_enabled_models(&given), EnabledModelsEdit::ok(None, true));
        let nothing_stale = input(Some(&["a/*"]), &["a/one"], vec![resolution("a/*", &["a/one"], None)]);
        assert_eq!(
            prune_stale_enabled_models(&nothing_stale),
            EnabledModelsEdit::ok(Some(vec!["a/*".to_string()]), false)
        );
    }

    #[test]
    fn clearing_drops_the_key_and_says_whether_it_was_there() {
        let with = input(Some(&["a/*"]), &["a/one"], Vec::new());
        assert_eq!(clear_enabled_models(&with), EnabledModelsEdit::ok(None, true));
        let without = input(None, &["a/one"], Vec::new());
        assert_eq!(clear_enabled_models(&without), EnabledModelsEdit::ok(None, false));
    }

    #[test]
    fn renaming_a_model_carries_its_pin_over() {
        let renames = vec![ProviderRename {
            from: "stepfun/ddd".to_string(),
            to: "stepfun/ddd1".to_string(),
        }];
        assert_eq!(
            rename_model_patterns(
                Some(vec![
                    "stepfun/ddd".to_string(),
                    "stepfun/ddd:high".to_string(),
                    "stepfun/ddd:notalevel".to_string(),
                    "other/x".to_string(),
                ]),
                &renames
            ),
            Some(vec![
                "stepfun/ddd1".to_string(),
                "stepfun/ddd1:high".to_string(),
                "stepfun/ddd:notalevel".to_string(),
                "other/x".to_string(),
            ])
        );
        assert_eq!(rename_model_patterns(None, &renames), None);
        assert_eq!(
            rename_model_patterns(
                Some(vec!["a/b".to_string()]),
                &[ProviderRename {
                    from: String::new(),
                    to: "x".to_string()
                }]
            ),
            Some(vec!["a/b".to_string()])
        );
    }

    #[test]
    fn renaming_a_provider_rewrites_its_prefix_only() {
        let renames = vec![ProviderRename {
            from: "old".to_string(),
            to: "new".to_string(),
        }];
        assert_eq!(
            rename_provider_patterns(
                Some(vec![
                    "old/*".to_string(),
                    "old/m:high".to_string(),
                    "older/*".to_string(),
                    "keep/*".to_string(),
                ]),
                &renames
            ),
            Some(vec![
                "new/*".to_string(),
                "new/m:high".to_string(),
                "older/*".to_string(),
                "keep/*".to_string(),
            ])
        );
    }

    #[test]
    fn a_glob_reaching_into_another_provider_is_cut_back() {
        let given = input(
            Some(&["stepfun/*"]),
            &["stepfun/a", "commandcode/stepfun/Step-5-Preview"],
            vec![resolution(
                "stepfun/*",
                &["stepfun/a", "commandcode/stepfun/Step-5-Preview"],
                None,
            )],
        );
        let edit = constrain_provider_entries(&given);
        assert_eq!(patterns(&edit), Some(vec!["stepfun/a".to_string()]));
        assert_eq!(edit, EnabledModelsEdit::ok(Some(vec!["stepfun/a".to_string()]), true));
    }

    #[test]
    fn an_entry_inside_one_provider_is_left_alone() {
        let given = input(
            Some(&["stepfun/*"]),
            &["stepfun/a", "stepfun/b"],
            vec![resolution("stepfun/*", &["stepfun/a", "stepfun/b"], None)],
        );
        assert_eq!(
            constrain_provider_entries(&given),
            EnabledModelsEdit::ok(Some(vec!["stepfun/*".to_string()]), false)
        );
    }

    #[test]
    fn a_bare_model_id_that_looks_like_a_prefix_is_left_alone() {
        let given = input(
            Some(&["stepfun/Step-5"]),
            &["other/x"],
            vec![resolution("stepfun/Step-5", &["stepfun/Step-5"], None)],
        );
        assert_eq!(
            constrain_provider_entries(&given),
            EnabledModelsEdit::ok(Some(vec!["stepfun/Step-5".to_string()]), false)
        );
    }

    #[test]
    fn the_provider_kind_names_match_the_source() {
        assert_eq!(ProviderKind::Builtin.as_str(), "builtin");
        assert_eq!(ProviderKind::Custom.as_str(), "custom");
        assert_eq!(MODULE, "lib/enabled-models.ts");
    }
}
