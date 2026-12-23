//! Translated from pi-web lib/font-preferences.ts.

pub const FONT_WEIGHT_OPTIONS: [u16; 6] = [100, 200, 300, 400, 500, 600];
pub const FONT_FAMILY_MAX_LENGTH: usize = 500;
pub const FONT_WEIGHT_DEFAULT: u16 = 400;

pub fn read_font_weight(value: Option<&str>) -> u16 {
    value
        .and_then(|text| text.parse::<u16>().ok())
        .filter(|weight| FONT_WEIGHT_OPTIONS.contains(weight))
        .unwrap_or(FONT_WEIGHT_DEFAULT)
}

pub fn read_font_preference(value: &str) -> &str {
    if value.chars().count() <= FONT_FAMILY_MAX_LENGTH { value } else { "" }
}

const GENERIC_FAMILIES: [&str; 10] = [
    "serif", "sans-serif", "monospace", "cursive", "fantasy", "system-ui", "ui-serif",
    "ui-sans-serif", "ui-monospace", "ui-rounded",
];

pub fn font_family_css(value: &str) -> String {
    read_font_preference(value)
        .split(',')
        .filter_map(|part| {
            let mut name = part.split_whitespace().collect::<Vec<_>>().join(" ");
            let quoted = name.len() >= 2
                && (name.starts_with('"') || name.starts_with('\''))
                && name.ends_with(name.chars().next().unwrap());
            if quoted {
                name = name[1..name.len() - 1].trim().to_string();
            }
            if name.is_empty() {
                None
            } else if !quoted && GENERIC_FAMILIES.contains(&name.to_lowercase().as_str()) {
                Some(name.to_lowercase())
            } else {
                Some(format!("\"{}\"", name.replace('\\', "\\\\").replace('"', "\\\"")))
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn font_matches_source() {
        assert_eq!(read_font_weight(Some("600")), 600);
        assert_eq!(read_font_weight(Some("700")), 400);
        assert_eq!(font_family_css("Inter, sans-serif"), "\"Inter\", sans-serif");
    }
}
