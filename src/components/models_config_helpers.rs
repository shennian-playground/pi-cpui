//! Translated from pi-web components/models-config-helpers.ts.
//!
//! The draft-editing helpers behind the Models panel: cost rates, compat flags,
//! header rows, and the rename/reorder bookkeeping that tells a model id
//! change from an edit when `models.json` is saved.
//!
//! The source works on plain JS objects, whose key order is insertion order and
//! whose "missing" is `undefined`; here the same shapes are `Vec<(String, _)>`
//! (ordered, first-wins on duplicate names) and `Option`.
//!
//! TODO(untranslated): nothing of this file is React — every export is a pure
//! function. The one approximation is `Intl.Collator({ numeric: true,
//! sensitivity: "base" })` in `sortModelEntries`, replaced by
//! `compare_natural_case_insensitive` (same ordering for ASCII, no locale
//! tailoring).

/// `MODEL_COST_KEYS`.
pub const MODEL_COST_KEYS: [&str; 4] = ["input", "output", "cacheRead", "cacheWrite"];

/// `ModelCostRates`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModelCostRates {
    pub input: f64,
    pub output: f64,
    pub cache_read: f64,
    pub cache_write: f64,
}

/// `ModelCostDraft`: the four fields as typed.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ModelCostDraft {
    pub input: String,
    pub output: String,
    pub cache_read: String,
    pub cache_write: String,
}

/// A partial rate table: a key that is absent stays absent.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PartialModelCostRates {
    pub input: Option<f64>,
    pub output: Option<f64>,
    pub cache_read: Option<f64>,
    pub cache_write: Option<f64>,
}

/// `String(value)` for the rates: JS prints `3` for 3.0 and `0.14` for 0.14,
/// as Rust's `f64::to_string` does.
fn js_number_string(value: f64) -> String {
    value.to_string()
}

/// `cost?.input === undefined ? "" : String(cost.input)`, for the four keys.
pub fn model_cost_to_draft(cost: Option<&PartialModelCostRates>) -> ModelCostDraft {
    let field = |value: Option<f64>| value.map(js_number_string).unwrap_or_default();
    match cost {
        None => ModelCostDraft::default(),
        Some(cost) => ModelCostDraft {
            input: field(cost.input),
            output: field(cost.output),
            cache_read: field(cost.cache_read),
            cache_write: field(cost.cache_write),
        },
    }
}

/// `!value.trim()` -> 0, else `Number(value)` when finite and not negative.
pub fn parse_cost_field(value: &str) -> Option<f64> {
    if value.trim().is_empty() {
        return Some(0.0);
    }
    let parsed = js_number(value.trim())?;
    if parsed.is_finite() && parsed >= 0.0 {
        Some(parsed)
    } else {
        None
    }
}

/// `Number(value)` for the shapes the cost fields take (decimal, exponent,
/// `0x`/`0b`/`0o` prefixes, `Infinity`). Unlike JS, `""` is not 0 here — the
/// caller trims and checks first.
fn js_number(value: &str) -> Option<f64> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Some(0.0);
    }
    let sign = if trimmed.starts_with('-') { -1.0 } else { 1.0 };
    let body = trimmed.trim_start_matches(['+', '-']);
    let magnitude = if let Some(rest) = body.strip_prefix("0x").or_else(|| body.strip_prefix("0X")) {
        u64::from_str_radix(rest, 16).ok().map(|value| value as f64)
    } else if let Some(rest) = body.strip_prefix("0b").or_else(|| body.strip_prefix("0B")) {
        u64::from_str_radix(rest, 2).ok().map(|value| value as f64)
    } else if let Some(rest) = body.strip_prefix("0o").or_else(|| body.strip_prefix("0O")) {
        u64::from_str_radix(rest, 8).ok().map(|value| value as f64)
    } else if body == "Infinity" {
        Some(f64::INFINITY)
    } else {
        body.parse::<f64>().ok()
    }?;
    Some(sign * magnitude)
}

/// `hasModelCostDraftValue`: any field holds something other than spaces.
pub fn has_model_cost_draft_value(draft: &ModelCostDraft) -> bool {
    let values = [&draft.input, &draft.output, &draft.cache_read, &draft.cache_write];
    MODEL_COST_KEYS
        .iter()
        .zip(values)
        .any(|(_, value)| !value.trim().is_empty())
}

