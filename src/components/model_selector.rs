//! Translated from pi-web components/ModelSelector.tsx.
//!
//! The model picker: a button naming the current model, and a panel of the
//! models grouped by provider, with pi's `/model` "scoped | all" switch and a
//! filter. Options arrive in pi's `/model` order and are never re-sorted, or a
//! models.json provider loses the order its file gives it (#783).
//!
//! TODO(untranslated): ModelSelector and `OptionLabel` the React tree,
//! `SelectorRow` (components/SelectorRow.tsx), the outside-click and viewport
//! effects, `MutationObserver`, `window.visualViewport` and the inline styles.
//! What is translated: the filter, the grouping, the pick decision, the current
//! name, the button's title, the panel's geometry, the scope switch and every
//! message.

use crate::lib::lib_i18n_messages_en::message;

/// The toolbar variant: 32px on a desktop, 44px on a phone.
pub const MODEL_SELECTOR_MOBILE_HEIGHT: f32 = 44.0;
pub const MODEL_SELECTOR_DESKTOP_HEIGHT: f32 = 32.0;
/// The field variant's box.
pub const MODEL_SELECTOR_HEIGHT: f32 = 34.0;
pub const MODEL_SELECTOR_RADIUS: f32 = 5.0;
pub const MODEL_SELECTOR_FONT_SIZE: f32 = 12.0;
/// `MODEL_FILTER_THRESHOLD`: past this many options the filter shows.
pub const MODEL_FILTER_THRESHOLD: usize = 8;
/// The button's icon box, and the field's chevron.
pub const MODEL_ICON_SIZE: f32 = 11.0;
pub const MODEL_CHEVRON_SIZE: f32 = 12.0;
/// The busy spinner's stroke and period.
pub const MODEL_SPINNER_STROKE: f32 = 2.4;
pub const MODEL_SPINNER_PERIOD: &str = "0.8s";
/// The panel's placement.
pub const PANEL_GAP: f32 = 6.0;
pub const PANEL_EDGE_MARGIN: f32 = 8.0;
pub const PANEL_MIN_HEIGHT: f32 = 120.0;
pub const PANEL_MAX_HEIGHT_RATIO: f32 = 0.6;
pub const PANEL_Z_INDEX: u32 = 500;
pub const PANEL_MOBILE_MARGIN: f32 = 8.0;
/// The two panel animations.
pub const MOTION_OPEN_UP_CLASS: &str = "motion-open-up";
pub const MOTION_OPEN_DOWN_CLASS: &str = "motion-open-down";

/// The messages the picker reads.
pub const SELECT_MODEL_KEY: &str = "chat.selectModel";
pub const NO_MODELS_KEY: &str = "chat.noModels";
pub const SWITCHING_MODEL_KEY: &str = "chat.switchingModel";
pub const CHANGE_MODEL_KEY: &str = "chat.changeModel";
pub const NO_AVAILABLE_MODELS_KEY: &str = "chat.noAvailableModels";
pub const NO_MATCHING_MODELS_KEY: &str = "chat.noMatchingModels";
pub const SCOPE_ALL_KEY: &str = "chat.modelScopeAll";
pub const SCOPE_SCOPED_KEY: &str = "chat.modelScopeScoped";
pub const FILTER_MODELS_KEY: &str = "chat.filterModels";
pub const MODELS_LOADING_KEY: &str = "agents.modelsLoading";
pub const SAVE_DEFAULT_MODEL_KEY: &str = "chat.saveDefaultModel";
pub const DEFAULT_MODEL_KEY: &str = "chat.defaultModel";
pub const DEFAULT_KEY: &str = "i18n.default";

/// `ModelSelectorOption`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelSelectorOption {
    pub provider: String,
    /// The provider's display name; falls back to `provider` in the heading.
    pub provider_name: Option<String>,
    pub model_id: String,
    pub name: String,
}

