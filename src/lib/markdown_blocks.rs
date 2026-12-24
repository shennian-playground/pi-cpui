//! Translated from pi-web lib/markdown-blocks.ts (core rules:
//! split after blank lines outside fences/math/html, definitions
//! keep the message whole; parseFenceBlock).

fn fence_marker(line: &str) -> Option<(char, usize)> {
    let trimmed = line.trim_start_matches(' ');
    if line.len() - trimmed.len() > 3 {
        return None;
    }
    let marker = trimmed.chars().next()?;
    if marker != '`' && marker != '~' {
        return None;
    }
    let size = trimmed.chars().take_while(|c| *c == marker).count();
    if size < 3 {
        return None;
    }
    if marker == '`' && trimmed[size..].contains('`') {
        return None;
    }
    Some((marker, size))
}

fn is_list_item(line: &str) -> bool {
    let mut chars = line.chars();
    match chars.next() {
        Some('*' | '+' | '-') => matches!(chars.next(), Some(' ' | '\t') | None),
        Some(c) if c.is_ascii_digit() => {
            let rest: String = line.chars().skip_while(|c| c.is_ascii_digit()).collect();
            (rest.starts_with('.') || rest.starts_with(')'))
                && matches!(rest[1..].chars().next(), Some(' ' | '\t') | None)
        }
        _ => false,
    }
}

fn is_definition(line: &str) -> bool {
    let trimmed = line.trim_start_matches(' ');
    line.len() - trimmed.len() <= 3
        && trimmed.starts_with('[')
        && trimmed.contains("]:")
}

pub fn split_markdown_blocks(markdown: &str) -> Vec<String> {
    let mut blocks: Vec<String> = Vec::new();
    let mut current: Vec<&str> = Vec::new();
    let mut fence: Option<(char, usize)> = None;
    let mut in_math = false;
    let mut raw_html = false;
    let mut after_blank = false;
    for line in markdown.split('\n') {
        let blank = line.trim().is_empty();
        if after_blank
            && !blank
            && fence.is_none()
            && !in_math
            && !raw_html
            && !current.is_empty()
            && !line.starts_with([' ', '\t'])
            && !is_list_item(line)
        {
            blocks.push(current.join("\n") + "\n");
            current = Vec::new();
        }
        current.push(line);
        if let Some((marker, size)) = fence_marker(line) {
            match fence {
                None => fence = Some((marker, size)),
                Some((m, s)) if marker == m && size >= s => fence = None,
                _ => {}
            }
        } else if fence.is_none() {
            if is_definition(line) {
                return vec![markdown.to_string()];
            }
            if prose_has_html_tag(line) {
                raw_html = true;
            }
            if strip_inline_code(line).matches("$$").count() % 2 == 1 {
                in_math = !in_math;
            }
        }
        after_blank = blank;
    }
    blocks.push(current.join("\n"));
    blocks
}

pub struct FenceBlock {
    pub lang: String,
    pub code: String,
    pub closed: bool,
}

pub fn parse_fence_block(block: &str) -> Option<FenceBlock> {
    if block.contains('\r') {
        return None;
    }
    let lines: Vec<&str> = block.split('\n').collect();
    let first = lines.first()?;
    let (marker, size) = fence_marker(first)?;
    if first.starts_with(' ') {
        return None;
    }
    let info = first[size..].trim();
    let lang = info.split_whitespace().next().unwrap_or("").to_lowercase();
    if lang.contains(['\\', '&']) || lang == "math" {
        return None;
    }
    let mut close: Option<usize> = None;
    for (i, line) in lines.iter().enumerate().skip(1) {
        if let Some((m, s)) = fence_marker(line) {
            if m == marker && s >= size && line.trim().chars().all(|c| c == marker) {
                close = Some(i);
                break;
            }
        }
    }
    if let Some(c) = close {
        if lines[c + 1..].iter().any(|l| !l.trim().is_empty()) {
            return None;
        }
    }
    let closed = close.is_some();
    let end = match close {
        Some(c) => c,
        None if lines.len() > 1 && lines[lines.len() - 1].is_empty() => lines.len() - 1,
        None => lines.len(),
    };
    Some(FenceBlock { lang, code: lines[1..end].join("\n"), closed })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blocks_match_source() {
        let blocks = split_markdown_blocks("para one\n\npara two");
        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks.concat(), "para one\n\npara two");
        let fenced = split_markdown_blocks("```rust\ncode\n\nstill code\n```\n\nafter");
        assert_eq!(fenced.len(), 2);
        let def = split_markdown_blocks("[guide]: https://x\n\ntext");
        assert_eq!(def.len(), 1);
        let fence = parse_fence_block("```rust\nfn main() {}\n```").unwrap();
        assert_eq!(fence.lang, "rust");
        assert!(fence.closed);
        assert!(parse_fence_block("```math\nx\n```").is_none());
    }
}

pub fn strip_inline_code(line:&str)->String{
    let mut out=String::new();
    let mut chars=line.chars().peekable();
    while let Some(ch)=chars.next() {
        if ch=='`' {
            let mut closed=false;
            for inner in chars.by_ref() {
                if inner=='`' { closed=true; break; }
            }
            if !closed { out.push('`'); }
        } else {
            out.push(ch);
        }
    }
    out
}
pub fn prose_has_html_tag(line:&str)->bool{
    let prose=strip_inline_code(line);
    let bytes=prose.as_bytes();
    bytes.windows(2).any(|pair|pair[0]==b'<' && (pair[1].is_ascii_alphabetic() || matches!(pair[1],b'!'|b'/'|b'?')))
}
#[cfg(test)]
mod markdown_blocks_extra_tests {
    use super::*;
    #[test]
    fn html_inside_inline_code_does_not_block_split() {
        assert!(!prose_has_html_tag("use `<b>` here"));
        assert!(prose_has_html_tag("<details>"));
        assert_eq!(strip_inline_code("a `x` b"),"a  b");
    }
}
