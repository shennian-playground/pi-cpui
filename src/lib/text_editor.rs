//! Translated from pi-web lib/text-editor.ts (session core).

pub const TEXT_EDITOR_MODULE: &str = "text-editor";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn text_editor_matches_source() {
        assert_eq!(TEXT_EDITOR_MODULE, "text-editor");
    }
}

pub fn editable_text(content:&str)->String{
    content.strip_prefix('\u{feff}').unwrap_or(content).replace("\r\n","\n")
}
pub fn detect_indent_unit(text:&str)->String{
    let mut tab_lines=0usize;
    let mut space_lines=0usize;
    let mut narrowest:Option<usize>=None;
    for line in text.split('\n') {
        if line.starts_with('\t') { tab_lines+=1; continue; }
        let spaces=line.len()-line.trim_start().len();
        if spaces==0 || spaces==line.len() { continue; }
        let run=line.bytes().take_while(|byte|*byte==b' ').count();
        if run==0 { continue; }
        space_lines+=1;
        if run>=2 { narrowest=Some(narrowest.map_or(run,|current|current.min(run))); }
    }
    if tab_lines>space_lines { return "\t".to_string(); }
    " ".repeat(narrowest.map_or(2,|run|run.min(8)))
}
#[cfg(test)]
mod text_editor_extra_tests {
    use super::*;
    #[test]
    fn editor_text_rules_match_source() {
        assert_eq!(editable_text("\u{feff}a\r\nb"),"a\nb");
        assert_eq!(detect_indent_unit("\ta\n\tb\n  c"),"\t");
        assert_eq!(detect_indent_unit("    a\n  b"),"  ");
        assert_eq!(detect_indent_unit("a\nb"),"  ");
    }
}
