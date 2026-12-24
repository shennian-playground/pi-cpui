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

#[derive(Debug,Clone,PartialEq)]
pub enum FrontmatterValue {
    Null,
    Text(String),
    Number(f64),
    Bool(bool),
    Array(Vec<FrontmatterValue>),
    Json(String),
}
pub fn format_frontmatter_value(value:&FrontmatterValue)->String{
    match value {
        FrontmatterValue::Null=>"".to_string(),
        FrontmatterValue::Text(text)=>text.clone(),
        FrontmatterValue::Number(number)=>{
            if number.fract()==0.0 { format!("{}",*number as i64) } else { number.to_string() }
        }
        FrontmatterValue::Bool(value)=>value.to_string(),
        FrontmatterValue::Array(items)=>items.iter().map(format_frontmatter_value).filter(|item|!item.is_empty()).collect::<Vec<_>>().join(", "),
        FrontmatterValue::Json(json)=>json.clone(),
    }
}
pub fn get_frontmatter_title(value:&FrontmatterValue)->Option<String>{
    match value {
        FrontmatterValue::Text(text)=>{
            let trimmed=text.trim();
            if trimmed.is_empty() { None } else { Some(trimmed.to_string()) }
        }
        FrontmatterValue::Number(_)|FrontmatterValue::Bool(_)=>Some(format_frontmatter_value(value)),
        _=>None,
    }
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum MarkdownMetadataDecision { NoBlock, EmptyBlock, Mapping, NotMapping }
pub fn split_markdown_metadata_decision(markdown:&str,parsed_is_mapping:bool)->MarkdownMetadataDecision{
    match extract_frontmatter(markdown) {
        None=>MarkdownMetadataDecision::NoBlock,
        Some(block) if block.yaml.trim().is_empty()=>MarkdownMetadataDecision::EmptyBlock,
        Some(_) if parsed_is_mapping=>MarkdownMetadataDecision::Mapping,
        Some(_)=>MarkdownMetadataDecision::NotMapping,
    }
}
#[cfg(test)]
mod frontmatter_extra_tests {
    use super::*;
    #[test]
    fn format_and_title_match_source() {
        assert_eq!(format_frontmatter_value(&FrontmatterValue::Array(vec![
            FrontmatterValue::Text("a".into()),FrontmatterValue::Null,FrontmatterValue::Number(2.0)])),"a, 2");
        assert_eq!(get_frontmatter_title(&FrontmatterValue::Text("  Hi ".into())),Some("Hi".into()));
        assert_eq!(get_frontmatter_title(&FrontmatterValue::Text(" ".into())),None);
        assert_eq!(split_markdown_metadata_decision("---\n---\nBody",false),MarkdownMetadataDecision::EmptyBlock);
    }
}
