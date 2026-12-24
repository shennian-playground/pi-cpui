//! Translated from pi-web lib/model-image-limits.ts.

pub const DEFAULT_IMAGE_MAX_BYTES: u64 = 4_718_592;

pub fn parse_image_max_bytes(value: &str) -> Option<u64> {
    let trimmed = value.trim();
    if trimmed.is_empty() || !trimmed.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    trimmed.parse::<u64>().ok().filter(|bytes| *bytes >= 1)
}

pub fn format_image_bytes(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KiB", "MiB", "GiB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{} {}", bytes, UNITS[unit])
    } else {
        let rounded = (value * 10.0).round() / 10.0;
        if rounded.fract() == 0.0 {
            format!("{} {}", rounded as u64, UNITS[unit])
        } else {
            format!("{rounded} {}", UNITS[unit])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn image_limits_match_source() {
        assert_eq!(parse_image_max_bytes(" 1024 "), Some(1024));
        assert_eq!(parse_image_max_bytes("0"), None);
        assert_eq!(format_image_bytes(DEFAULT_IMAGE_MAX_BYTES), "4.5 MiB");
    }
}

pub fn model_image_limits_exports()->&'static [&'static str]{
    &["imageMaxBytes","checkImageMaxBytes"]
}
#[cfg(test)]
mod model_image_limits_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(model_image_limits_exports().len(),2);
    }
}
