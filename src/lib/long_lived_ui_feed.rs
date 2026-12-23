//! Translated from pi-web lib/long-lived-ui-feed.ts (feed core).

pub const LONG_LIVED_UI_TAB_PREFIX: &str = "extension:";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn long_lived_ui_feed_matches_source() {
        assert_eq!(LONG_LIVED_UI_TAB_PREFIX, "extension:");
    }
}

pub fn strip_ansi(text:&str)->String{
    let chars:Vec<char>=text.chars().collect();
    let mut out=String::new();
    let mut i=0;
    while i<chars.len() {
        if chars[i]=='\u{1b}' && i+1<chars.len() && chars[i+1]=='[' {
            i+=2;
            while i<chars.len() && !('@'..='~').contains(&chars[i]) { i+=1; }
            if i<chars.len() { i+=1; }
            continue;
        }
        out.push(chars[i]);
        i+=1;
    }
    out
}
pub fn long_lived_ui_label(lines:&[&str])->String{
    for line in lines {
        let stripped=strip_ansi(line);
        let replaced:String=stripped.chars().map(|c|if ('\u{2500}'..='\u{259f}').contains(&c) {' '} else {c}).collect();
        let words=replaced.split_whitespace().collect::<Vec<_>>().join(" ");
        if words.chars().any(|c|c.is_alphanumeric()) { return words; }
    }
    String::new()
}
#[cfg(test)]
mod long_lived_ui_feed_extra_tests {
    use super::*;
    #[test]
    fn label_strips_box_drawing_and_ansi() {
        assert_eq!(long_lived_ui_label(&["───","\u{1b}[31m── Title ──\u{1b}[0m"]),"Title");
        assert_eq!(long_lived_ui_label(&["───","   "]),"");
    }
}
