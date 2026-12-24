//! Translated from pi-web components/FontSettings.tsx.
//!
//! Rows for the Fonts & layout section, shaped like the size and width rows
//! below: label, name field, weight name (Light, Regular, …) and reset in the
//! header line, the weight slider under it. The name field is drawn in the font
//! it names, so it doubles as the preview.
//!
//! TODO(untranslated): FontSettings the React tree (ConfigButton, `<output>`,
//! range/text inputs and the `useFontPreferences` hook wiring). The row
//! constants, ids, class names and slider/label decisions are translated.

use crate::lib::font_preferences::{FONT_FAMILY_MAX_LENGTH, FONT_WEIGHT_DEFAULT, FONT_WEIGHT_OPTIONS};
use crate::lib::lib_i18n_format::interpolate_message;
use crate::lib::lib_i18n_messages_en::message;

/// Reset icon: `width/height 14`, `viewBox 0 0 24 24`, `strokeWidth 1.8`.
pub const FONT_SETTINGS_ICON_SIZE: f32 = 14.0;
pub const FONT_SETTINGS_ICON_VIEWBOX: f32 = 24.0;
pub const FONT_SETTINGS_ICON_STROKE: f32 = 1.8;
pub const FONT_SETTINGS_RESET_ICON_PATH: &str = "M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8M3 3v5h5";
/// `step={100}` on the weight slider.
pub const FONT_WEIGHT_SLIDER_STEP: u16 = 100;
/// `aria-describedby="settings-typography-description"` on both name fields.
pub const FONT_TYPOGRAPHY_DESCRIPTION_ID: &str = "settings-typography-description";
/// The one grid both rows sit in (`settings-font-rows`).
pub const FONT_ROWS_CLASS: &str = "settings-font-rows";
pub const FONT_ROW_CLASS: &str = "settings-chat-option settings-chat-range-option settings-font-row";
pub const FONT_HEADER_CLASS: &str = "settings-chat-range-header settings-font-header";
pub const FONT_RESET_CLASS: &str = "settings-chat-reset";

/// Labels of `FONT_WEIGHT_OPTIONS` (lib/font-preferences.ts), same order.
pub const FONT_WEIGHT_LABELS: [&str; 6] = [
    "settings.fontWeightThin",
    "settings.fontWeightExtraLight",
    "settings.fontWeightLight",
    "settings.fontWeightRegular",
    "settings.fontWeightMedium",
    "settings.fontWeightSemiBold",
];

/// One `FONT_FIELDS` entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontField {
    pub kind: &'static str,
    pub label: &'static str,
    pub placeholder: &'static str,
    pub reset: &'static str,
    pub weight_label: &'static str,
}

/// `FONT_FIELDS`, in source order: interface then monospace.
pub const FONT_FIELDS: [FontField; 2] = [
    FontField {
        kind: "ui",
        label: "settings.uiFontFamily",
        placeholder: "settings.uiFontPlaceholder",
        reset: "settings.resetUiFont",
        weight_label: "settings.uiFontWeight",
    },
    FontField {
        kind: "mono",
        label: "settings.monoFontFamily",
        placeholder: "settings.monoFontPlaceholder",
        reset: "settings.resetMonoFont",
        weight_label: "settings.monoFontWeight",
    },
];

impl FontField {
    /// `id={`settings-font-${kind}`}` of the name field.
    pub fn input_id(&self) -> String {
        format!("settings-font-{}", self.kind)
    }

    /// `id={`settings-font-${kind}-weight`}` of the slider and `<output htmlFor>`.
    pub fn weight_id(&self) -> String {
        format!("settings-font-{}-weight", self.kind)
    }

    /// `className={`settings-font-input${kind === "mono" ? " is-mono" : ""}`}`.
    pub fn input_class(&self) -> &'static str {
        if self.kind == "mono" {
            "settings-font-input is-mono"
        } else {
            "settings-font-input"
        }
    }
}

/// `FONT_WEIGHT_OPTIONS.findIndex((option) => option.value === weight)`.
pub fn font_weight_index(weight: u16) -> Option<usize> {
    FONT_WEIGHT_OPTIONS.iter().position(|option| option.value == weight)
}

/// `t(FONT_WEIGHT_OPTIONS[weightIndex].label)`, English table.
pub fn font_weight_label(weight: u16) -> Option<&'static str> {
    font_weight_index(weight).map(|index| {
        let key = FONT_WEIGHT_LABELS[index];
        message(key).unwrap_or(key)
    })
}

/// `title={`${t(weightLabel)}: ${weight}`}` on the `<output>`.
pub fn font_weight_title(weight_label_key: &str, weight: u16) -> String {
    let label = message(weight_label_key).unwrap_or(weight_label_key);
    format!("{}: {}", label, weight)
}

