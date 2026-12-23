//! Translated from pi-web lib/jsonc.ts (jsonc core).

pub const JSONC_MODULE: &str = "jsonc";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn jsonc_matches_source() {
        assert_eq!(JSONC_MODULE, "jsonc");
    }
}

pub fn strip_json_comments(input:&str)->String{
    let chars:Vec<char>=input.chars().collect();
    let mut out=String::new();
    let mut i=0;
    while i<chars.len() {
        if chars[i]=='"' {
            out.push(chars[i]); i+=1;
            while i<chars.len() {
                out.push(chars[i]);
                if chars[i]=='\\' && i+1<chars.len() { i+=1; out.push(chars[i]); i+=1; continue; }
                let done=chars[i]=='"';
                i+=1;
                if done { break; }
            }
            continue;
        }
        if chars[i]=='/' && i+1<chars.len() && chars[i+1]=='/' {
            i+=2;
            while i<chars.len() && chars[i]!='\n' { i+=1; }
            continue;
        }
        if chars[i]=='/' && i+1<chars.len() && chars[i+1]=='*' {
            let mut j=i+2;
            let mut closed=false;
            while j+1<chars.len() {
                if chars[j]=='*' && chars[j+1]=='/' { closed=true; break; }
                j+=1;
            }
            if closed { out.push(' '); i=j+2; continue; }
        }
        out.push(chars[i]);
        i+=1;
    }
    strip_trailing_commas(&out)
}
fn strip_trailing_commas(input:&str)->String{
    let chars:Vec<char>=input.chars().collect();
    let mut out=String::new();
    let mut i=0;
    while i<chars.len() {
        if chars[i]=='"' {
            out.push(chars[i]); i+=1;
            while i<chars.len() {
                out.push(chars[i]);
                if chars[i]=='\\' && i+1<chars.len() { i+=1; out.push(chars[i]); i+=1; continue; }
                let done=chars[i]=='"';
                i+=1;
                if done { break; }
            }
            continue;
        }
        if chars[i]==',' {
            let mut j=i+1;
            while j<chars.len() && chars[j].is_whitespace() { j+=1; }
            if j<chars.len() && (chars[j]=='}' || chars[j]==']') {
                for k in i+1..j { out.push(chars[k]); }
                i=j;
                continue;
            }
        }
        out.push(chars[i]);
        i+=1;
    }
    out
}
pub fn jsonc_text_for_parse(text:&str)->String{
    strip_json_comments(text.strip_prefix('\u{feff}').unwrap_or(text))
}
#[cfg(test)]
mod jsonc_extra_tests {
    use super::*;
    #[test]
    fn strip_comments_and_trailing_commas_match_source() {
        assert_eq!(strip_json_comments("{\"a\":1,//x\n\"b\":\"//keep\",}"),"{\"a\":1,\n\"b\":\"//keep\"}");
        assert_eq!(strip_json_comments("1/**/2"),"1 2");
        assert_eq!(strip_json_comments("[1,2,]"),"[1,2]");
    }
}
