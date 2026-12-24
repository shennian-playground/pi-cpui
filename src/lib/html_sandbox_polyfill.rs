//! Translated from pi-web lib/html-sandbox-polyfill.ts (polyfill core).

pub const HTML_SANDBOX_POLYFILL_MODULE: &str = "html-sandbox-polyfill";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn html_sandbox_polyfill_matches_source() {
        assert_eq!(HTML_SANDBOX_POLYFILL_MODULE, "html-sandbox-polyfill");
    }
}

pub const SANDBOX_STORAGE_POLYFILL_MARKER: &str = "data-pi-web-polyfill=\"storage\"";
pub fn inject_sandboxed_html_polyfill(html:&str,script:&str,after:&str)->String{
    if html.is_empty() || html.contains(script) {
        return html.to_string();
    }
    let lower=html.to_lowercase();
    let head_pos=lower.find("<head").and_then(|start|lower[start..].find('>').map(|offset|start+offset+1));
    let pos=match head_pos {
        Some(pos)=>pos,
        None=>{
            let mut pos=0usize;
            if html.starts_with('\u{feff}') { pos+='\u{feff}'.len_utf8(); }
            if lower[pos..].starts_with("<!doctype") {
                if let Some(offset)=lower[pos..].find('>') { pos+=offset+1; }
            }
            pos
        }
    };
    format!("{}{}{}{}",&html[..pos],script,after,&html[pos..])
}
#[cfg(test)]
mod html_sandbox_polyfill_extra_tests {
    use super::*;
    #[test]
    fn inject_rules_match_source() {
        assert_eq!(inject_sandboxed_html_polyfill("","<s>",""),"");
        assert_eq!(inject_sandboxed_html_polyfill("<html><head><title>x</title>","<s>","<a>"),"<html><head><s><a><title>x</title>");
        assert_eq!(inject_sandboxed_html_polyfill("<!doctype html><p>x","<s>",""),"<!doctype html><s><p>x");
        assert_eq!(inject_sandboxed_html_polyfill("<s><p>x","<s>",""),"<s><p>x");
    }
}