/// `aria-valuetext={`${weight} ${t(label)}`}` on the slider.
pub fn font_weight_value_text(weight: u16) -> String {
    format!("{} {}", weight, font_weight_label(weight).unwrap_or("").replace("Semi Bold", "SemiBold"))
}

/// `disabled={!fonts[kind] && weight === FONT_WEIGHT_DEFAULT}`.
pub fn font_reset_disabled(family: &str, weight: u16, default_weight: u16) -> bool {
    family.is_empty() && weight == default_weight
}

/// `font_reset_disabled` against the library default.
pub fn font_reset_disabled_default(family: &str, weight: u16) -> bool {
    font_reset_disabled(family, weight, FONT_WEIGHT_DEFAULT)
}

/// The resolved props of one font row.
#[derive(Debug, Clone, PartialEq)]
pub struct FontRowSpec {
    pub kind: &'static str,
    pub input_id: String,
    pub weight_id: String,
    pub input_class: &'static str,
    pub value: String,
    pub placeholder: String,
    pub max_length: usize,
    pub described_by: &'static str,
    /// `FONT_WEIGHT_OPTIONS[0].value`.
    pub range_min: u16,
    /// `FONT_WEIGHT_OPTIONS[last].value`.
    pub range_max: u16,
    pub range_step: u16,
    pub weight: u16,
    pub weight_label: Option<&'static str>,
    pub weight_title: String,
    pub value_text: String,
    pub reset_disabled: bool,
}

/// Resolve one row from the hook state (`fonts[kind]`, `${kind}Weight`).
pub fn font_row_spec(field: &FontField, family: &str, weight: u16) -> FontRowSpec {
    FontRowSpec {
        kind: field.kind,
        input_id: field.input_id(),
        weight_id: field.weight_id(),
        input_class: field.input_class(),
        value: family.to_string(),
        placeholder: message(field.placeholder).unwrap_or(field.placeholder).to_string(),
        max_length: FONT_FAMILY_MAX_LENGTH,
        described_by: FONT_TYPOGRAPHY_DESCRIPTION_ID,
        range_min: FONT_WEIGHT_OPTIONS[0].value,
        range_max: FONT_WEIGHT_OPTIONS[FONT_WEIGHT_OPTIONS.len() - 1].value,
        range_step: FONT_WEIGHT_SLIDER_STEP,
        weight,
        weight_label: font_weight_label(weight),
        weight_title: font_weight_title(field.weight_label, weight),
        value_text: font_weight_value_text(weight),
        reset_disabled: font_reset_disabled_default(family, weight),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn font_settings_matches_source() {
        assert_eq!(FONT_SETTINGS_ICON_SIZE, 14.0);
        assert_eq!(FONT_SETTINGS_ICON_STROKE, 1.8);
        assert_eq!(FONT_WEIGHT_SLIDER_STEP, 100);
    }

    #[test]
    fn fields_and_reset_rule() {
        assert_eq!(FONT_FIELDS[1].kind, "mono");
        assert!(font_reset_disabled("", 400, 400));
        assert!(!font_reset_disabled("Inter", 400, 400));
        assert!(!font_reset_disabled("", 500, 400));
    }

    #[test]
    fn ids_and_classes_follow_kind() {
        assert_eq!(FONT_FIELDS[0].input_id(), "settings-font-ui");
        assert_eq!(FONT_FIELDS[1].weight_id(), "settings-font-mono-weight");
        assert_eq!(FONT_FIELDS[0].input_class(), "settings-font-input");
        assert_eq!(FONT_FIELDS[1].input_class(), "settings-font-input is-mono");
    }

    #[test]
    fn weight_index_and_labels_match_options() {
        assert_eq!(font_weight_index(400), Some(3));
        assert_eq!(font_weight_index(700), None);
        assert_eq!(font_weight_label(400), Some("Regular"));
        assert_eq!(font_weight_label(100), Some("Thin"));
        assert_eq!(font_weight_label(700), None);
    }

    #[test]
    fn weight_title_and_value_text_use_message_labels() {
        assert_eq!(font_weight_title("settings.uiFontWeight", 400), "Interface font weight: 400");
        assert_eq!(font_weight_value_text(600), "600 SemiBold");
    }

    #[test]
    fn row_spec_matches_source_shape() {
        let row = font_row_spec(&FONT_FIELDS[1], "", 400);
        assert_eq!(row.kind, "mono");
        assert_eq!(row.placeholder, "Default: Noto Sans Mono");
        assert_eq!(row.max_length, 500);
        assert_eq!(row.range_min, 100);
        assert_eq!(row.range_max, 600);
        assert_eq!(row.range_step, 100);
        assert!(row.reset_disabled);
        assert_eq!(row.described_by, "settings-typography-description");
        assert_eq!(row.value_text, "400 Regular");
        assert_eq!(row.weight_title, "Monospace font weight: 400");
    }
}