/// `parseCompleteModelCost`: nothing typed means no cost; a blank field counts
/// as 0, and any field that is not a finite non-negative number refuses the
/// whole table.
pub fn parse_complete_model_cost(draft: &ModelCostDraft) -> Option<ModelCostRates> {
    if !has_model_cost_draft_value(draft) {
        return None;
    }
    let input = parse_cost_field(&draft.input)?;
    let output = parse_cost_field(&draft.output)?;
    let cache_read = parse_cost_field(&draft.cache_read)?;
    let cache_write = parse_cost_field(&draft.cache_write)?;
    Some(ModelCostRates { input, output, cache_read, cache_write })
}

/// `CompatEntry`: the entry's `compat` record, kept in insertion order.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CompatEntry {
    pub compat: Vec<(String, bool)>,
}

impl CompatEntry {
    pub fn get(&self, key: &str) -> Option<bool> {
        self.compat.iter().find(|(name, _)| name == key).map(|(_, value)| *value)
    }

    fn set(&mut self, key: &str, value: bool) {
        match self.compat.iter_mut().find(|(name, _)| name == key) {
            Some((_, slot)) => *slot = value,
            None => self.compat.push((key.to_string(), value)),
        }
    }

    fn remove(&mut self, key: &str) {
        self.compat.retain(|(name, _)| name != key);
    }
}

/// `setCompatBool`: writes the key and keeps everything else.
pub fn set_compat_bool(entry: &CompatEntry, key: &str, value: bool) -> CompatEntry {
    let mut next = entry.clone();
    next.set(key, value);
    next
}

/// `setCompatFlag`: keeps the key only while it differs from what the entry
/// inherits, so switching back leaves no override behind. An absent `compat`
/// becomes absent again once its last key goes.
pub fn set_compat_flag(entry: &CompatEntry, key: &str, value: bool, inherited: bool) -> CompatEntry {
    if value != inherited {
        return set_compat_bool(entry, key, value);
    }
    if entry.get(key).is_none() {
        return entry.clone();
    }
    let mut next = entry.clone();
    next.remove(key);
    next
}

/// `HeaderRow`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeaderRow {
    pub id: u64,
    pub name: String,
    pub value: String,
}

/// `updateHeaderRow`: the row with that id takes the given fields.
pub fn update_header_row(
    rows: &[HeaderRow],
    id: u64,
    name: Option<&str>,
    value: Option<&str>,
) -> Vec<HeaderRow> {
    rows.iter()
        .map(|row| {
            if row.id != id {
                return row.clone();
            }
            HeaderRow {
                id: row.id,
                name: name.map(str::to_string).unwrap_or_else(|| row.name.clone()),
                value: value.map(str::to_string).unwrap_or_else(|| row.value.clone()),
            }
        })
        .collect()
}

/// `serializeHeaderRows`: named rows only, trimmed names, later rows winning a
/// repeated name but keeping the first one's position; nothing when no row has
/// a name.
pub fn serialize_header_rows(rows: &[HeaderRow]) -> Option<Vec<(String, String)>> {
    let mut headers: Vec<(String, String)> = Vec::new();
    for row in rows {
        let name = row.name.trim();
        if name.is_empty() {
            continue;
        }
        match headers.iter_mut().find(|(existing, _)| existing == name) {
            Some((_, value)) => *value = row.value.clone(),
            None => headers.push((name.to_string(), row.value.clone())),
        }
    }
    if headers.is_empty() {
        None
    } else {
        Some(headers)
    }
}

/// One `models.json` model entry (`id` required, `name` optional).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelEntry {
    pub id: String,
    pub name: Option<String>,
}

/// One provider entry of the draft.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProviderEntry {
    pub name: Option<String>,
    pub models: Option<Vec<ModelEntry>>,
}

/// `ModelsConfigDraft`: providers in file order.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ModelsConfigDraft {
    pub providers: Vec<(String, ProviderEntry)>,
}

impl ModelsConfigDraft {
    pub fn provider(&self, name: &str) -> Option<&ProviderEntry> {
        self.providers.iter().find(|(id, _)| id == name).map(|(_, provider)| provider)
    }

    pub fn provider_mut(&mut self, name: &str) -> Option<&mut ProviderEntry> {
        self.providers.iter_mut().find(|(id, _)| id == name).map(|(_, provider)| provider)
    }

    pub fn has_provider(&self, name: &str) -> bool {
        self.provider(name).is_some()
    }
}