impl ModelSelectorOption {
    pub fn new(provider: &str, model_id: &str, name: &str) -> Self {
        ModelSelectorOption {
            provider: provider.to_string(),
            provider_name: None,
            model_id: model_id.to_string(),
            name: name.to_string(),
        }
    }

    pub fn with_provider_name(mut self, provider_name: &str) -> Self {
        self.provider_name = Some(provider_name.to_string());
        self
    }
}

/// `ModelSelectorGroup`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelSelectorGroup {
    pub provider: String,
    pub provider_name: String,
    pub options: Vec<ModelSelectorOption>,
}

/// A `{ provider, modelId }` reference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelRef {
    pub provider: String,
    pub model_id: String,
}

impl ModelRef {
    pub fn new(provider: &str, model_id: &str) -> Self {
        ModelRef { provider: provider.to_string(), model_id: model_id.to_string() }
    }
}

/// `filterModelOptions`: the trimmed, lowercased query against the name, the
/// provider name, the id and `provider/id`; no query lists everything.
pub fn filter_model_options(options: &[ModelSelectorOption], query: &str) -> Vec<ModelSelectorOption> {
    let normalized = query.trim().to_lowercase();
    if normalized.is_empty() {
        return options.to_vec();
    }
    options
        .iter()
        .filter(|option| {
            let haystack = format!(
                "{} {} {} {}/{}",
                option.name,
                option.provider_name.as_deref().unwrap_or(""),
                option.model_id,
                option.provider,
                option.model_id
            );
            haystack.to_lowercase().contains(&normalized)
        })
        .cloned()
        .collect()
}

/// `groupModelOptions`: groups in first-appearance order; never re-sorts. A
/// group first named after its provider takes a later option's real name.
pub fn group_model_options(options: &[ModelSelectorOption]) -> Vec<ModelSelectorGroup> {
    let mut groups: Vec<ModelSelectorGroup> = Vec::new();
    for option in options {
        match groups.iter_mut().find(|group| group.provider == option.provider) {
            Some(existing) => {
                existing.options.push(option.clone());
                let trimmed = option.provider_name.as_deref().map(str::trim).unwrap_or("");
                if existing.provider_name == existing.provider && !trimmed.is_empty() {
                    existing.provider_name = trimmed.to_string();
                }
            }
            None => {
                let trimmed = option.provider_name.as_deref().map(str::trim).unwrap_or("");
                groups.push(ModelSelectorGroup {
                    provider: option.provider.clone(),
                    provider_name: if trimmed.is_empty() { option.provider.clone() } else { trimmed.to_string() },
                    options: vec![option.clone()],
                });
            }
        }
    }
    groups
}

/// `isListed`: the option in that list, if any.
pub fn is_listed<'a>(list: Option<&'a [ModelSelectorOption]>, reference: &ModelRef) -> Option<&'a ModelSelectorOption> {
    list?.iter().find(|option| option.model_id == reference.model_id && option.provider == reference.provider)
}

/// `showFilter = Boolean(onShowAll) || options.length > MODEL_FILTER_THRESHOLD`.
pub fn model_selector_show_filter(has_show_all: bool, option_count: usize) -> bool {
    has_show_all || option_count > MODEL_FILTER_THRESHOLD
}

/// `switchScope`: the owner loads every model when the scope widens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScopeSwitch {
    pub calls_show_all: bool,
    pub show_all: bool,
}

pub fn switch_scope(show_all: bool) -> ScopeSwitch {
    ScopeSwitch { calls_show_all: !show_all, show_all: !show_all }
}

/// What a picked row does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelPick {
    /// `onChange(provider, modelId)`: another model, or any pick while the
    /// current one was chosen automatically.
    Change { provider: String, model_id: String },
    /// `onReselect?.(provider, modelId)`: the current model again.
    Reselect { provider: String, model_id: String },
    /// Neither callback is set: the menu closes and nothing changes.
    Nothing,
}

