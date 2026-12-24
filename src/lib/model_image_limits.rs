//! Translated from pi-web `lib/model-image-limits.ts`: client/server helpers for a models.json
//! model's image size limit, pi's `inputLimits.images.resize.maxBytes` — the most a new image may
//! take in conversation history, counted after base64 encoding. Without it pi uses 4.5 MiB. pi's
//! schema wants an integer of at least 1 and drops the whole models.json on anything else, so Save
//! checks every model that sets it.

use crate::lib::mcp_config_values::ConfigValue;

pub const MODULE: &str = "lib/model-image-limits.ts";

/// pi's `DEFAULT_MAX_BYTES` (pi-coding-agent's image-resize-core).
pub const DEFAULT_IMAGE_MAX_BYTES: f64 = 4.5 * 1024.0 * 1024.0;

fn is_object(value: &ConfigValue) -> bool {
    value.as_object().is_some()
}

fn entries(value: &ConfigValue) -> Vec<(String, ConfigValue)> {
    match value {
        ConfigValue::Object(entries) => entries.clone(),
        _ => Vec::new(),
    }
}

fn get<'a>(entries: &'a [(String, ConfigValue)], key: &str) -> Option<&'a ConfigValue> {
    entries.iter().find(|(name, _)| name == key).map(|(_, value)| value)
}

/// `{ ...record, [key]: value }`, or the record without `key` when `value` is `None`.
fn with_entry(
    entries: Vec<(String, ConfigValue)>,
    key: &str,
    value: Option<ConfigValue>,
) -> Vec<(String, ConfigValue)> {
    let mut entries = entries;
    match value {
        Some(value) => match entries.iter_mut().find(|(name, _)| name == key) {
            Some(slot) => slot.1 = value,
            None => entries.push((key.to_string(), value)),
        },
        None => entries.retain(|(name, _)| name != key),
    }
    entries
}

#[cfg(test)]
fn nested<'a>(model: &'a ConfigValue, path: [&str; 2]) -> Option<&'a ConfigValue> {
    let mut current = model;
    for key in path {
        current = current.get(key)?;
    }
    Some(current)
}

/// `imageMaxBytes()`: the raw value in the model entry, a draft string included.
pub fn image_max_bytes(model: &ConfigValue) -> Option<ConfigValue> {
    let images = if is_object(model.get("inputLimits").unwrap_or(&ConfigValue::Undefined)) {
        model.get("inputLimits").and_then(|limits| limits.get("images"))
    } else {
        None
    };
    let resize = images.and_then(|images| {
        if is_object(images) {
            images.get("resize")
        } else {
            None
        }
    })?;
    if !is_object(resize) {
        return None;
    }
    resize.get("maxBytes").cloned()
}

/// `withImageMaxBytes()`: sets or (`None`) removes `maxBytes`, keeping the other limits and pruning
/// containers left empty. Text that is not a byte count stays a string, so the field keeps showing it
/// and Save refuses it.
pub fn with_image_max_bytes(model: &ConfigValue, value: Option<&str>) -> ConfigValue {
    let input_limits = entries(model.get("inputLimits").unwrap_or(&ConfigValue::Undefined));
    let images = entries(get(&input_limits, "images").unwrap_or(&ConfigValue::Undefined));
    let mut resize = entries(get(&images, "resize").unwrap_or(&ConfigValue::Undefined));
    match value {
        Some(text) => {
            let stored = match parse_image_max_bytes(&ConfigValue::String(text.to_string())) {
                Some(parsed) => ConfigValue::Number(parsed),
                None => ConfigValue::String(text.to_string()),
            };
            resize = with_entry(resize, "maxBytes", Some(stored));
        }
        None => resize = with_entry(resize, "maxBytes", None),
    }
    let images = if resize.is_empty() {
        with_entry(images, "resize", None)
    } else {
        with_entry(images, "resize", Some(ConfigValue::Object(resize)))
    };
    let input_limits = if images.is_empty() {
        with_entry(input_limits, "images", None)
    } else {
        with_entry(input_limits, "images", Some(ConfigValue::Object(images)))
    };
    let mut next = entries(model);
    next = if input_limits.is_empty() {
        with_entry(next, "inputLimits", None)
    } else {
        with_entry(next, "inputLimits", Some(ConfigValue::Object(input_limits)))
    };
    ConfigValue::Object(next)
}

