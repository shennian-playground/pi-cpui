//! Translated from pi-web components/MermaidBlock.tsx (numeric layout).

pub const MERMAID_ICON_SIZE: f32 = 13.0;
pub const MERMAID_FONT_SIZE: f32 = 12.5;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mermaid_matches_source() {
        assert_eq!(MERMAID_ICON_SIZE, 13.0);
    }
}

pub fn mermaid_svg_cache_key(is_dark:bool,code:&str)->String{
    format!("{}\n{}",if is_dark {"dark"} else {"light"},code)
}
#[cfg(test)]
mod mermaid_block_extra_tests {
    use super::*;
    #[test]
    fn cache_rules_match_source() {
        assert_eq!(mermaid_svg_cache_key(true,"graph TD"),"dark\ngraph TD");
        assert_eq!(mermaid_svg_cache_key(false,"graph TD"),"light\ngraph TD");
    }
}
