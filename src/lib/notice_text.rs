//! Translated from pi-web lib/notice-text.ts.
//!
//! Splitting an extension notice into prose and block-character art (a QR
//! code), and prose into text and clickable http(s) URLs.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoticeTextPart {
    pub kind: &'static str,
    pub text: String,
}

fn is_block_element(character: char) -> bool {
    ('\u{2580}'..='\u{259f}').contains(&character)
}

/// `splitNoticeText`: runs of block-character lines become `art`; every line
/// break around a run stays in prose. Joining the parts returns the message.
pub fn split_notice_text(message: &str) -> Vec<NoticeTextPart> {
    let mut parts: Vec<NoticeTextPart> = Vec::new();
    let mut push = |kind: &'static str, text: &str, parts: &mut Vec<NoticeTextPart>| {
        if text.is_empty() {
            return;
        }
        if let Some(last) = parts.last_mut() {
            if last.kind == kind {
                last.text.push_str(text);
                return;
            }
        }
        parts.push(NoticeTextPart { kind, text: text.to_string() });
    };
    let mut previous_is_art = false;
    for (index, line) in message.split('\n').enumerate() {
        let is_art = line.chars().any(is_block_element);
        if index > 0 {
            push(if is_art && previous_is_art { "art" } else { "text" }, "\n", &mut parts);
        }
        push(if is_art { "art" } else { "text" }, line, &mut parts);
        previous_is_art = is_art;
    }
    parts
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoticeLinkPart {
    pub kind: &'static str,
    pub text: String,
}

fn is_trailing_punctuation(character: char) -> bool {
    matches!(character, '.' | ',' | ';' | ':' | '!' | '?')
}

fn trim_url(candidate: &str) -> String {
    let open = candidate.chars().filter(|character| *character == '(').count();
    let mut close = candidate.chars().filter(|character| *character == ')').count();
    let chars: Vec<char> = candidate.chars().collect();
    let mut end = chars.len();
    while end > 0 {
        let last = chars[end - 1];
        if is_trailing_punctuation(last) {
            end -= 1;
        } else if last == ')' && close > open {
            end -= 1;
            close -= 1;
        } else {
            break;
        }
    }
    chars[..end].iter().collect()
}

/// `splitNoticeLinks`: http(s) URLs up to whitespace, quotes, brackets or
/// full-width punctuation.
pub fn split_notice_links(text: &str) -> Vec<NoticeLinkPart> {
    let chars: Vec<char> = text.chars().collect();
    let mut parts = Vec::new();
    let mut index = 0usize;
    let mut last = 0usize;
    while index < chars.len() {
        let lower_tail: String = chars[index..].iter().take(8).collect::<String>().to_lowercase();
        if !(lower_tail.starts_with("http://") || lower_tail.starts_with("https://")) {
            index += 1;
            continue;
        }
        let start = index;
        let mut end = index;
        while end < chars.len() {
            let character = chars[end];
            if character.is_whitespace()
                || matches!(character, '<' | '>' | '"' | '\'' | '`' | ']' | '}')
                || matches!(character, '。' | '，' | '、' | '；' | '：' | '！' | '？' | '）' | '」' | '』' | '】')
            {
                break;
            }
            end += 1;
        }
        let candidate: String = chars[start..end].iter().collect();
        let url = trim_url(&candidate);
        let after_scheme = url.split_once("://").map(|(_, rest)| rest).unwrap_or("");
        if after_scheme.is_empty() || after_scheme.starts_with('/') {
            index = end;
            continue;
        }
        if start > last {
            parts.push(NoticeLinkPart { kind: "text", text: chars[last..start].iter().collect() });
        }
        parts.push(NoticeLinkPart { kind: "link", text: url.clone() });
        last = start + url.chars().count();
        index = end;
    }
    if last < chars.len() {
        parts.push(NoticeLinkPart { kind: "text", text: chars[last..].iter().collect() });
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_art_is_split_from_prose() {
        let parts = split_notice_text("Scan:\n██ ██\n██ ██\nDone");
        assert_eq!(parts[0], NoticeTextPart { kind: "text", text: "Scan:\n".into() });
        assert_eq!(parts[1].kind, "art");
        assert_eq!(parts[1].text, "██ ██\n██ ██");
        assert_eq!(parts[2], NoticeTextPart { kind: "text", text: "\nDone".into() });
        assert_eq!(parts.iter().map(|part| part.text.as_str()).collect::<String>(), "Scan:\n██ ██\n██ ██\nDone");
    }

    #[test]
    fn plain_text_is_one_part() {
        assert_eq!(split_notice_text("hello"), vec![NoticeTextPart { kind: "text", text: "hello".into() }]);
        assert!(split_notice_text("").is_empty());
    }

    #[test]
    fn urls_are_split_out() {
        let parts = split_notice_links("Open http://localhost:3000.");
        assert_eq!(parts[0], NoticeLinkPart { kind: "text", text: "Open ".into() });
        assert_eq!(parts[1], NoticeLinkPart { kind: "link", text: "http://localhost:3000".into() });
        assert_eq!(parts[2], NoticeLinkPart { kind: "text", text: ".".into() });
    }

    #[test]
    fn balanced_parentheses_stay() {
        let parts = split_notice_links("see https://x/wiki/Foo_(bar) ok");
        assert_eq!(parts[1].text, "https://x/wiki/Foo_(bar)");
        let parts = split_notice_links("(https://x)");
        assert_eq!(parts[1].text, "https://x");
    }

    #[test]
    fn ipv6_and_full_width_punctuation() {
        let parts = split_notice_links("打开 http://[::1]:3000。next");
        assert_eq!(parts[1].text, "http://[::1]:3000");
        assert_eq!(parts[2].text, "。next");
    }

    #[test]
    fn bare_scheme_is_not_a_link() {
        assert_eq!(split_notice_links("https://"), vec![NoticeLinkPart { kind: "text", text: "https://".into() }]);
        assert!(split_notice_links("no links").iter().all(|part| part.kind == "text"));
    }
}