/// A whole number of bytes, at least 1; `None` for anything pi would refuse.
pub fn parse_image_max_bytes(value: &ConfigValue) -> Option<f64> {
    let parsed = match value {
        ConfigValue::String(text) => {
            let trimmed = text.trim();
            let digits =
                !trimmed.is_empty() && trimmed.chars().all(|character| character.is_ascii_digit());
            if digits {
                ConfigValue::Number(trimmed.parse::<f64>().unwrap_or(0.0))
            } else {
                ConfigValue::Number(0.0)
            }
        }
        other => other.clone(),
    };
    match parsed {
        ConfigValue::Number(number)
            if number.fract() == 0.0
                && number >= 1.0
                && number <= 9_007_199_254_740_991.0 =>
        {
            Some(number)
        }
        _ => None,
    }
}

/// `String(value)`: a JS number as it prints (`4` for 4, `4.5` for 4.5).
fn number_text(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 1e21 {
        format!("{}", value as i64)
    } else {
        format!("{value}")
    }
}

/// `512 KiB`, `4.5 MiB`: the help line and the Advanced summary.
pub fn format_image_bytes(bytes: f64) -> String {
    let units = ["B", "KiB", "MiB", "GiB"];
    let mut value = bytes;
    let mut unit = 0;
    while value >= 1024.0 && unit < units.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    let rounded = if unit == 0 {
        number_text(value)
    } else {
        // `Math.round(value * 10) / 10`: half up, and a whole number prints without `.0`.
        number_text((value * 10.0).round() / 10.0)
    };
    format!("{rounded} {}", units[unit])
}

/// `ImageMaxBytesError`: `model` is the entry's `provider/id`, so a refused save can name the field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageMaxBytesError {
    pub model: String,
}

impl ImageMaxBytesError {
    pub fn new(model: &str) -> Self {
        Self {
            model: model.to_string(),
        }
    }

    /// `Image size limit of ${model} must be a positive whole number of bytes`.
    pub fn message(&self) -> String {
        format!(
            "Image size limit of {} must be a positive whole number of bytes",
            self.model
        )
    }
}

