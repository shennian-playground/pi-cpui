//! Translated from pi-web components/SvgBlock.tsx (block core).

pub const SVG_BLOCK_COMPONENT: &str = "SvgBlock";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn svg_block_matches_source() {
        assert_eq!(SVG_BLOCK_COMPONENT, "SvgBlock");
    }
}

pub fn svg_image_source(code:&str)->Option<String>{
    let trimmed=code.trim_start();
    if trimmed.contains("<parsererror") { return None; }
    if !trimmed.starts_with("<svg") { return None; }
    let after=&trimmed[4..];
    if !after.starts_with(|ch:char|ch.is_whitespace()||ch=='>'||ch=='/') { return None; }
    if trimmed.contains("xmlns=") {
        if trimmed.contains("xmlns=\"http://www.w3.org/2000/svg\"") || trimmed.contains("xmlns='http://www.w3.org/2000/svg'") {
            return Some(code.to_string());
        }
        return None;
    }
    let pos=code.find("<svg")?;
    Some(format!("{}<svg xmlns=\"http://www.w3.org/2000/svg\"{}", &code[..pos], &code[pos+4..]))
}
pub fn svg_preview_visible(show_preview:bool,is_streaming:bool)->bool{
    show_preview && !is_streaming
}
#[cfg(test)]
mod svg_block_extra_tests {
    use super::*;
    #[test]
    fn svg_rules_match_source() {
        assert!(svg_image_source("<svg><rect/></svg>").unwrap().contains("xmlns=\"http://www.w3.org/2000/svg\""));
        assert!(svg_image_source("<div/>").is_none());
        assert!(svg_preview_visible(true,false));
        assert!(!svg_preview_visible(true,true));
    }
}