/// `savedModelIds`: each provider's model ids by slot, in provider order.
pub fn saved_model_ids(config: &ModelsConfigDraft) -> Vec<(String, Vec<Option<String>>)> {
    config
        .providers
        .iter()
        .map(|(name, provider)| {
            let slots = provider
                .models
                .as_ref()
                .map(|models| models.iter().map(|model| Some(model.id.clone())).collect())
                .unwrap_or_default();
            (name.clone(), slots)
        })
        .collect()
}

/// `trackAddedModels`: appends `count` empty slots, ignoring a count of zero.
pub fn track_added_models(slots: &mut Vec<(String, Vec<Option<String>>)>, provider_name: &str, count: usize) {
    if count == 0 {
        return;
    }
    let existing = slots
        .iter()
        .find(|(name, _)| name == provider_name)
        .map(|(_, slots)| slots.clone())
        .unwrap_or_default();
    let mut next = existing;
    next.extend(std::iter::repeat(None).take(count));
    match slots.iter_mut().find(|(name, _)| name == provider_name) {
        Some((_, slot)) => *slot = next,
        None => slots.push((provider_name.to_string(), next)),
    }
}

/// `ModelOrderChange`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelOrderChange {
    pub config: ModelsConfigDraft,
    pub provider_name: String,
    pub order: Vec<usize>,
}

/// `reorderModelEntries`: applies `order` to the provider's models and moves
/// its saved slots along. Null when there are no models or nothing moves.
pub fn reorder_model_entries(
    config: &ModelsConfigDraft,
    slots: &mut Vec<(String, Vec<Option<String>>)>,
    provider_name: &str,
    order: &[usize],
) -> Option<ModelOrderChange> {
    let provider = config.provider(provider_name)?;
    let models = provider.models.as_ref()?;
    if order.iter().enumerate().all(|(position, index)| *index == position) {
        return None;
    }
    if let Some((_, saved)) = slots.iter_mut().find(|(name, _)| name == provider_name) {
        let next_saved: Vec<Option<String>> = order
            .iter()
            .map(|index| saved.get(*index).cloned().flatten())
            .collect();
        *saved = next_saved;
    }
    let mut next = config.clone();
    let models: Vec<ModelEntry> = order.iter().filter_map(|index| models.get(*index).cloned()).collect();
    if let Some(provider) = next.provider_mut(provider_name) {
        provider.models = Some(models);
    }
    Some(ModelOrderChange { config: next, provider_name: provider_name.to_string(), order: order.to_vec() })
}

/// `moveModelEntry`: moves one model to slot `to`; null when either slot is
/// outside the list.
pub fn move_model_entry(
    config: &ModelsConfigDraft,
    slots: &mut Vec<(String, Vec<Option<String>>)>,
    provider_name: &str,
    from: usize,
    to: usize,
) -> Option<ModelOrderChange> {
    let models = config.provider(provider_name).and_then(|provider| provider.models.as_ref());
    let length = models.map(|models| models.len()).unwrap_or(0);
    if from >= length || to >= length {
        return None;
    }
    let mut order: Vec<usize> = (0..length).collect();
    order.remove(from);
    order.insert(to.min(order.len()), from);
    reorder_model_entries(config, slots, provider_name, &order)
}

/// `modelDropIndex`: where a model dragged from `from` lands when dropped
/// before or after the row at `target`.
pub fn model_drop_index(from: usize, target: usize, after: bool) -> usize {
    if from < target {
        target
    } else {
        target + usize::from(after)
    }
}

/// `toggleModelSelection`: adds the row, or takes it out.
pub fn toggle_model_selection(selected: &[usize], index: usize) -> Vec<usize> {
    let mut next: Vec<usize> = selected.to_vec();
    if let Some(position) = next.iter().position(|slot| *slot == index) {
        next.remove(position);
    } else {
        next.push(index);
        next.sort_unstable();
    }
    next
}

/// `extendModelSelection`: adds the inclusive range between anchor and index.
pub fn extend_model_selection(selected: &[usize], anchor: usize, index: usize) -> Vec<usize> {
    let mut next: Vec<usize> = selected.to_vec();
    let start = anchor.min(index);
    let end = anchor.max(index);
    for slot in start..=end {
        if !next.contains(&slot) {
            next.push(slot);
        }
    }
    next.sort_unstable();
    next
}

/// `modifierClickSelection`: the inclusive range for Shift, both rows for a
/// plain modifier toggle.
pub fn modifier_click_selection(anchor: usize, index: usize, extend: bool) -> Vec<usize> {
    if extend {
        extend_model_selection(&[anchor], anchor, index)
    } else {
        let mut next = vec![anchor, index];
        next.sort_unstable();
        next.dedup();
        next
    }
}

