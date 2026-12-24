//! Translated from pi-web components/ModelContextWindow.tsx.
//!
//! Like custom-model fields, this edits the Models panel's draft, not the file.
//! Blank means no override; the placeholder is the window pi resolves now.
//!
//! TODO(untranslated): ModelContextWindow the `<input>` element — React form
//! element and DOM events have no Rust equivalent. The draft/override
//! decision (`invalid`, displayed value, placeholder, change value) is
//! translated below.

use crate::lib::lib_i18n_format::interpolate_message;
use crate::lib::lib_i18n_messages_en::message;
use crate::lib::model_context::parse_context_window_text;

pub const MODEL_CONTEXT_WINDOW_COMPONENT: &str = "ModelContextWindow";
/// `type="text" inputMode="numeric" className="model-context-input"`.
pub const MODEL_CONTEXT_INPUT_CLASS: &str = "model-context-input";
pub const MODEL_CONTEXT_INPUT_TYPE: &str = "text";
pub const MODEL_CONTEXT_INPUT_MODE: &str = "numeric";
/// `title={t("models.contextWindow")}`.
pub const MODEL_CONTEXT_TITLE_KEY: &str = "models.contextWindow";
/// `aria-label={t("models.contextForModel", { model: modelName })}`.
pub const MODEL_CONTEXT_LABEL_KEY: &str = "models.contextForModel";

/// The resolved props of one ModelContextWindow render.
#[derive(Debug, Clone, PartialEq)]
pub struct ModelContextWindowSpec {
    /// `value={value === undefined ? "" : String(value)}`.
    pub value: String,
    /// `placeholder={effective === undefined ? undefined : String(effective)}`.
    pub placeholder: Option<String>,
    /// `aria-invalid={invalid || undefined}`; `invalid` is
    /// `value !== undefined && parseContextWindow(value) === undefined`.
    pub invalid: bool,
    pub aria_label: String,
    pub title_key: &'static str,
    pub described_by: Option<String>,
    pub disabled: bool,
}

/// `aria-label`: the message with `{model}` replaced.
///
/// TODO(untranslated): `useI18n().t` locale switching — this resolves against
/// the English message table (the default locale); a locale-aware `t` lives in
/// the i18n layer.
pub fn model_context_aria_label(model_name: &str) -> String {
    let template = message(MODEL_CONTEXT_LABEL_KEY).unwrap_or(MODEL_CONTEXT_LABEL_KEY);
    interpolate_message(template, &[("model", model_name)])
}

/// `invalid`: a present draft that `parseContextWindow` rejects.
pub fn model_context_invalid(value: Option<&str>) -> bool {
    match value {
        Some(value) if value.trim().is_empty() => false,
        Some(value) => parse_context_window_text(value).is_none(),
        None => false,
    }
}

/// `value === undefined ? "" : String(value)` — a present draft is shown as is.
pub fn model_context_display_value(value: Option<&str>) -> String {
    value.unwrap_or("").to_string()
}

/// Resolve the whole render, mirroring the destructured props.
pub fn model_context_window_spec(
    model_name: &str,
    effective: Option<u64>,
    value: Option<&str>,
    disabled: bool,
    described_by: Option<&str>,
) -> ModelContextWindowSpec {
    ModelContextWindowSpec {
        value: model_context_display_value(value),
        placeholder: effective.map(|effective| effective.to_string()),
        invalid: model_context_invalid(value),
        aria_label: model_context_aria_label(model_name),
        title_key: MODEL_CONTEXT_TITLE_KEY,
        described_by: described_by.map(str::to_string),
        disabled,
    }
}

/// `onChange`: `event.target.value.trim() === "" ? undefined : event.target.value`
/// — a blank field clears the override, anything else keeps the raw text
/// (untrimmed, so the caret does not jump).
pub fn model_context_change_value(value: &str) -> Option<&str> {
    if value.trim().is_empty() {
        None
    } else {
        Some(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_context_window_matches_source() {
        assert_eq!(MODEL_CONTEXT_WINDOW_COMPONENT, "ModelContextWindow");
        assert_eq!(MODEL_CONTEXT_INPUT_CLASS, "model-context-input");
        assert_eq!(MODEL_CONTEXT_INPUT_MODE, "numeric");
    }

    #[test]
    fn change_rules_match_source() {
        assert_eq!(model_context_change_value(" "), None);
        assert_eq!(model_context_change_value("128000"), Some("128000"));
        // The raw text is kept: no trim on the returned value.
        assert_eq!(model_context_change_value(" 128000 "), Some(" 128000 "));
    }

    #[test]
    fn blank_draft_means_no_override_and_is_valid() {
        assert!(!model_context_invalid(None));
        assert!(!model_context_invalid(Some("")));
        assert_eq!(model_context_display_value(None), "");
        let spec = model_context_window_spec("gpt-4o", None, None, false, None);
        assert_eq!(spec.value, "");
        assert_eq!(spec.placeholder, None);
        assert!(!spec.invalid);
        assert!(!spec.disabled);
        assert_eq!(spec.described_by, None);
    }

    #[test]
    fn invalid_draft_is_flagged() {
        assert!(model_context_invalid(Some("12.5")));
        assert!(!model_context_invalid(Some("128000")));
        let spec = model_context_window_spec(
            "claude",
            Some(400000),
            Some("12.5"),
            true,
            Some("settings-typography-description"),
        );
        assert!(spec.invalid);
        assert_eq!(spec.placeholder.as_deref(), Some("400000"));
        assert_eq!(spec.value, "12.5");
        assert!(spec.disabled);
        assert_eq!(spec.described_by.as_deref(), Some("settings-typography-description"));
        assert_eq!(spec.title_key, "models.contextWindow");
    }

    #[test]
    fn aria_label_interpolates_model() {
        assert_eq!(model_context_aria_label("gpt-4o"), "Context window for gpt-4o");
        let spec = model_context_window_spec("gpt-4o", None, None, false, None);
        assert_eq!(spec.aria_label, model_context_aria_label("gpt-4o"));
    }
}