/// `chooseModelOption`: a picked row closes the menu and clears the filter
/// first, then changes or reapplies the model.
pub fn choose_model_option(
    option: &ModelSelectorOption,
    value: Option<&ModelRef>,
    is_auto_selection: bool,
    has_reselect: bool,
) -> ModelPick {
    let active = value
        .is_some_and(|value| option.model_id == value.model_id && option.provider == value.provider);
    if !active || is_auto_selection {
        ModelPick::Change { provider: option.provider.clone(), model_id: option.model_id.clone() }
    } else if has_reselect {
        ModelPick::Reselect { provider: option.provider.clone(), model_id: option.model_id.clone() }
    } else {
        ModelPick::Nothing
    }
}

/// The selector's own props, as far as its decisions need them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelSelectorProps {
    pub options: Vec<ModelSelectorOption>,
    pub value: Option<ModelRef>,
    pub on_reselect: bool,
    pub on_clear: bool,
    pub empty_label: Option<String>,
    pub selected_label: Option<String>,
    pub disabled: bool,
    pub busy: bool,
    pub is_auto_selection: bool,
    pub aria_label: Option<String>,
    pub is_field: bool,
    pub placement_up: bool,
    pub default_value: Option<ModelRef>,
    pub on_set_default: bool,
    pub all_options: Option<Vec<ModelSelectorOption>>,
    pub on_show_all: bool,
}

impl ModelSelectorProps {
    pub fn new(options: Vec<ModelSelectorOption>) -> Self {
        ModelSelectorProps {
            options,
            value: None,
            on_reselect: false,
            on_clear: false,
            empty_label: None,
            selected_label: None,
            disabled: false,
            busy: false,
            is_auto_selection: false,
            aria_label: None,
            is_field: false,
            placement_up: true,
            default_value: None,
            on_set_default: false,
            all_options: None,
            on_show_all: false,
        }
    }
}

/// `locked = disabled || busy`.
pub fn model_selector_locked(props: &ModelSelectorProps) -> bool {
    props.disabled || props.busy
}

/// `showFilter`.
pub fn show_filter(props: &ModelSelectorProps) -> bool {
    model_selector_show_filter(props.on_show_all, props.options.len())
}

/// The listed options: every model once loaded, else the scoped ones.
pub fn listed_options<'a>(props: &'a ModelSelectorProps, show_all: bool) -> Option<&'a [ModelSelectorOption]> {
    if show_all {
        props.all_options.as_deref()
    } else {
        Some(props.options.as_slice())
    }
}

/// The button's name: the owner's label, else the listed model's name, else its
/// id, else the empty label, else "Select model" (or "No models").
pub fn current_name(props: &ModelSelectorProps, show_all: bool) -> String {
    if let Some(selected) = &props.selected_label {
        return selected.clone();
    }
    if let Some(value) = &props.value {
        let listed = listed_options(props, show_all);
        let found = is_listed(listed, value)
            .or_else(|| is_listed(props.all_options.as_deref(), value));
        return found.map(|option| option.name.clone()).unwrap_or_else(|| value.model_id.clone());
    }
    if let Some(empty) = &props.empty_label {
        return empty.clone();
    }
    if !props.options.is_empty() {
        message(SELECT_MODEL_KEY).unwrap_or(SELECT_MODEL_KEY).to_string()
    } else {
        message(NO_MODELS_KEY).unwrap_or(NO_MODELS_KEY).to_string()
    }
}

/// The button's `title`.
pub fn button_title(props: &ModelSelectorProps, show_all: bool) -> String {
    if props.busy {
        return message(SWITCHING_MODEL_KEY).unwrap_or(SWITCHING_MODEL_KEY).to_string();
    }
    if model_selector_locked(props) {
        return current_name(props, show_all);
    }
    if !props.options.is_empty() || props.on_clear {
        message(CHANGE_MODEL_KEY).unwrap_or(CHANGE_MODEL_KEY).to_string()
    } else {
        message(NO_AVAILABLE_MODELS_KEY).unwrap_or(NO_AVAILABLE_MODELS_KEY).to_string()
    }
}

