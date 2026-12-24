//! Translated from pi-web components/AnsiText.tsx (text core).

pub const ANSI_TEXT_COMPONENT: &str = "AnsiText";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ansi_text_matches_source() {
        assert_eq!(ANSI_TEXT_COMPONENT, "AnsiText");
    }
}

pub fn ansi_reverse_wrap(part:&str,reverse:bool)->String{
    if reverse && !part.is_empty() {
        format!("<span class=\"ansi-reverse\">{}</span>",part)
    } else {
        part.to_string()
    }
}
pub fn ansi_links_open_new_tab(html:&str)->String{
    html.replace("<a href=\"","<a target=\"_blank\" rel=\"noopener noreferrer\" href=\"")
}
pub fn ansi_html_postprocess(runs:&[(String,bool)])->String{
    let mut html=String::new();
    for (part,reverse) in runs {
        html.push_str(&ansi_reverse_wrap(part,*reverse));
    }
    ansi_links_open_new_tab(&html)
}
#[cfg(test)]
mod ansi_text_extra_tests {
    use super::*;
    #[test]
    fn reverse_and_links_match_source() {
        assert_eq!(ansi_reverse_wrap("x",true),"<span class=\"ansi-reverse\">x</span>");
        assert_eq!(ansi_reverse_wrap("",true),"");
        assert_eq!(ansi_links_open_new_tab("<a href=\"https://e\">x</a>"),
            "<a target=\"_blank\" rel=\"noopener noreferrer\" href=\"https://e\">x</a>");
    }
}
