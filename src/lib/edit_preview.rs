//! Translated from pi-web lib/edit-preview.ts (preview core).

pub const EDIT_PREVIEW_CONTEXT_LINES: usize = 4;
pub const EDIT_PREVIEW_MAX_ROWS: usize = 1000;
pub const EDIT_PREVIEW_MAX_LINE_CHARS: usize = 4000;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edit_preview_matches_source() {
        assert_eq!(EDIT_PREVIEW_CONTEXT_LINES, 4);
        assert_eq!(EDIT_PREVIEW_MAX_ROWS, 1000);
    }
}



#[derive(Debug,Clone,PartialEq,Eq)]
pub struct TextLines {
    pub lines: Vec<String>,
    pub last_ended: bool,
}
pub fn text_lines(text:&str)->TextLines{
    if text.is_empty() { return TextLines{lines:Vec::new(),last_ended:false}; }
    let normalized=text.replace("\r\n","\n").replace('\r',"\n");
    let mut lines:Vec<String>=normalized.split('\n').map(|line|line.to_string()).collect();
    let last_ended=lines.len()>1 && lines.last().map(|line|line.is_empty()).unwrap_or(false);
    if last_ended { lines.pop(); }
    TextLines{lines,last_ended}
}
pub fn same_line(a:&TextLines,i:usize,b:&TextLines,j:usize)->bool{
    if a.lines.get(i)!=b.lines.get(j) { return false; }
    let a_ended=i+1<a.lines.len() || a.last_ended;
    let b_ended=j+1<b.lines.len() || b.last_ended;
    a_ended==b_ended
}
pub fn clip_line(text:&str)->String{
    if text.chars().count()<=EDIT_PREVIEW_MAX_LINE_CHARS { return text.to_string(); }
    format!("{}…",text.chars().take(EDIT_PREVIEW_MAX_LINE_CHARS).collect::<String>())
}
pub fn edit_preview_path(path:Option<&str>,file_path:Option<&str>)->Option<String>{
    path.or(file_path).map(|value|value.to_string())
}
pub fn valid_edit_pairs(edits:&[(Option<&str>,Option<&str>)])->Option<Vec<(String,String)>>{
    if edits.is_empty() { return None; }
    let mut pairs=Vec::new();
    for (old,new) in edits {
        match (old,new) {
            (Some(old),Some(new))=>pairs.push((old.to_string(),new.to_string())),
            _=>return None,
        }
    }
    Some(pairs)
}
#[cfg(test)]
mod edit_preview_extra_tests {
    use super::*;
    #[test]
    fn text_lines_and_same_line_match_source() {
        let a=text_lines("one\r\ntwo\n");
        assert_eq!(a.lines,vec!["one","two"]);
        assert!(a.last_ended);
        let b=text_lines("one\ntwo");
        assert!(same_line(&a,0,&b,0));
        assert!(!same_line(&a,1,&b,1));
    }
}