/// `removeModelEntries`: drops the models at `indices` and their saved slots
/// together. Null when no index names a model.
pub fn remove_model_entries(
    config: &ModelsConfigDraft,
    slots: &mut Vec<(String, Vec<Option<String>>)>,
    provider_name: &str,
    indices: &[usize],
) -> Option<ModelsConfigDraft> {
    let models = config.provider(provider_name)?.models.as_ref()?.clone();
    let mut removal: Vec<usize> = indices.to_vec();
    removal.retain(|index| *index < models.len());
    removal.sort_unstable();
    removal.dedup();
    if removal.is_empty() {
        return None;
    }
    let mut next_models = models;
    if let Some((_, saved)) = slots.iter_mut().find(|(name, _)| name == provider_name) {
        for index in removal.iter().rev() {
            if *index < next_models.len() {
                next_models.remove(*index);
            }
            if *index < saved.len() {
                saved.remove(*index);
            }
        }
    } else {
        for index in removal.iter().rev() {
            if *index < next_models.len() {
                next_models.remove(*index);
            }
        }
    }
    let mut next = config.clone();
    if let Some(provider) = next.provider_mut(provider_name) {
        provider.models = if next_models.is_empty() { None } else { Some(next_models) };
    }
    Some(next)
}

/// `sortModelEntries`: sorts once by the sidebar label, natural and
/// case-insensitive. Null when already sorted.
pub fn sort_model_entries(
    config: &ModelsConfigDraft,
    slots: &mut Vec<(String, Vec<Option<String>>)>,
    provider_name: &str,
) -> Option<ModelOrderChange> {
    let models = config.provider(provider_name).and_then(|provider| provider.models.as_ref());
    let models = match models {
        Some(models) => models,
        None => return None,
    };
    let mut order: Vec<usize> = (0..models.len()).collect();
    order.sort_by(|left, right| {
        compare_natural_case_insensitive(
            &model_sidebar_label(&models[*left]),
            &model_sidebar_label(&models[*right]),
        )
    });
    reorder_model_entries(config, slots, provider_name, &order)
}

/// The ordering `Intl.Collator({ numeric: true, sensitivity: "base" })` gives
/// for the labels in `models.json`: digit runs compare by value, everything
/// else compares case-insensitively.
pub fn compare_natural_case_insensitive(left: &str, right: &str) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    let left_chars: Vec<char> = left.to_lowercase().chars().collect();
    let right_chars: Vec<char> = right.to_lowercase().chars().collect();
    let mut left_index = 0;
    let mut right_index = 0;
    while left_index < left_chars.len() && right_index < right_chars.len() {
        let left_char = left_chars[left_index];
        let right_char = right_chars[right_index];
        if left_char.is_ascii_digit() && right_char.is_ascii_digit() {
            let left_run = digit_run(&left_chars, left_index);
            let right_run = digit_run(&right_chars, right_index);
            let left_value = left_run.trim_start_matches('0');
            let right_value = right_run.trim_start_matches('0');
            let ordering = left_value
                .len()
                .cmp(&right_value.len())
                .then_with(|| left_value.cmp(right_value));
            if ordering != Ordering::Equal {
                return ordering;
            }
            left_index += left_run.len();
            right_index += right_run.len();
            continue;
        }
        let ordering = left_char.cmp(&right_char);
        if ordering != Ordering::Equal {
            return ordering;
        }
        left_index += 1;
        right_index += 1;
    }
    left_chars.len().cmp(&right_chars.len())
}

fn digit_run(chars: &[char], start: usize) -> String {
    chars[start..].iter().take_while(|character| character.is_ascii_digit()).collect()
}

/// `collectModelRenames`: the ids that changed in place, as `provider/id`
/// pairs. `from` keeps the provider id the file still spells, so the server can
/// rewrite the entry before it applies the provider renames.
pub fn collect_model_renames(
    config: &ModelsConfigDraft,
    slots: &[(String, Vec<Option<String>>)],
    provider_renames: &[(String, String)],
) -> Vec<(String, String)> {
    let original_provider = |name: &str| -> String {
        provider_renames
            .iter()
            .find(|(_, to)| to == name)
            .map(|(from, _)| from.clone())
            .unwrap_or_else(|| name.to_string())
    };
    let mut renames: Vec<(String, String)> = Vec::new();
    for (name, provider) in &config.providers {
        let saved = match slots.iter().find(|(slot_name, _)| slot_name == name) {
            Some((_, saved)) => saved,
            None => continue,
        };
        if let Some(models) = provider.models.as_ref() {
            for (index, model) in models.iter().enumerate() {
                let before = saved.get(index).cloned().flatten();
                let before = match before {
                    Some(before) if !before.is_empty() => before,
                    _ => continue,
                };
                if model.id.is_empty() || before == model.id {
                    continue;
                }
                renames.push((
                    format!("{}/{}", original_provider(name), before),
                    format!("{}/{}", name, model.id),
                ));
            }
        }
    }
    renames
}

