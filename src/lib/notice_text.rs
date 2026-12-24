//! Translated from pi-web lib/notice-text.ts.

#[derive(Clone, Debug, PartialEq)]
pub struct NoticeTextPart {
    pub is_art: bool,
    pub text: String,
}

pub fn split_notice_text(message: &str) -> Vec<NoticeTextPart> {
    let mut parts: Vec<NoticeTextPart> = Vec::new();
    let mut push = |is_art: bool, text: &str| {
        if text.is_empty() {
            return;
        }
        if let Some(last) = parts.last_mut().filter(|part| part.is_art == is_art) {
            last.text.push_str(text);
        } else {
            parts.push(NoticeTextPart { is_art, text: text.to_string() });
        }
    };
    let mut previous_is_art = false;
    for (index, line) in message.split('\n').enumerate() {
        let is_art = line.chars().any(|ch| ('\u{2580}'..='\u{259f}').contains(&ch));
        if index > 0 {
            push(is_art && previous_is_art, "\n");
        }
        push(is_art, line);
        previous_is_art = is_art;
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn notice_matches_source() {
        let parts = split_notice_text("hi\n\u{2588}\u{2588}\nbye");
        assert_eq!(parts.len(), 3);
        assert!(parts[1].is_art);
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NoticeLinkPart {
    pub is_link: bool,
    pub text: String,
}
fn trim_notice_url(candidate:&str)->&str{
    let open=candidate.matches('(').count();
    let mut close=candidate.matches(')').count();
    let mut end=candidate.len();
    while end>0 {
        let last=candidate[..end].chars().last().unwrap();
        if matches!(last,'.'|','|';'|':'|'!'|'?') {
            end-=last.len_utf8();
        } else if last==')' && close>open {
            end-=1;
            close-=1;
        } else { break; }
    }
    &candidate[..end]
}
pub fn split_notice_links(text:&str)->Vec<NoticeLinkPart>{
    let lower=text.to_lowercase();
    let mut parts=Vec::new();
    let mut last=0usize;
    let mut search_from=0usize;
    loop {
        let http=lower[search_from..].find("http://").map(|i|i+search_from);
        let https=lower[search_from..].find("https://").map(|i|i+search_from);
        let start=match (http,https) {
            (Some(a),Some(b))=>a.min(b),
            (Some(a),None)=>a,
            (None,Some(b))=>b,
            (None,None)=>break,
        };
        let mut end=start;
        for (offset,ch) in text[start..].char_indices() {
            if ch.is_whitespace() || matches!(ch,'<'|'>'|'"'|'\''|'`'|'\\'|']'|'}'|'。'|'，'|'、'|'；'|'：'|'！'|'？'|'）'|'」'|'』'|'】') {
                break;
            }
            end=start+offset+ch.len_utf8();
        }
        let candidate=&text[start..end];
        let url=trim_notice_url(candidate);
        let after_scheme=url.split("://").nth(1).unwrap_or("");
        if after_scheme.is_empty() || after_scheme.starts_with('/') {
            search_from=end.max(start+1);
            continue;
        }
        if start>last {
            parts.push(NoticeLinkPart{is_link:false,text:text[last..start].to_string()});
        }
        parts.push(NoticeLinkPart{is_link:true,text:url.to_string()});
        last=start+url.len();
        search_from=last;
    }
    if last<text.len() {
        parts.push(NoticeLinkPart{is_link:false,text:text[last..].to_string()});
    }
    parts
}
#[cfg(test)]
mod notice_text_extra_tests {
    use super::*;
    #[test]
    fn links_split_and_trim() {
        let parts=split_notice_links("Open http://localhost:3000.");
        assert_eq!(parts.len(),3);
        assert_eq!(parts[1].text,"http://localhost:3000");
        assert_eq!(parts[2].text,".");
        let wiki=split_notice_links("see https://example.com/wiki/Foo_(bar) end");
        assert_eq!(wiki[1].text,"https://example.com/wiki/Foo_(bar)");
    }
}