/// The empty list's line: the models are loading, nothing matches the filter,
/// or there are none.
pub fn empty_list_text(props: &ModelSelectorProps, show_all: bool, filter: &str) -> String {
    let listed = listed_options(props, show_all);
    if listed.is_none() {
        message(MODELS_LOADING_KEY).unwrap_or(MODELS_LOADING_KEY).to_string()
    } else if !filter.trim().is_empty() {
        message(NO_MATCHING_MODELS_KEY).unwrap_or(NO_MATCHING_MODELS_KEY).to_string()
    } else {
        message(NO_AVAILABLE_MODELS_KEY).unwrap_or(NO_AVAILABLE_MODELS_KEY).to_string()
    }
}

/// `className={`model-selector is-${variant}${locked ? " is-disabled" : ""}`}`.
pub fn model_selector_class_name(is_field: bool, locked: bool) -> String {
    let mut class = format!("model-selector is-{}", if is_field { "field" } else { "toolbar" });
    if locked {
        class.push_str(" is-disabled");
    }
    class
}

/// The button's box: the field variant's, or the toolbar's (taller on a phone).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModelButtonBox {
    pub height: f32,
    pub padding_vertical: f32,
    pub padding_horizontal: f32,
    pub radius: f32,
    pub gap: f32,
    pub max_width: Option<f32>,
    pub full_width: bool,
}

pub fn model_button_box(is_field: bool, is_mobile: bool) -> ModelButtonBox {
    if is_field {
        ModelButtonBox {
            height: MODEL_SELECTOR_HEIGHT,
            padding_vertical: 0.0,
            padding_horizontal: 9.0,
            radius: MODEL_SELECTOR_RADIUS,
            gap: 7.0,
            max_width: None,
            full_width: true,
        }
    } else {
        ModelButtonBox {
            height: if is_mobile { MODEL_SELECTOR_MOBILE_HEIGHT } else { MODEL_SELECTOR_DESKTOP_HEIGHT },
            padding_vertical: 8.0,
            padding_horizontal: if is_mobile { 10.0 } else { 12.0 },
            radius: 9.0,
            gap: 6.0,
            max_width: if is_mobile { None } else { Some(220.0) },
            full_width: is_mobile,
        }
    }
}

/// The trigger's box, in visual-viewport coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnchorRect {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
    pub width: f32,
}

/// The panel's placement. Fixed coordinates belong to the layout viewport,
/// which a phone keyboard does not shrink and a pinch zoom can pan past, so
/// this measures from the visible part's edges.
#[derive(Debug, Clone, PartialEq)]
pub struct PanelPlacement {
    pub open_above: bool,
    pub top: f32,
    pub transform: Option<&'static str>,
    pub left: f32,
    pub width: f32,
    pub min_width: Option<f32>,
    pub max_width: Option<f32>,
    pub max_height: f32,
    pub class: &'static str,
}

/// The visible part of the page: `window.visualViewport`, else the window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VisualViewport {
    pub offset_top: f32,
    pub offset_left: f32,
    pub height: f32,
    pub width: f32,
}

