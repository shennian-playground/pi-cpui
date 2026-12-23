//! Translated from pi-web lib/composer-textarea.ts (pure parts;
//! DOM textarea editing stays browser-side).

pub struct PastedLink {
    pub label: String,
    pub href: String,
    pub occurrence: usize,
}

pub fn replace_links_with_markdown(text: &str, links: &[PastedLink]) -> Option<String> {
    let mut result = String::new();
    let mut search_from = 0usize;
    let mut replaced = false;
    for link in links {
        if link.label.is_empty() || link.href.is_empty() {
            continue;
        }
        let mut index: Option<usize> = None;
        let mut from = 0usize;
        for _ in 0..=link.occurrence {
            match text[from..].find(&link.label) {
                Some(at) => {
                    index = Some(from + at);
                    from = from + at + link.label.len();
                }
                None => {
                    index = None;
                    break;
                }
            }
        }
        let Some(index) = index else { continue };
        if index < search_from {
            continue;
        }
        let escaped_label = link.label.replace('\\', "\\\\").replace('[', "\\[").replace(']', "\\]");
        let escaped_href = link.href.replace('\\', "\\\\").replace('(', "\\(").replace(')', "\\)");
        result.push_str(&text[search_from..index]);
        result.push_str(&format!("[{escaped_label}]({escaped_href})"));
        search_from = index + link.label.len();
        replaced = true;
    }
    if replaced {
        result.push_str(&text[search_from..]);
        Some(result)
    } else {
        None
    }
}

/// The composer's height cap: 30% of the viewport, never under 200px.
pub fn composer_max_height(viewport_height: f32) -> f32 {
    (viewport_height * 0.3).max(200.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn links_match_source() {
        let links = vec![PastedLink { label: "pi".into(), href: "https://x.dev".into(), occurrence: 0 }];
        assert_eq!(replace_links_with_markdown("see pi ok", &links).as_deref(), Some("see [pi](https://x.dev) ok"));
        assert_eq!(replace_links_with_markdown("nothing", &links), None);
        assert!((composer_max_height(720.0) - 216.0).abs() < 0.01);
        assert_eq!(composer_max_height(400.0), 200.0);
    }
}