/// Throws for the first custom model whose limit pi would refuse.
pub fn check_image_max_bytes(config: &ConfigValue) -> Result<(), ImageMaxBytesError> {
    let Some(ConfigValue::Object(providers)) = config.get("providers") else {
        return Ok(());
    };
    for (provider_id, provider) in providers {
        if provider.as_object().is_none() {
            continue;
        }
        let Some(ConfigValue::Array(models)) = provider.get("models") else {
            continue;
        };
        for model in models {
            // The store drops models with a blank id before writing.
            if model.as_object().is_none() {
                continue;
            }
            if let Some(ConfigValue::String(id)) = model.get("id") {
                if id.trim().is_empty() {
                    continue;
                }
            }
            let value = image_max_bytes(model);
            if let Some(value) = value {
                if parse_image_max_bytes(&value).is_none() {
                    let id = match model.get("id") {
                        Some(ConfigValue::String(id)) => id.clone(),
                        _ => "?".to_string(),
                    };
                    return Err(ImageMaxBytesError::new(&format!("{provider_id}/{id}")));
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(value: &str) -> ConfigValue {
        ConfigValue::String(value.to_string())
    }

    fn n(value: f64) -> ConfigValue {
        ConfigValue::Number(value)
    }

    fn object(entries: Vec<(&str, ConfigValue)>) -> ConfigValue {
        ConfigValue::object(entries)
    }

    fn limits(max_bytes: ConfigValue) -> ConfigValue {
        object(vec![(
            "inputLimits",
            object(vec![(
                "images",
                object(vec![("resize", object(vec![("maxBytes", max_bytes)]))]),
            )]),
        )])
    }

    #[test]
    fn the_limit_is_read_out_of_the_nested_limits() {
        let model = limits(n(1_000_000.0));
        assert_eq!(image_max_bytes(&model), Some(n(1_000_000.0)));
        assert_eq!(image_max_bytes(&object(vec![])), None);
        // A limit that is not a record is no limit.
        assert_eq!(
            image_max_bytes(&object(vec![(
                "inputLimits",
                object(vec![("images", s("nope"))])
            )])),
            None
        );
    }

    #[test]
    fn a_byte_count_is_set_and_removed_without_emptying_anything_else() {
        let model = object(vec![
            ("id", s("fast")),
            (
                "inputLimits",
                object(vec![
                    (
                        "images",
                        object(vec![
                            ("resize", object(vec![("maxWidth", n(2048.0))])),
                            ("other", ConfigValue::Bool(true)),
                        ]),
                    ),
                    ("text", object(vec![("maxBytes", n(1.0))])),
                ]),
            ),
        ]);
        let next = with_image_max_bytes(&model, Some("1000000"));
        assert_eq!(
            image_max_bytes(&next),
            Some(n(1_000_000.0)),
            "text that is a count becomes a number"
        );
        assert_eq!(
            nested(&next, ["inputLimits", "images"]).and_then(|images| images.get("resize"))
                .and_then(|resize| resize.get("maxWidth")),
            Some(&n(2048.0)),
            "the other resize limits stay"
        );
        // Removed again: the containers the change emptied go, the rest stays.
        let back = with_image_max_bytes(&next, None);
        assert_eq!(image_max_bytes(&back), None);
        assert!(back
            .get("inputLimits")
            .and_then(|limits| limits.get("text"))
            .is_some());
    }

    #[test]
    fn a_draft_that_is_not_a_count_stays_text() {
        let next = with_image_max_bytes(&object(vec![]), Some("lots"));
        assert_eq!(image_max_bytes(&next), Some(s("lots")));
        // Everything was pruned away, so nothing is left of the model.
        let next = with_image_max_bytes(&object(vec![("id", s("fast"))]), None);
        assert_eq!(next, object(vec![("id", s("fast"))]));
    }

    #[test]
    fn a_limit_is_a_positive_whole_number_of_bytes() {
        assert_eq!(parse_image_max_bytes(&s("1024")), Some(1024.0));
        assert_eq!(parse_image_max_bytes(&s(" 1024 ")), Some(1024.0));
        assert_eq!(parse_image_max_bytes(&s("1024.5")), None);
        assert_eq!(parse_image_max_bytes(&s("0")), None);
        assert_eq!(parse_image_max_bytes(&s("-1")), None);
        assert_eq!(parse_image_max_bytes(&s("")), None);
        assert_eq!(parse_image_max_bytes(&n(1024.0)), Some(1024.0));
        assert_eq!(parse_image_max_bytes(&n(0.0)), None);
        assert_eq!(parse_image_max_bytes(&n(1.5)), None);
        assert_eq!(parse_image_max_bytes(&ConfigValue::Bool(true)), None);
    }

    #[test]
    fn a_byte_count_is_shown_in_its_largest_unit() {
        assert_eq!(format_image_bytes(512.0), "512 B");
        assert_eq!(format_image_bytes(1024.0), "1 KiB");
        assert_eq!(format_image_bytes(512.0 * 1024.0), "512 KiB");
        assert_eq!(format_image_bytes(DEFAULT_IMAGE_MAX_BYTES), "4.5 MiB");
        assert_eq!(format_image_bytes(1024.0 * 1024.0 * 1024.0), "1 GiB");
        // 4.45 MiB rounds to one decimal.
        assert_eq!(format_image_bytes(4.45 * 1024.0 * 1024.0), "4.5 MiB");
    }

    #[test]
    fn a_model_whose_limit_pi_would_refuse_is_named() {
        let config = object(vec![(
            "providers",
            object(vec![(
                "acme",
                object(vec![(
                    "models",
                    ConfigValue::Array(vec![object(vec![
                        ("id", s("fast")),
                        (
                            "inputLimits",
                            object(vec![(
                                "images",
                                object(vec![("resize", object(vec![("maxBytes", s("lots"))]))]),
                            )]),
                        ),
                    ])]),
                )]),
            )]),
        )]);
        let error = check_image_max_bytes(&config).unwrap_err();
        assert_eq!(error.model, "acme/fast");
        assert_eq!(
            error.message(),
            "Image size limit of acme/fast must be a positive whole number of bytes"
        );
        // A model without an id is named with a `?`.
        let config = object(vec![(
            "providers",
            object(vec![(
                "acme",
                object(vec![(
                    "models",
                    ConfigValue::Array(vec![limits(s("lots"))]),
                )]),
            )]),
        )]);
        assert_eq!(check_image_max_bytes(&config).unwrap_err().model, "acme/?");
    }

    #[test]
    fn a_valid_limit_and_a_blank_id_pass() {
        let config = object(vec![(
            "providers",
            object(vec![(
                "acme",
                object(vec![(
                    "models",
                    ConfigValue::Array(vec![
                        object(vec![("id", s("fast")), ("inputLimits", object(vec![]))]),
                        // A blank id is dropped by the store before pi sees the model.
                        object(vec![("id", s(" ")), (
                            "inputLimits",
                            object(vec![(
                                "images",
                                object(vec![("resize", object(vec![("maxBytes", s("lots"))]))]),
                            )]),
                        )]),
                    ]),
                )]),
            )]),
        )]);
        assert!(check_image_max_bytes(&config).is_ok());
        assert!(check_image_max_bytes(&s("nope")).is_ok());
    }
}
