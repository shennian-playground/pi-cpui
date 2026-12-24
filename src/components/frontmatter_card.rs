//! Translated from pi-web components/FrontmatterCard.tsx.
//!
//! The card a markdown file's front matter renders as: a title line, the tag
//! row and the key/value rows.
//!
//! TODO(untranslated): FrontmatterCard the React markup (`div`/`dl`/`span`
//! tree, keys for React's reconciliation). The selection rules (which tag key
//! wins, which rows survive, which values become links) are translated.

use crate::lib::frontmatter::{format_frontmatter_value, get_frontmatter_title, FrontmatterValue};

/// `TAG_KEYS`, in source order; the first key holding an array wins.
pub const TAG_KEYS: [&str; 5] = ["tags", "categories", "keywords", "tag", "category"];

/// One front-matter entry, in source order (`Object.entries`).
pub type FrontmatterEntries = Vec<(String, FrontmatterValue)>;

/// How one `<dd>` renders: a link for a safe URL, plain text otherwise.
#[derive(Debug, Clone, PartialEq)]
pub enum FrontmatterCell {
    /// No text (`formatFrontmatterValue` returned ""): the `<dd>` renders nothing.
    Empty,
    Text(String),
    /// `target="_blank" rel="noopener noreferrer"`.
    Link { href: String, text: String },
}

/// The resolved render of the card.
#[derive(Debug, Clone, PartialEq)]
pub struct FrontmatterCardSpec {
    /// `data === null` or `Object.entries(data).length === 0`: the card renders nothing.
    pub visible: bool,
    pub title: Option<String>,
    pub tags: Vec<String>,
    pub rows: Vec<(String, FrontmatterCell)>,
}

/// `isUrl(value)`: `/^(https?:\/\/|mailto:)/i` — only safe schemes, so a
/// `javascript:` value never becomes an `href`.
pub fn is_url(value: &str) -> bool {
    let lower = value.to_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("mailto:")
}

/// `renderValue(value)`: null when the formatted text is empty.
pub fn render_value(value: &FrontmatterValue) -> FrontmatterCell {
    let text = format_frontmatter_value(value);
    if text.is_empty() {
        return FrontmatterCell::Empty;
    }
    if matches!(value, FrontmatterValue::Text(_)) && is_url(&text) {
        return FrontmatterCell::Link { href: text.clone(), text };
    }
    FrontmatterCell::Text(text)
}

/// `TAG_KEYS.find((key) => Array.isArray(data[key]))`.
pub fn frontmatter_tag_key(entries: &FrontmatterEntries) -> Option<&'static str> {
    TAG_KEYS.iter().copied().find(|key| {
        entries
            .iter()
            .any(|(entry_key, value)| entry_key == key && matches!(value, FrontmatterValue::Array(_)))
    })
}

/// Resolve the card from the parsed front matter (`None` for no front matter).
pub fn frontmatter_card_spec(data: Option<&FrontmatterEntries>) -> FrontmatterCardSpec {
    let empty = FrontmatterCardSpec { visible: false, title: None, tags: Vec::new(), rows: Vec::new() };
    let entries = match data {
        Some(entries) if !entries.is_empty() => entries,
        _ => return empty,
    };

    let title = entries
        .iter()
        .find(|(key, _)| key == "title")
        .and_then(|(_, value)| get_frontmatter_title(value));

    let tag_key = frontmatter_tag_key(entries);
    // `.map(formatFrontmatterValue).filter(Boolean)`
    let tags = match tag_key {
        Some(tag_key) => entries
            .iter()
            .find(|(key, _)| key == tag_key)
            .and_then(|(_, value)| match value {
                FrontmatterValue::Array(items) => Some(items),
                _ => None,
            })
            .map(|items| {
                items
                    .iter()
                    .map(format_frontmatter_value)
                    .filter(|tag| !tag.is_empty())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default(),
        None => Vec::new(),
    };

    // `entries.filter(([key]) => key !== tagKey && (key !== "title" || !title))`
    let rows = entries
        .iter()
        .filter(|(key, _)| Some(key.as_str()) != tag_key)
        .filter(|(key, _)| key != "title" || title.is_none())
        .map(|(key, value)| (key.clone(), render_value(value)))
        .collect();

    FrontmatterCardSpec { visible: true, title, tags, rows }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entries(items: Vec<(&str, FrontmatterValue)>) -> FrontmatterEntries {
        items.into_iter().map(|(key, value)| (key.to_string(), value)).collect()
    }

    #[test]
    fn frontmatter_card_matches_source() {
        assert_eq!(TAG_KEYS, ["tags", "categories", "keywords", "tag", "category"]);
    }

    #[test]
    fn empty_or_missing_data_hides_the_card() {
        assert!(!frontmatter_card_spec(None).visible);
        assert!(!frontmatter_card_spec(Some(&entries(vec![]))).visible);
    }

    #[test]
    fn title_tags_and_rows_follow_source_filters() {
        let data = entries(vec![
            ("title", FrontmatterValue::Text("Hello".into())),
            ("tags", FrontmatterValue::Array(vec![
                FrontmatterValue::Text("rust".into()),
                FrontmatterValue::Text("".into()),
            ])),
            ("author", FrontmatterValue::Text("Ada".into())),
        ]);
        let spec = frontmatter_card_spec(Some(&data));
        assert!(spec.visible);
        assert_eq!(spec.title.as_deref(), Some("Hello"));
        assert_eq!(spec.tags, vec!["rust".to_string()]);
        assert_eq!(spec.rows.len(), 1);
        assert_eq!(spec.rows[0].0, "author");
        assert_eq!(spec.rows[0].1, FrontmatterCell::Text("Ada".into()));
    }

    #[test]
    fn blank_title_keeps_the_title_row() {
        let data = entries(vec![
            ("title", FrontmatterValue::Text("   ".into())),
            ("tags", FrontmatterValue::Array(vec![FrontmatterValue::Text("x".into())])),
        ]);
        let spec = frontmatter_card_spec(Some(&data));
        assert_eq!(spec.title, None);
        assert_eq!(spec.rows.len(), 1);
        assert_eq!(spec.rows[0].0, "title");
    }

    #[test]
    fn first_array_tag_key_wins() {
        let data = entries(vec![
            ("category", FrontmatterValue::Array(vec![FrontmatterValue::Text("a".into())])),
            ("keywords", FrontmatterValue::Array(vec![FrontmatterValue::Text("k".into())])),
        ]);
        let spec = frontmatter_card_spec(Some(&data));
        assert_eq!(spec.tags, vec!["k".to_string()]);
        assert_eq!(spec.rows.len(), 1);
        assert_eq!(spec.rows[0].0, "category");
    }

    #[test]
    fn url_values_become_links_only_for_strings_with_safe_schemes() {
        assert!(is_url("HTTPS://example.com"));
        assert!(is_url("mailto:me@example.com"));
        assert!(!is_url("javascript:alert(1)"));
        assert_eq!(
            render_value(&FrontmatterValue::Text("https://example.com".into())),
            FrontmatterCell::Link {
                href: "https://example.com".into(),
                text: "https://example.com".into(),
            }
        );
        assert_eq!(render_value(&FrontmatterValue::Null), FrontmatterCell::Empty);
        assert_eq!(
            render_value(&FrontmatterValue::Number(2024.0)),
            FrontmatterCell::Text("2024".into())
        );
    }
}