pub fn panel_placement(
    anchor: AnchorRect,
    viewport: VisualViewport,
    is_mobile: bool,
    placement_up: bool,
) -> PanelPlacement {
    let above_end = (anchor.top - PANEL_GAP).min(viewport.offset_top + viewport.height - 8.0);
    let space_above = above_end - viewport.offset_top - PANEL_EDGE_MARGIN;
    let space_below = viewport.offset_top + viewport.height - anchor.bottom - PANEL_GAP - PANEL_EDGE_MARGIN;
    let open_above = placement_up || space_above > space_below;
    let max_height = PANEL_MIN_HEIGHT.max((if open_above { space_above } else { space_below }).min((viewport.height as f64 * 0.6) as f32));
    let (top, transform) =
        if open_above { (above_end, Some("translateY(-100%)")) } else { (anchor.bottom + PANEL_GAP, None) };
    if is_mobile {
        PanelPlacement {
            open_above,
            top,
            transform,
            left: viewport.offset_left + PANEL_MOBILE_MARGIN,
            width: (viewport.width - PANEL_MOBILE_MARGIN * 2.0).max(0.0),
            min_width: None,
            max_width: None,
            max_height,
            class: if open_above { MOTION_OPEN_UP_CLASS } else { MOTION_OPEN_DOWN_CLASS },
        }
    } else {
        PanelPlacement {
            open_above,
            top,
            transform,
            left: anchor.left,
            width: anchor.width,
            min_width: Some(anchor.width),
            max_width: Some(anchor.width.max(viewport.width - anchor.left - PANEL_EDGE_MARGIN)),
            max_height,
            class: if open_above { MOTION_OPEN_UP_CLASS } else { MOTION_OPEN_DOWN_CLASS },
        }
    }
}

/// The trigger's keydown: Escape closes the open menu, swallowing the key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TriggerKey {
    None,
    CloseAndSwallow,
}

pub fn trigger_key(key: &str, open: bool) -> TriggerKey {
    if key == "Escape" && open {
        TriggerKey::CloseAndSwallow
    } else {
        TriggerKey::None
    }
}

/// The filter's keydown: Tab switches the scope, when there is one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterKey {
    None,
    SwitchScope,
}

pub fn filter_key(key: &str, has_show_all: bool) -> FilterKey {
    if has_show_all && key == "Tab" {
        FilterKey::SwitchScope
    } else {
        FilterKey::None
    }
}

/// The trigger's click: it always closes on an open menu, clearing the filter;
/// on a closed one it opens and starts on the scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TriggerClick {
    pub open: bool,
    pub clear_filter: bool,
    pub reset_scope: bool,
}

pub fn trigger_click(open: bool) -> TriggerClick {
    TriggerClick { open: !open, clear_filter: open, reset_scope: !open }
}

/// Whether a group's heading shows: only with more than one group.
pub fn shows_group_heading(group_count: usize) -> bool {
    group_count > 1
}

/// Whether the "clear" row shows: the owner allows it and nothing is typed.
pub fn shows_clear_row(on_clear: bool, filter: &str) -> bool {
    on_clear && filter.trim().is_empty()
}

/// Whether a row gets a star: the owner saves defaults, and only from the
/// scope — `PUT /api/models/default` refuses others.
pub fn row_star_visible(props: &ModelSelectorProps, show_all: bool, option: &ModelSelectorOption) -> bool {
    props.on_set_default
        && (!show_all
            || is_listed(
                Some(props.options.as_slice()),
                &ModelRef::new(&option.provider, &option.model_id),
            )
            .is_some())
}

/// Whether that star is filled: the row is the model new sessions start with.
pub fn row_star_is_default(props: &ModelSelectorProps, option: &ModelSelectorOption) -> bool {
    props.default_value.as_ref().is_some_and(|default| {
        option.model_id == default.model_id && option.provider == default.provider
    })
}

