//! Translated from pi-web lib/frontmatter.ts.
//!
//! A leading `---` block as metadata. The YAML parser is an SDK/host
//! dependency, so it is injected:
//!
//! YAML parsing via serde_yml (mature crate), replacing the injected
//! host parser TODO.

use std::collections::HashSet;

use crate::lib::codemode_settings::{json_stringify, SettingsValue};

#[derive(Clone, Debug, PartialEq)]
pub struct FrontmatterResult {
    pub data: Option<SettingsValue>,
    pub rest: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MarkdownMetadataSplit {
    pub data: Option<SettingsValue>,
    pub body: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FrontmatterBlock {
    pub yaml: String,
    pub rest: String,
}

fn line_ending_len(text: &str, index: usize) -> Option<usize> {
    if text[index..].starts_with("\r\n") {
        Some(2)
    } else if text[index..].starts_with('\n') || text[index..].starts_with('\r') {
        Some(1)
    } else {
        None
    }
}

fn closing_line_len(text: &str, index: usize) -> Option<usize> {
    let rest = &text[index..];
    if !rest.starts_with("---") {
        return None;
    }
    let mut cursor = 3;
    let bytes = rest.as_bytes();
    while cursor < bytes.len() && matches!(bytes[cursor], b'-' | b' ' | b'\t') {
        cursor += 1;
    }
    if cursor == bytes.len() {
        return Some(cursor);
    }
    line_ending_len(rest, cursor).map(|length| cursor + length)
}

/// `extractFrontmatter`: the YAML block and the text after the closing line.
pub fn extract_frontmatter(markdown: &str) -> Option<FrontmatterBlock> {
    let text = markdown.strip_prefix('\u{feff}').unwrap_or(markdown);
    if !text.starts_with("---") {
        return None;
    }
    let mut cursor = 3usize;
    let bytes = text.as_bytes();
    while cursor < bytes.len() && matches!(bytes[cursor], b' ' | b'\t') {
        cursor += 1;
    }
    let opening_len = line_ending_len(text, cursor)?;
    let opening_end = cursor + opening_len;
    let mut line_start = opening_end;
    loop {
        if line_start > text.len() {
            return None;
        }
        if let Some(closing_len) = closing_line_len(text, line_start) {
            let yaml = text[opening_end..line_start].trim_end_matches(['\r', '\n']).to_string();
            let rest = text[line_start + closing_len..].to_string();
            return Some(FrontmatterBlock { yaml, rest });
        }
        let relative = text[line_start..].find(['\n', '\r'])?;
        let newline = line_start + relative;
        line_start = newline + line_ending_len(text, newline).unwrap_or(1);
    }
}

/// `parseFrontmatter` with the YAML parser injected; a parsed non-object is
/// treated as no data.
pub fn parse_frontmatter_with(
    markdown: &str,
    parse_yaml: impl FnOnce(&str) -> Option<SettingsValue>,
) -> FrontmatterResult {
    let Some(block) = extract_frontmatter(markdown) else {
        return FrontmatterResult { data: None, rest: markdown.to_string() };
    };
    if let Some(parsed) = parse_yaml(&block.yaml) {
        if matches!(parsed, SettingsValue::Object(_)) {
            return FrontmatterResult { data: Some(parsed), rest: block.rest };
        }
    }
    FrontmatterResult { data: None, rest: block.rest }
}

/// `splitMarkdownMetadata`: a `---` block is metadata only when it holds a YAML
/// mapping (or nothing); any other block stays the document's own text.
pub fn split_markdown_metadata(
    markdown: &str,
    parse_yaml: impl FnOnce(&str) -> Option<SettingsValue>,
) -> MarkdownMetadataSplit {
    let Some(block) = extract_frontmatter(markdown) else {
        return MarkdownMetadataSplit { data: None, body: markdown.to_string() };
    };
    if block.yaml.trim().is_empty() {
        return MarkdownMetadataSplit { data: None, body: block.rest };
    }
    let parsed = parse_yaml(&block.yaml);
    match parsed {
        Some(data @ SettingsValue::Object(_)) => MarkdownMetadataSplit { data: Some(data), body: block.rest },
        _ => MarkdownMetadataSplit { data: None, body: markdown.to_string() },
    }
}


fn yaml_to_settings(v: serde_yml::Value) -> SettingsValue {
    match v {
        serde_yml::Value::Null => SettingsValue::Null,
        serde_yml::Value::Bool(b) => SettingsValue::Bool(b),
        serde_yml::Value::Number(n) => SettingsValue::Number(n.as_f64()),
        serde_yml::Value::String(s) => SettingsValue::String(s),
        serde_yml::Value::Sequence(items) => {
            SettingsValue::Array(items.into_iter().map(yaml_to_settings).collect())
        }
        serde_yml::Value::Mapping(map) => SettingsValue::Object(
            map.into_iter()
                .map(|(k, v)| (k, yaml_to_settings(v)))
                .collect(),
        ),
        serde_yml::Value::Tagged(t) => yaml_to_settings(t.value().clone()),
    }
}

/// `parseFrontmatter` with serde_yml as the YAML parser.
pub fn parse_frontmatter(markdown: &str) -> FrontmatterResult {
    parse_frontmatter_with(markdown, |yaml| {
        serde_yml::from_str::<serde_yml::Value>(yaml).ok().map(yaml_to_settings)
    })
}

/// `splitMarkdownMetadata` with serde_yml as the YAML parser.
pub fn split_metadata(markdown: &str) -> MarkdownMetadataSplit {
    split_markdown_metadata(markdown, |yaml| {
        serde_yml::from_str::<serde_yml::Value>(yaml).ok().map(yaml_to_settings)
    })
}

/// The value shapes frontmatter helpers format.
#[derive(Clone, Debug, PartialEq)]
pub enum FrontmatterValue {
    Null,
    Text(String),
    Number(f64),
    Bool(bool),
    Array(Vec<FrontmatterValue>),
    Json(String),
}

/// Converts a stored config value or a frontmatter value into `FrontmatterValue`.
pub trait IntoFrontmatterValue {
    fn to_frontmatter_value(&self) -> FrontmatterValue;
}

impl IntoFrontmatterValue for FrontmatterValue {
    fn to_frontmatter_value(&self) -> FrontmatterValue {
        self.clone()
    }
}

impl IntoFrontmatterValue for SettingsValue {
    fn to_frontmatter_value(&self) -> FrontmatterValue {
        match self {
            SettingsValue::Undefined | SettingsValue::Null => FrontmatterValue::Null,
            SettingsValue::String(text) => FrontmatterValue::Text(text.clone()),
            SettingsValue::Number(number) => FrontmatterValue::Number(*number),
            SettingsValue::Bool(value) => FrontmatterValue::Bool(*value),
            SettingsValue::Array(items) => FrontmatterValue::Array(
                items.iter().map(IntoFrontmatterValue::to_frontmatter_value).collect(),
            ),
            SettingsValue::Object(_) => FrontmatterValue::Json(json_stringify(self)),
        }
    }
}

/// `formatFrontmatterValue`.
pub fn format_frontmatter_value<V: IntoFrontmatterValue + ?Sized>(value: &V) -> String {
    let value = value.to_frontmatter_value();
    format_value(&value, &mut HashSet::new())
}

fn format_value(value: &FrontmatterValue, ancestors: &mut HashSet<usize>) -> String {
    match value {
        FrontmatterValue::Null => String::new(),
        FrontmatterValue::Text(value) => value.clone(),
        FrontmatterValue::Number(number) => {
            if number.fract() == 0.0 {
                format!("{}", *number as i64)
            } else {
                number.to_string()
            }
        }
        FrontmatterValue::Bool(value) => value.to_string(),
        FrontmatterValue::Array(items) => {
            let pointer = items.as_ptr() as usize;
            if !ancestors.insert(pointer) {
                return "[Circular]".to_string();
            }
            let text = items
                .iter()
                .map(|item| format_value(item, ancestors))
                .filter(|text| !text.is_empty())
                .collect::<Vec<_>>()
                .join(", ");
            ancestors.remove(&pointer);
            text
        }
        FrontmatterValue::Json(json) => json.clone(),
    }
}

/// `getFrontmatterTitle`: a trimmed non-empty string, or a number/boolean's
/// string form.
pub fn get_frontmatter_title<V: IntoFrontmatterValue + ?Sized>(value: &V) -> Option<String> {
    match value.to_frontmatter_value() {
        FrontmatterValue::Text(value) => {
            let trimmed = value.trim();
            (!trimmed.is_empty()).then(|| trimmed.to_string())
        }
        value @ FrontmatterValue::Number(_) | value @ FrontmatterValue::Bool(_) => {
            Some(format_value(&value, &mut HashSet::new()))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn object(entries: &[(&str, SettingsValue)]) -> SettingsValue {
        SettingsValue::Object(entries.iter().map(|(key, value)| (key.to_string(), value.clone())).collect::<BTreeMap<_, _>>())
    }

    fn yaml_flat(yaml: &str) -> Option<SettingsValue> {
        let mut map = BTreeMap::new();
        for line in yaml.lines() {
            let (key, value) = line.split_once(':')?;
            map.insert(key.trim().to_string(), SettingsValue::String(value.trim().to_string()));
        }
        Some(SettingsValue::Object(map))
    }

    #[test]
    fn extracts_a_leading_block_and_the_rest() {
        let block = extract_frontmatter("---\ntitle: x\n---\nbody\n").unwrap();
        assert_eq!(block.yaml, "title: x");
        assert_eq!(block.rest, "body\n");
    }

    #[test]
    fn accepts_bom_crlf_and_trailing_space_on_the_marker() {
        let block = extract_frontmatter("\u{feff}---  \r\nkey: v\r\n---\t\r\nrest").unwrap();
        assert_eq!(block.yaml, "key: v");
        assert_eq!(block.rest, "rest");
    }

    #[test]
    fn requires_a_closing_line() {
        assert_eq!(extract_frontmatter("---\ntitle: x\n"), None);
        assert_eq!(extract_frontmatter("no markers"), None);
        assert_eq!(extract_frontmatter("---"), None);
        assert_eq!(extract_frontmatter("---\ntitle: x\n----\nrest").unwrap().rest, "rest");
    }

    #[test]
    fn parsed_mapping_is_data() {
        let result = parse_frontmatter_with("---\ntitle: x\n---\nbody", yaml_flat);
        assert_eq!(result.data, yaml_flat("title: x"));
        assert_eq!(result.rest, "body");
        let none = parse_frontmatter_with("body", yaml_flat);
        assert_eq!(none.data, None);
        assert_eq!(none.rest, "body");
        // A non-object parse leaves no data but still strips the block.
        let non_object = parse_frontmatter_with("---\nx\n---\nbody", |_| Some(SettingsValue::String("x".into())));
        assert_eq!(non_object.data, None);
        assert_eq!(non_object.rest, "body");
    }

    #[test]
    fn split_metadata_keeps_non_metadata_blocks_as_text() {
        let split = split_markdown_metadata("---\ntitle: x\n---\nbody", yaml_flat);
        assert!(split.data.is_some());
        assert_eq!(split.body, "body");

        let split = split_markdown_metadata("---\n\n---\nbody", yaml_flat);
        assert!(split.data.is_none());
        assert_eq!(split.body, "body");

        let invalid = "---\nnot yaml at all\n---\nbody";
        let split = split_markdown_metadata(invalid, |_| None);
        assert!(split.data.is_none());
        assert_eq!(split.body, invalid);
    }

    #[test]
    fn formats_values_like_the_source() {
        assert_eq!(format_frontmatter_value(&SettingsValue::Null), "");
        assert_eq!(format_frontmatter_value(&SettingsValue::String("x".into())), "x");
        assert_eq!(format_frontmatter_value(&SettingsValue::Number(2.0)), "2");
        assert_eq!(format_frontmatter_value(&SettingsValue::Bool(false)), "false");
        assert_eq!(
            format_frontmatter_value(&SettingsValue::Array(vec![
                SettingsValue::String("a".into()),
                SettingsValue::Null,
                SettingsValue::String("b".into()),
            ])),
            "a, b"
        );
        assert_eq!(
            format_frontmatter_value(&object(&[("a", SettingsValue::Number(1.0))])),
            "{\"a\":1}"
        );
    }

    #[test]
    fn titles_accept_strings_numbers_and_booleans() {
        assert_eq!(get_frontmatter_title(&SettingsValue::String("  x  ".into())).as_deref(), Some("x"));
        assert_eq!(get_frontmatter_title(&SettingsValue::String("   ".into())), None);
        assert_eq!(get_frontmatter_title(&SettingsValue::Number(4.0)).as_deref(), Some("4"));
        assert_eq!(get_frontmatter_title(&SettingsValue::Bool(true)).as_deref(), Some("true"));
        assert_eq!(get_frontmatter_title(&SettingsValue::Null), None);
        assert_eq!(get_frontmatter_title(&SettingsValue::Array(vec![])), None);
    }
}

#[cfg(test)]
mod frontmatter_depth_tests {
    use super::*;
    use std::collections::BTreeMap;

    fn object(entries: &[(&str, SettingsValue)]) -> SettingsValue {
        SettingsValue::Object(
            entries
                .iter()
                .map(|(key, value)| (key.to_string(), value.clone()))
                .collect::<BTreeMap<_, _>>(),
        )
    }

    fn yaml_flat(yaml: &str) -> Option<SettingsValue> {
        let mut map = BTreeMap::new();
        for line in yaml.lines() {
            let (key, value) = line.split_once(':')?;
            map.insert(key.trim().to_string(), SettingsValue::String(value.trim().to_string()));
        }
        Some(SettingsValue::Object(map))
    }

    #[test]
    fn a_document_without_a_block_keeps_everything() {
        assert_eq!(
            extract_frontmatter("body"),
            None
        );
        let result = parse_frontmatter_with("body", yaml_flat);
        assert_eq!(result.data, None);
        assert_eq!(result.rest, "body");
    }

    #[test]
    fn an_unterminated_block_is_no_metadata() {
        assert_eq!(extract_frontmatter("---\ntitle: x\n"), None);
        assert_eq!(extract_frontmatter("---"), None);
        assert_eq!(extract_frontmatter("no markers"), None);
    }

    #[test]
    fn the_bom_and_crlf_are_tolerated() {
        let block = extract_frontmatter("\u{feff}---  \r\nkey: v\r\n---\t\r\nrest").unwrap();
        assert_eq!(block.yaml, "key: v");
        assert_eq!(block.rest, "rest");
    }

    #[test]
    fn split_metadata_keeps_non_metadata_blocks() {
        // A `---` block that is not a YAML mapping
        // stays the document's own text.
        let split = split_markdown_metadata("---\nnot yaml\n---\nbody", |_| None);
        assert!(split.data.is_none());
        assert_eq!(split.body, "---\nnot yaml\n---\nbody");
        let split = split_markdown_metadata("---\n\n---\nbody", yaml_flat);
        assert!(split.data.is_none());
        assert_eq!(split.body, "body");
    }

    #[test]
    fn a_parsed_mapping_is_the_data() {
        let result = parse_frontmatter_with("---\ntitle: x\n---\nbody", yaml_flat);
        assert_eq!(result.data, yaml_flat("title: x"));
        assert_eq!(result.rest, "body");
    }

    #[test]
    fn the_title_reads_a_string_number_or_boolean() {
        assert_eq!(
            get_frontmatter_title(&SettingsValue::String("  x  ".into())).as_deref(),
            Some("x")
        );
        assert_eq!(
            get_frontmatter_title(&SettingsValue::String("   ".into())),
            None
        );
        assert_eq!(
            get_frontmatter_title(&SettingsValue::Number(4.0)).as_deref(),
            Some("4")
        );
        assert_eq!(
            get_frontmatter_title(&SettingsValue::Bool(true)).as_deref(),
            Some("true")
        );
        assert_eq!(get_frontmatter_title(&SettingsValue::Null), None);
        assert_eq!(get_frontmatter_title(&SettingsValue::Array(vec![])), None);
    }

    #[test]
    fn the_format_matches_the_source() {
        assert_eq!(format_frontmatter_value(&SettingsValue::Null), "");
        assert_eq!(
            format_frontmatter_value(&SettingsValue::Number(2.5)),
            "2.5"
        );
        assert_eq!(
            format_frontmatter_value(&SettingsValue::Array(vec![
                SettingsValue::String("a".into()),
                SettingsValue::Null,
                SettingsValue::String("b".into()),
            ])),
            "a, b"
        );
    }
}