/// `ProviderRenameTracking`: what the panel remembers between saves.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProviderRenameTracking {
    /// Provider ids as `models.json` has them on disk.
    pub saved_providers: Vec<String>,
    /// Saved provider id -> where renames since the last save moved it.
    pub renames: Vec<(String, String)>,
    /// Saved model ids per provider, keyed by the provider's current id.
    pub slots: Vec<(String, Vec<Option<String>>)>,
}

/// `savedProviderOf`: the saved id the draft provider `name` came from, or null
/// when it was added since the last save. A saved id already moved lives at its
/// new name, so a provider later given the freed id is not the original.
pub fn saved_provider_of(tracking: &ProviderRenameTracking, name: &str) -> Option<String> {
    if let Some((from, _)) = tracking.renames.iter().find(|(_, to)| to == name) {
        return Some(from.clone());
    }
    let moved = tracking.renames.iter().any(|(from, _)| from == name);
    if !moved && tracking.saved_providers.iter().any(|saved| saved == name) {
        Some(name.to_string())
    } else {
        None
    }
}

/// `renameProviderEntry`: moves a provider to a new id, keeping its place, and
/// records the move. Null when the provider is gone or the id is taken.
pub fn rename_provider_entry(
    config: &ModelsConfigDraft,
    tracking: &mut ProviderRenameTracking,
    old_name: &str,
    new_name: &str,
) -> Option<ModelsConfigDraft> {
    if !config.has_provider(old_name) {
        return None;
    }
    if old_name == new_name {
        return Some(config.clone());
    }
    if config.has_provider(new_name) {
        return None;
    }

    let original = saved_provider_of(tracking, old_name);
    match &original {
        Some(original) if original == new_name => {
            tracking.renames.retain(|(from, _)| from != original);
            tracking.saved_providers.retain(|saved| saved != original);
            tracking.slots.retain(|(slot, _)| slot != original && slot != old_name);
        }
        Some(original) => match tracking.renames.iter_mut().find(|(from, _)| from == original) {
            Some((_, to)) => *to = new_name.to_string(),
            None => tracking.renames.push((original.clone(), new_name.to_string())),
        },
        None => {}
    }
    if let Some(position) = tracking.slots.iter().position(|(name, _)| name == old_name) {
        let (_, saved) = tracking.slots.remove(position);
        tracking.slots.push((new_name.to_string(), saved));
    }

    let mut next = config.clone();
    if let Some(position) = next.providers.iter().position(|(name, _)| name == old_name) {
        let (_, provider) = next.providers.remove(position);
        next.providers.insert(position, (new_name.to_string(), provider));
    }
    Some(next)
}

/// `deleteProviderEntry`: removes a provider and forgets its rename and slot
/// tracking, so a later save does not rewrite `enabledModels` to the deleted id
/// or mistake a new provider with the old id for the deleted one.
pub fn delete_provider_entry(
    config: &ModelsConfigDraft,
    tracking: &mut ProviderRenameTracking,
    name: &str,
) -> ModelsConfigDraft {
    if let Some(original) = saved_provider_of(tracking, name) {
        tracking.renames.retain(|(from, _)| *from != original);
        tracking.saved_providers.retain(|saved| *saved != original);
    }
    tracking.slots.retain(|(slot, _)| slot != name);
    let mut next = config.clone();
    next.providers.retain(|(id, _)| id != name);
    next
}

/// Add provider's search: a provider matches by id or shown name,
/// case-insensitive; an empty search matches everything.
pub fn provider_matches_search(search: &str, id: &str, label: &str) -> bool {
    let query = search.trim().to_lowercase();
    query.is_empty() || label.to_lowercase().contains(&query) || id.to_lowercase().contains(&query)
}

/// `modelSidebarLabel`: the `models.json` name, else the id.
pub fn model_sidebar_label(model: &ModelEntry) -> String {
    match model.name.as_deref().map(str::trim) {
        Some(name) if !name.is_empty() => name.to_string(),
        _ => model.id.clone(),
    }
}

