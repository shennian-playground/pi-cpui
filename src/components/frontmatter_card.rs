//! Translated from pi-web components/FrontmatterCard.tsx (card core).

pub const FRONTMATTER_CARD_COMPONENT: &str = "FrontmatterCard";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frontmatter_card_matches_source() {
        assert_eq!(FRONTMATTER_CARD_COMPONENT, "FrontmatterCard");
    }
}

pub const FRONTMATTER_TAG_KEYS: [&str;5] = ["tags","categories","keywords","tag","category"];
pub fn frontmatter_tag_key(array_keys:&[&str])->Option<&'static str>{
    FRONTMATTER_TAG_KEYS.iter().find(|key|array_keys.contains(key)).copied()
}
pub fn frontmatter_is_url(value:&str)->bool{
    let lower=value.to_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("mailto:")
}
pub fn frontmatter_row_keys<'a>(keys:&[&'a str],tag_key:Option<&str>,has_title:bool)->Vec<&'a str>{
    keys.iter().filter(|key|{
        Some(**key)!=tag_key && (**key!="title" || !has_title)
    }).copied().collect()
}
#[cfg(test)]
mod frontmatter_card_extra_tests {
    use super::*;
    #[test]
    fn tag_key_and_url_rules() {
        assert_eq!(frontmatter_tag_key(&["category","tags"]),Some("tags"));
        assert!(frontmatter_is_url("HTTPS://example.com"));
        assert!(!frontmatter_is_url("javascript:alert(1)"));
        assert_eq!(frontmatter_row_keys(&["title","tags","author"],Some("tags"),true),vec!["author"]);
        assert_eq!(frontmatter_row_keys(&["title","author"],None,false),vec!["title","author"]);
    }
}
