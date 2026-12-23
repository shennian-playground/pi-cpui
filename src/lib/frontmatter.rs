//! Translated from pi-web lib/frontmatter.ts (block extraction core).

#[derive(Clone, Debug, PartialEq)]
pub struct FrontmatterBlock {
    pub yaml: String,
    pub rest: String,
}

pub fn extract_frontmatter(markdown: &str) -> Option<FrontmatterBlock> {
    let text = markdown.strip_prefix('\u{feff}').unwrap_or(markdown);
    let mut lines = text.split_inclusive('\n');
    let first = lines.next()?;
    if first.trim_end_matches(['\r', '\n']).trim_end() != "---" {
        return None;
    }
    let mut yaml = String::new();
    for line in lines {
        if line.trim_end_matches(['\r', '\n']).trim_end() == "---" {
            let consumed = first.len() + yaml.len() + line.len();
            return Some(FrontmatterBlock {
                yaml: yaml.trim_end_matches(['\r', '\n']).to_string(),
                rest: text[consumed..].to_string(),
            });
        }
        yaml.push_str(line);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frontmatter_matches_source() {
        let block = extract_frontmatter("---\ntitle: Hi\n---\nBody").unwrap();
        assert_eq!(block.yaml, "title: Hi");
        assert_eq!(block.rest, "Body");
    }
}