/// Whether the scope switch shows at all.
pub fn shows_scope_switch(on_show_all: bool) -> bool {
    on_show_all
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options() -> Vec<ModelSelectorOption> {
        vec![
            ModelSelectorOption::new("anthropic", "claude-sonnet-4", "Claude Sonnet 4")
                .with_provider_name("Anthropic"),
            ModelSelectorOption::new("anthropic", "claude-opus-4", "Claude Opus 4").with_provider_name("Anthropic"),
            ModelSelectorOption::new("openai", "gpt-5", "GPT-5").with_provider_name("OpenAI"),
        ]
    }

    #[test]
    fn model_selector_matches_source() {
        assert_eq!(MODEL_FILTER_THRESHOLD, 8);
        assert_eq!(MODEL_SELECTOR_HEIGHT, 34.0);
        assert_eq!(MODEL_SELECTOR_DESKTOP_HEIGHT, 32.0);
        assert_eq!(MODEL_SELECTOR_MOBILE_HEIGHT, 44.0);
        assert_eq!(message(SELECT_MODEL_KEY), Some("Select model"));
        assert_eq!(message(NO_MODELS_KEY), Some("No models"));
        assert_eq!(message(SWITCHING_MODEL_KEY), Some("Switching model"));
        assert_eq!(message(CHANGE_MODEL_KEY), Some("Change model"));
        assert_eq!(message(NO_AVAILABLE_MODELS_KEY), Some("No available models"));
        assert_eq!(message(NO_MATCHING_MODELS_KEY), Some("No matching models"));
        assert_eq!(message(SCOPE_ALL_KEY), Some("all"));
        assert_eq!(message(SCOPE_SCOPED_KEY), Some("scoped"));
        assert_eq!(message(FILTER_MODELS_KEY), Some("Filter models…"));
        assert_eq!(message(MODELS_LOADING_KEY), Some("Loading models..."));
        assert_eq!(message(SAVE_DEFAULT_MODEL_KEY), Some("Use and save as default for new chats"));
        assert_eq!(message(DEFAULT_MODEL_KEY), Some("Default model for new chats"));
        assert_eq!(message(DEFAULT_KEY), Some("Default"));
    }

    #[test]
    fn filtering_matches_the_source_haystack() {
        let all = options();
        assert_eq!(filter_model_options(&all, "").len(), 3);
        assert_eq!(filter_model_options(&all, "   ").len(), 3);
        assert_eq!(filter_model_options(&all, "sonnet").len(), 1);
        // The provider name is searched too, case-insensitively.
        assert_eq!(filter_model_options(&all, "OPENAI").len(), 1);
        assert_eq!(filter_model_options(&all, "openai/gpt-5").len(), 1);
        assert_eq!(filter_model_options(&all, "gpt-5").len(), 1);
        assert_eq!(filter_model_options(&all, "claude").len(), 2);
        assert!(filter_model_options(&all, "gemini").is_empty());
    }

    #[test]
    fn grouping_keeps_first_appearance_order() {
        let groups = group_model_options(&options());
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].provider, "anthropic");
        assert_eq!(groups[0].provider_name, "Anthropic");
        assert_eq!(groups[0].options.len(), 2);
        assert_eq!(groups[1].provider, "openai");
        assert_eq!(groups[1].options[0].model_id, "gpt-5");

        // No provider name: the provider is the heading.
        let unnamed = vec![ModelSelectorOption::new("local", "m", "Local")];
        assert_eq!(group_model_options(&unnamed)[0].provider_name, "local");

        // A group first named after its provider takes a later option's name.
        let late = vec![
            ModelSelectorOption::new("zai", "a", "A"),
            ModelSelectorOption::new("zai", "b", "B").with_provider_name("  Z.ai  "),
        ];
        let groups = group_model_options(&late);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].provider_name, "Z.ai");
        assert_eq!(groups[0].options.len(), 2);
    }

    #[test]
    fn picking_a_row() {
        let option = options()[0].clone();
        let value = ModelRef::new("anthropic", "claude-sonnet-4");
        assert_eq!(
            choose_model_option(&option, None, false, false),
            ModelPick::Change { provider: "anthropic".into(), model_id: "claude-sonnet-4".into() }
        );
        assert_eq!(
            choose_model_option(&option, Some(&value), false, true),
            ModelPick::Reselect { provider: "anthropic".into(), model_id: "claude-sonnet-4".into() }
        );
        assert_eq!(choose_model_option(&option, Some(&value), false, false), ModelPick::Nothing);
        // A pick while the current model was chosen automatically changes it.
        assert_eq!(
            choose_model_option(&option, Some(&value), true, true),
            ModelPick::Change { provider: "anthropic".into(), model_id: "claude-sonnet-4".into() }
        );
        // Another model of the same provider.
        let other = options()[1].clone();
        assert!(matches!(
            choose_model_option(&other, Some(&value), false, true),
            ModelPick::Change { .. }
        ));
    }

    #[test]
    fn the_button_name_and_title() {
        let mut props = ModelSelectorProps::new(options());
        assert_eq!(current_name(&props, false), "Select model");
        props.value = Some(ModelRef::new("openai", "gpt-5"));
        assert_eq!(current_name(&props, false), "GPT-5");
        // An id that is not listed shows as it is.
        props.value = Some(ModelRef::new("openai", "gpt-4.1"));
        assert_eq!(current_name(&props, false), "gpt-4.1");
        props.selected_label = Some("GPT-5 mini".into());
        assert_eq!(current_name(&props, false), "GPT-5 mini");
        props.selected_label = None;
        props.value = None;
        props.empty_label = Some("Choose one".into());
        assert_eq!(current_name(&props, false), "Choose one");
        props.empty_label = None;
        props.options = Vec::new();
        assert_eq!(current_name(&props, false), "No models");

        let props = ModelSelectorProps::new(options());
        assert_eq!(button_title(&props, false), "Change model");
        let mut props = props;
        props.options = Vec::new();
        assert_eq!(button_title(&props, false), "No available models");
        props.on_clear = true;
        assert_eq!(button_title(&props, false), "Change model");
        props.busy = true;
        assert_eq!(button_title(&props, false), "Switching model");
        props.busy = false;
        props.disabled = true;
        props.options = options();
        assert_eq!(button_title(&props, false), "Select model");
    }

    #[test]
    fn listed_scope_and_empty_lines() {
        let mut props = ModelSelectorProps::new(options());
        assert_eq!(listed_options(&props, true), None);
        assert_eq!(listed_options(&props, false).map(<[ModelSelectorOption]>::len), Some(3));
        props.all_options = Some(options());
        assert_eq!(listed_options(&props, true).map(<[ModelSelectorOption]>::len), Some(3));
        assert_eq!(empty_list_text(&props, false, ""), "No available models");
        assert_eq!(empty_list_text(&props, false, "gpt"), "No matching models");
        assert_eq!(empty_list_text(&props, true, ""), "No available models");
        props.all_options = None;
        assert_eq!(empty_list_text(&props, true, ""), "Loading models...");
        assert!(!show_filter(&ModelSelectorProps::new(options())));
        assert!(show_filter(&ModelSelectorProps::new(vec![ModelSelectorOption::new("p", "m", "M"); 9])));
        let mut scoped = ModelSelectorProps::new(options());
        scoped.on_show_all = true;
        assert!(show_filter(&scoped));
    }

    #[test]
    fn scope_switch_and_keys() {
        assert_eq!(switch_scope(false), ScopeSwitch { calls_show_all: true, show_all: true });
        assert_eq!(switch_scope(true), ScopeSwitch { calls_show_all: false, show_all: false });
        assert_eq!(trigger_key("Escape", true), TriggerKey::CloseAndSwallow);
        assert_eq!(trigger_key("Escape", false), TriggerKey::None);
        assert_eq!(trigger_key("Enter", true), TriggerKey::None);
        assert_eq!(filter_key("Tab", true), FilterKey::SwitchScope);
        assert_eq!(filter_key("Tab", false), FilterKey::None);
        assert_eq!(filter_key("Escape", true), FilterKey::None);
        assert_eq!(trigger_click(false), TriggerClick { open: true, clear_filter: false, reset_scope: true });
        assert_eq!(trigger_click(true), TriggerClick { open: false, clear_filter: true, reset_scope: false });
    }

    #[test]
    fn classes_boxes_and_rows() {
        assert_eq!(model_selector_class_name(false, false), "model-selector is-toolbar");
        assert_eq!(model_selector_class_name(true, true), "model-selector is-field is-disabled");
        let desktop = model_button_box(false, false);
        assert_eq!(desktop.height, 32.0);
        assert_eq!(desktop.max_width, Some(220.0));
        assert!(!desktop.full_width);
        let phone = model_button_box(false, true);
        assert_eq!(phone.height, 44.0);
        assert_eq!(phone.max_width, None);
        assert!(phone.full_width);
        let field = model_button_box(true, false);
        assert_eq!(field.height, 34.0);
        assert_eq!(field.radius, 5.0);
        assert!(field.full_width);

        assert!(!shows_group_heading(1));
        assert!(shows_group_heading(2));
        assert!(shows_clear_row(true, "  "));
        assert!(!shows_clear_row(true, "gpt"));
        assert!(!shows_clear_row(false, ""));
        assert!(shows_scope_switch(true));
        assert!(!shows_scope_switch(false));

        let mut props = ModelSelectorProps::new(options());
        assert!(!row_star_visible(&props, false, &options()[0]));
        props.on_set_default = true;
        props.default_value = Some(ModelRef::new("openai", "gpt-5"));
        assert!(row_star_visible(&props, false, &options()[0]));
        // In the "all" scope only the scoped options can be saved.
        let unscoped = ModelSelectorOption::new("google", "gemini-3", "Gemini 3");
        assert!(row_star_visible(&props, true, &options()[0]));
        assert!(!row_star_visible(&props, true, &unscoped));
        assert!(row_star_is_default(&props, &options()[2]));
        assert!(!row_star_is_default(&props, &options()[0]));
    }

    #[test]
    fn panel_placement_rules() {
        let viewport = VisualViewport { offset_top: 0.0, offset_left: 0.0, height: 800.0, width: 1200.0 };
        let anchor = AnchorRect { top: 700.0, right: 300.0, bottom: 732.0, left: 100.0, width: 200.0 };
        let placement = panel_placement(anchor, viewport, false, true);
        assert!(placement.open_above);
        assert_eq!(placement.top, 694.0);
        assert_eq!(placement.transform, Some("translateY(-100%)"));
        assert_eq!(placement.class, "motion-open-up");
        assert_eq!(placement.left, 100.0);
        assert_eq!(placement.min_width, Some(200.0));
        assert_eq!(placement.max_width, Some(1092.0));
        // 694 - 0 - 8 = 686, capped at 800 * 0.6 = 480.
        assert_eq!(placement.max_height, 480.0);

        // "auto" goes below when there is more room there.
        let anchor = AnchorRect { top: 40.0, right: 300.0, bottom: 72.0, left: 100.0, width: 200.0 };
        let placement = panel_placement(anchor, viewport, false, false);
        assert!(!placement.open_above);
        assert_eq!(placement.top, 78.0);
        assert_eq!(placement.transform, None);
        assert_eq!(placement.class, "motion-open-down");
        // Below: 800 - 72 - 6 - 8 = 714, capped at 480.
        assert_eq!(placement.max_height, 480.0);

        // A phone panel spans the visible width.
        let phone = panel_placement(anchor, viewport, true, true);
        assert_eq!(phone.left, 8.0);
        assert_eq!(phone.width, 1184.0);
        assert_eq!(phone.min_width, None);
        assert_eq!(phone.max_width, None);

        // A short viewport keeps the 120px floor.
        let short = VisualViewport { offset_top: 0.0, offset_left: 0.0, height: 160.0, width: 360.0 };
        assert_eq!(panel_placement(anchor, short, true, false).max_height, 120.0);

        // A trigger the keyboard covers still ends above the keyboard.
        let covered = VisualViewport { offset_top: 0.0, offset_left: 0.0, height: 300.0, width: 360.0 };
        let anchor = AnchorRect { top: 400.0, right: 360.0, bottom: 432.0, left: 0.0, width: 360.0 };
        let placement = panel_placement(anchor, covered, true, true);
        assert_eq!(placement.top, 292.0);
        assert!(placement.open_above);
    }
}