/// `providerSidebarLabel`: the `models.json` name, else the runtime's, else the
/// id.
pub fn provider_sidebar_label(provider_id: &str, provider: &ProviderEntry, runtime_name: Option<&str>) -> String {
    if let Some(name) = provider.name.as_deref().map(str::trim) {
        if !name.is_empty() {
            return name.to_string();
        }
    }
    if let Some(name) = runtime_name.map(str::trim) {
        if !name.is_empty() {
            return name.to_string();
        }
    }
    provider_id.to_string()
}

/// `setProviderDisplayName`: blank input removes the name so the label falls
/// back to the id; a new name goes first in the entry and typed spaces stay.
pub fn set_provider_display_name(provider: &ProviderEntry, value: &str) -> ProviderEntry {
    if value.trim().is_empty() {
        let mut next = provider.clone();
        next.name = None;
        return next;
    }
    let mut next = provider.clone();
    next.name = Some(value.to_string());
    next
}

/// `savedProviderNames`: each saved provider's `models.json` name, by id.
pub fn saved_provider_names(config: &ModelsConfigDraft) -> Vec<(String, String)> {
    config
        .providers
        .iter()
        .filter_map(|(id, provider)| provider.name.clone().map(|name| (id.clone(), name)))
        .collect()
}

/// `providerRuntimeName`: the runtime's name, unless it is the saved name
/// itself — a name cleared in the draft must not keep labelling the provider.
pub fn provider_runtime_name(runtime_name: Option<&str>, saved_name: Option<&str>) -> Option<String> {
    let saved = saved_name?;
    let runtime = runtime_name?;
    if runtime.trim() == saved.trim() {
        None
    } else {
        Some(runtime.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model(id: &str, name: Option<&str>) -> ModelEntry {
        ModelEntry { id: id.to_string(), name: name.map(str::to_string) }
    }

    fn config(providers: Vec<(&str, Vec<ModelEntry>)>) -> ModelsConfigDraft {
        ModelsConfigDraft {
            providers: providers
                .into_iter()
                .map(|(id, models)| (id.to_string(), ProviderEntry { name: None, models: Some(models) }))
                .collect(),
        }
    }

    #[test]
    fn models_config_helpers_matches_source() {
        assert_eq!(MODEL_COST_KEYS, ["input", "output", "cacheRead", "cacheWrite"]);
    }

    #[test]
    fn cost_draft_and_parse() {
        assert_eq!(model_cost_to_draft(None), ModelCostDraft::default());
        let draft = model_cost_to_draft(Some(&PartialModelCostRates {
            input: Some(3.0),
            output: None,
            cache_read: Some(0.14),
            cache_write: None,
        }));
        assert_eq!(draft.input, "3");
        assert_eq!(draft.output, "");
        assert_eq!(draft.cache_read, "0.14");

        assert!(has_model_cost_draft_value(&draft));
        assert!(!has_model_cost_draft_value(&ModelCostDraft::default()));
        assert_eq!(parse_complete_model_cost(&ModelCostDraft::default()), None);

        let complete = parse_complete_model_cost(&ModelCostDraft {
            input: "3".into(),
            output: " ".into(),
            cache_read: "0.14".into(),
            cache_write: "15".into(),
        })
        .unwrap();
        assert_eq!(complete.input, 3.0);
        assert_eq!(complete.output, 0.0);
        assert_eq!(complete.cache_write, 15.0);

        let negative = parse_complete_model_cost(&ModelCostDraft { input: "-1".into(), ..Default::default() });
        assert_eq!(negative, None);
        let junk = parse_complete_model_cost(&ModelCostDraft { input: "abc".into(), ..Default::default() });
        assert_eq!(junk, None);
    }

    #[test]
    fn compat_flags_keep_only_deviations() {
        let entry = CompatEntry::default();
        let set = set_compat_bool(&entry, "strict", true);
        assert_eq!(set.get("strict"), Some(true));
        let back = set_compat_flag(&set, "strict", false, false);
        assert_eq!(back.get("strict"), None);
        assert!(back.compat.is_empty());
        // A key the entry never had is left alone when the value is the inherited one.
        assert_eq!(set_compat_flag(&entry, "strict", false, false), entry);
        // A non-default inherited value keeps the flag while it differs.
        let kept = set_compat_flag(&entry, "strict", true, true);
        assert_eq!(kept.get("strict"), None);
        let set_inherited = set_compat_flag(&entry, "strict", false, true);
        assert_eq!(set_inherited.get("strict"), Some(false));
    }

    #[test]
    fn header_rows_update_and_serialize() {
        let rows = vec![
            HeaderRow { id: 1, name: " X ".into(), value: "a".into() },
            HeaderRow { id: 2, name: "".into(), value: "b".into() },
            HeaderRow { id: 3, name: "X".into(), value: "c".into() },
        ];
        let updated = update_header_row(&rows, 2, Some("Y"), Some("b2"));
        assert_eq!(updated[1].name, "Y");
        assert_eq!(updated[1].value, "b2");
        assert_eq!(updated[0], rows[0]);
        assert_eq!(
            serialize_header_rows(&rows),
            Some(vec![("X".to_string(), "c".to_string())])
        );
        assert_eq!(serialize_header_rows(&rows[1..2]), None);
    }

    #[test]
    fn saved_ids_tracking_and_reorder() {
        let draft = config(vec![("p", vec![model("a", None), model("b", None), model("c", None)])]);
        let mut slots = saved_model_ids(&draft);
        assert_eq!(slots[0].1, vec![Some("a".into()), Some("b".into()), Some("c".into())]);

        track_added_models(&mut slots, "p", 2);
        assert_eq!(slots[0].1.len(), 5);
        track_added_models(&mut slots, "p", 0);
        assert_eq!(slots[0].1.len(), 5);

        // Already in order: no change.
        assert_eq!(reorder_model_entries(&draft, &mut slots, "p", &[0, 1, 2]), None);

        let moved = move_model_entry(&draft, &mut slots, "p", 0, 2).unwrap();
        let ids: Vec<&str> = moved.config.provider("p").unwrap().models.as_ref().unwrap().iter().map(|m| m.id.as_str()).collect();
        assert_eq!(ids, ["b", "c", "a"]);
        assert_eq!(moved.order, vec![1, 2, 0]);
        // Slots moved with the models.
        assert_eq!(slots[0].1[..3], [Some("b".into()), Some("c".into()), Some("a".into())]);

        assert_eq!(move_model_entry(&draft, &mut slots, "p", 0, 5), None);
        assert_eq!(move_model_entry(&draft, &mut slots, "q", 0, 1), None);
    }

    #[test]
    fn drop_index_and_selection() {
        assert_eq!(model_drop_index(0, 1, false), 1);
        assert_eq!(model_drop_index(0, 1, true), 1);
        assert_eq!(model_drop_index(2, 0, false), 0);
        assert_eq!(model_drop_index(2, 0, true), 1);

        assert_eq!(toggle_model_selection(&[], 2), vec![2]);
        assert_eq!(toggle_model_selection(&[2], 2), Vec::<usize>::new());
        assert_eq!(extend_model_selection(&[5], 1, 3), vec![1, 2, 3, 5]);
        assert_eq!(modifier_click_selection(4, 1, true), vec![1, 2, 3, 4]);
        assert_eq!(modifier_click_selection(4, 1, false), vec![1, 4]);
    }

    #[test]
    fn removal_and_sorting() {
        let draft = config(vec![("p", vec![model("m10", None), model("m2", None), model("a", Some("A"))])]);
        let mut slots = saved_model_ids(&draft);
        assert_eq!(remove_model_entries(&draft, &mut slots, "p", &[]), None);
        assert_eq!(remove_model_entries(&draft, &mut slots, "p", &[9]), None);
        let removed = remove_model_entries(&draft, &mut slots, "p", &[0, 0, 2]).unwrap();
        let ids: Vec<&str> = removed.provider("p").unwrap().models.as_ref().unwrap().iter().map(|m| m.id.as_str()).collect();
        assert_eq!(ids, ["m2"]);
        assert_eq!(slots[0].1, vec![Some("m2".into())]);

        let draft = config(vec![("p", vec![model("m10", None), model("m2", None), model("a", Some("A"))])]);
        let mut slots = saved_model_ids(&draft);
        let sorted = sort_model_entries(&draft, &mut slots, "p").unwrap();
        let ids: Vec<&str> = sorted.config.provider("p").unwrap().models.as_ref().unwrap().iter().map(|m| m.id.as_str()).collect();
        // "A" (label of "a"), "m2", "m10" — natural order.
        assert_eq!(ids, ["a", "m2", "m10"]);
        assert_eq!(slots[0].1[0], Some("a".into()));
    }

    #[test]
    fn natural_compare_is_case_insensitive() {
        use std::cmp::Ordering;
        assert_eq!(compare_natural_case_insensitive("m2", "m10"), Ordering::Less);
        assert_eq!(compare_natural_case_insensitive("ABC", "abc"), Ordering::Equal);
        assert_eq!(compare_natural_case_insensitive("gpt-4", "gpt-4o"), Ordering::Less);
    }

    #[test]
    fn renames_and_provider_tracking() {
        let draft = config(vec![("p", vec![model("new", None)])]);
        let slots = vec![("p".to_string(), vec![Some("old".to_string())])];
        assert_eq!(
            collect_model_renames(&draft, &slots, &[("p0".to_string(), "p".to_string())]),
            vec![("p0/old".to_string(), "p/new".to_string())]
        );
        // Same id, empty id and a missing slot are not renames.
        let draft = config(vec![("p", vec![model("old", None), model("", None)])]);
        let slots = vec![("p".to_string(), vec![Some("old".to_string()), Some("x".to_string())])];
        assert!(collect_model_renames(&draft, &slots, &[]).is_empty());
        assert!(collect_model_renames(&draft, &[], &[]).is_empty());

        let draft = config(vec![("a", vec![]), ("b", vec![])]);
        let mut tracking = ProviderRenameTracking {
            saved_providers: vec!["a".into(), "b".into()],
            renames: Vec::new(),
            slots: vec![("a".into(), vec![Some("m".into())])],
        };
        let renamed = rename_provider_entry(&draft, &mut tracking, "a", "c").unwrap();
        assert_eq!(renamed.providers.iter().map(|(id, _)| id.as_str()).collect::<Vec<_>>(), ["c", "b"]);
        assert_eq!(tracking.renames, vec![("a".to_string(), "c".to_string())]);
        assert_eq!(tracking.slots, vec![("c".to_string(), vec![Some("m".to_string())])]);
        // A taken id or a missing provider refuses the move.
        assert_eq!(rename_provider_entry(&draft, &mut tracking, "a", "b"), None);
        assert_eq!(rename_provider_entry(&draft, &mut tracking, "zz", "y"), None);
        // Renaming back to the saved id forgets the move.
        let back = rename_provider_entry(&renamed, &mut tracking, "c", "a").unwrap();
        assert!(back.has_provider("a"));
        assert!(tracking.renames.is_empty());

        let deleted = delete_provider_entry(&renamed, &mut tracking, "c");
        assert!(!deleted.has_provider("c"));
        assert!(tracking.saved_providers.iter().all(|id| id != "a"));
        assert!(tracking.slots.is_empty());
    }

    #[test]
    fn search_and_labels() {
        assert!(provider_matches_search("", "openai", "OpenAI"));
        assert!(provider_matches_search("  OPEN ", "openai", "OpenAI"));
        assert!(provider_matches_search("ai", "openai", "x"));
        assert!(!provider_matches_search("zz", "openai", "OpenAI"));

        assert_eq!(model_sidebar_label(&model("id", Some(" Name "))), "Name");
        assert_eq!(model_sidebar_label(&model("id", Some("  "))), "id");
        assert_eq!(model_sidebar_label(&model("id", None)), "id");

        let provider = ProviderEntry { name: Some("  ".into()), models: None };
        assert_eq!(provider_sidebar_label("pid", &provider, Some(" Runtime ")), "Runtime");
        assert_eq!(provider_sidebar_label("pid", &provider, None), "pid");
        let named = ProviderEntry { name: Some("Shown".into()), models: None };
        assert_eq!(provider_sidebar_label("pid", &named, Some("Runtime")), "Shown");
    }

    #[test]
    fn display_name_and_runtime_name() {
        let provider = ProviderEntry { name: Some("Old".into()), models: None };
        assert_eq!(set_provider_display_name(&provider, "  ").name, None);
        assert_eq!(set_provider_display_name(&provider, " New ").name.as_deref(), Some(" New "));
        assert_eq!(
            saved_provider_names(&config(vec![("p", vec![])])),
            Vec::<(String, String)>::new()
        );
        assert_eq!(provider_runtime_name(Some("Same"), Some(" Same ")), None);
        assert_eq!(provider_runtime_name(Some("Other"), Some("Same")), Some("Other".into()));
        assert_eq!(provider_runtime_name(Some("Other"), None), None);
        assert_eq!(provider_runtime_name(None, Some("Same")), None);
    }
}
