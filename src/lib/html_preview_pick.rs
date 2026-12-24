//! Translated from pi-web lib/html-preview-pick.ts.
//!
//! Picking an element in the HTML preview: every start tag of a page carries
//! the source lines the element spans (`data-pi-l="12-18"`).
//!
//! TODO(untranslated): tagHtmlSourceLines / HTML_PREVIEW_PICK_SCRIPT — parse5
//! builds the browser's tree and the picker script is DOM JavaScript. The line
//! arithmetic and the attribute insertion are translated; the caller supplies
//! the parsed elements (`tag_html_source_lines_with`) and the picker script.

pub const HTML_PICK_ATTRIBUTE: &str = "data-pi-l";

/// One parse5 element's source location, reduced to the fields this module
/// reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocatedElement {
    pub tag_name: Option<String>,
    pub start_line: usize,
    pub end_line: usize,
    pub end_offset: usize,
    pub start_tag_start: usize,
    pub start_tag_end: usize,
    pub start_tag_end_line: usize,
    pub end_tag_end_line: Option<usize>,
}

/// `lineBreaks(text)`: CRLF, CR or LF count once each.
pub fn line_breaks(text: &str) -> usize {
    let bytes = text.as_bytes();
    let mut count = 0;
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'\r' => {
                count += 1;
                if bytes.get(index + 1) == Some(&b'\n') {
                    index += 2;
                } else {
                    index += 1;
                }
            }
            b'\n' => {
                count += 1;
                index += 1;
            }
            _ => index += 1,
        }
    }
    count
}

/// `trailingLineBreaks`: breaks in blanks, `</body>` and `</html>` before an
/// implied element end.
pub fn trailing_line_breaks(html: &str, end: usize) -> usize {
    let bytes = html.as_bytes();
    let mut from = end.min(bytes.len());
    loop {
        while from > 0 && (bytes[from - 1] as char).is_whitespace() {
            from -= 1;
        }
        if from == 0 || bytes[from - 1] != b'>' {
            break;
        }
        let Some(open_offset) = html[..from - 1].rfind('<') else {
            break;
        };
        let closing = html[open_offset..from].to_ascii_lowercase();
        let closing = closing.trim();
        // `/^<\/(?:body|html)\s*>$/i`: whitespace may sit
        // between the name and the `>`.
        let closes_document = |tag: &str| -> bool {
            let Some(rest) = closing.strip_prefix(tag) else {
                return false;
            };
            rest.ends_with('>')
                && rest[..rest.len() - 1].chars().all(|character| character.is_whitespace())
        };
        if !(closes_document("</body") || closes_document("</html>")) {
            break;
        }
        from = open_offset;
    }
    line_breaks(&html[from..end.min(bytes.len())])
}

fn written_tag_len(html: &str, start_tag_start: usize, start_tag_end: usize) -> Option<usize> {
    let tag = &html[start_tag_start..start_tag_end];
    if !tag.starts_with('<') {
        return None;
    }
    let mut len = 1;
    for character in tag[1..].chars() {
        if character.is_whitespace() || matches!(character, '/' | '>') {
            break;
        }
        len += character.len_utf8();
    }
    Some(len)
}

/// `tagHtmlSourceLines` over already-parsed elements: insert the attribute at
/// the end of each start tag's written name.
pub fn tag_html_source_lines_with(html: &str, elements: &[LocatedElement]) -> String {
    if html.is_empty() {
        return html.to_string();
    }
    let mut inserts: Vec<(usize, String)> = Vec::new();
    for element in elements {
        if element.tag_name.is_none() {
            continue;
        }
        let end_line = match element.end_tag_end_line {
            Some(end_line) => end_line,
            None => element
                .start_tag_end_line
                .max(element.end_line.saturating_sub(trailing_line_breaks(html, element.end_offset))),
        };
        let lines = if end_line > element.start_line {
            format!("{}-{end_line}", element.start_line)
        } else {
            element.start_line.to_string()
        };
        let Some(written) = written_tag_len(html, element.start_tag_start, element.start_tag_end) else {
            continue;
        };
        let at = element.start_tag_start + written;
        if at > 0 && !inserts.iter().any(|(offset, _)| *offset == at) {
            inserts.push((at, format!(" {HTML_PICK_ATTRIBUTE}=\"{lines}\"")));
        }
    }
    if inserts.is_empty() {
        return html.to_string();
    }
    inserts.sort_by_key(|(offset, _)| *offset);
    let mut parts = String::new();
    let mut from = 0usize;
    for (offset, insert) in inserts {
        parts.push_str(&html[from..offset]);
        parts.push_str(&insert);
        from = offset;
    }
    parts.push_str(&html[from..]);
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attribute_name_matches_source() {
        assert_eq!(HTML_PICK_ATTRIBUTE, "data-pi-l");
    }

    #[test]
    fn line_breaks_count_crlf_once() {
        assert_eq!(line_breaks("a\nb\r\nc\rd"), 3);
        assert_eq!(line_breaks(""), 0);
        assert_eq!(line_breaks("no breaks"), 0);
    }

    #[test]
    fn trailing_breaks_skip_closing_document_tags() {
        let html = "<p>x</p>\n\n</body>\n</html>\n";
        let end = html.len();
        assert_eq!(trailing_line_breaks(html, end), 4);
        let plain = "<p>x</p>";
        assert_eq!(trailing_line_breaks(plain, plain.len()), 0);
    }

    #[test]
    fn tags_carry_their_source_lines() {
        let html = "<div>\n<span>x</span>\n</div>";
        let elements = vec![
            LocatedElement {
                tag_name: Some("div".into()),
                start_line: 1,
                end_line: 3,
                end_offset: html.len(),
                start_tag_start: 0,
                start_tag_end: 5,
                start_tag_end_line: 1,
                end_tag_end_line: Some(3),
            },
            LocatedElement {
                tag_name: Some("span".into()),
                start_line: 2,
                end_line: 2,
                end_offset: html.len() - 6,
                start_tag_start: 6,
                start_tag_end: 12,
                start_tag_end_line: 2,
                end_tag_end_line: Some(2),
            },
        ];
        let tagged = tag_html_source_lines_with(html, &elements);
        assert!(tagged.contains("<div data-pi-l=\"1-3\">"));
        assert!(tagged.contains("<span data-pi-l=\"2\">"));
    }

    #[test]
    fn implied_ends_stop_before_the_closing_document() {
        let html = "<p>x\n\n</body>";
        let element = LocatedElement {
            tag_name: Some("p".into()),
            start_line: 1,
            end_line: 4,
            end_offset: html.len(),
            start_tag_start: 0,
            start_tag_end: 3,
            start_tag_end_line: 1,
            end_tag_end_line: None,
        };
        let tagged = tag_html_source_lines_with(html, &[element]);
        assert!(tagged.contains("<p data-pi-l=\"1-2\">"), "{tagged}");
    }

    #[test]
    fn empty_or_untagged_pages_are_unchanged() {
        assert_eq!(tag_html_source_lines_with("", &[]), "");
        let html = "<div></div>";
        assert_eq!(tag_html_source_lines_with(html, &[]), html);
    }
}

#[cfg(test)]
mod html_preview_pick_depth_tests {
    use super::*;

    #[test]
    fn line_breaks_count_every_break_kind_once() {
        assert_eq!(line_breaks("a\r\nb"), 1);
        assert_eq!(line_breaks("a\rb"), 1);
        assert_eq!(line_breaks("a\nb"), 1);
        assert_eq!(line_breaks("\r\n\r\n"), 2);
    }

    #[test]
    fn trailing_breaks_skip_the_document_end_with_padding() {
        // `/^<\/(?:body|html)\s*>$/i` accepts whitespace
        // before the `>`.
        let html = "<p>x</p>\n\n</body >\n</html>\n";
        assert_eq!(trailing_line_breaks(html, html.len()), 4);
        // A closing tag of anything else is a real end.
        let html = "<p>x</p>\n</div>\n";
        assert_eq!(trailing_line_breaks(html, html.len()), 0);
        // No closing document tag: the element's own end.
        let html = "<p>x\n\n";
        assert_eq!(trailing_line_breaks(html, html.len()), 2);
    }

    #[test]
    fn a_tag_name_is_written_as_it_was() {
        // The name as written: parse5 renames some (`<image>`
        // becomes `img`), so the written name is used.
        let html = "<image src=x>";
        let element = LocatedElement {
            tag_name: Some("image".into()),
            start_line: 1,
            end_line: 1,
            end_offset: html.len(),
            start_tag_start: 0,
            start_tag_end: 13,
            start_tag_end_line: 1,
            end_tag_end_line: Some(1),
        };
        let tagged = tag_html_source_lines_with(html, &[element]);
        assert!(tagged.contains("<image data-pi-l=\"1\""));
    }

    #[test]
    fn a_reopened_tag_shares_its_insertion_point() {
        // Two elements whose written tags start at the
        // same offset: only the first insert lands.
        let html = "<div><span>x</span></div>";
        let first = LocatedElement {
            tag_name: Some("div".into()),
            start_line: 1,
            end_line: 1,
            end_offset: html.len(),
            start_tag_start: 0,
            start_tag_end: 5,
            start_tag_end_line: 1,
            end_tag_end_line: Some(1),
        };
        let duplicate = LocatedElement {
            tag_name: Some("div".into()),
            start_line: 1,
            end_line: 1,
            end_offset: html.len(),
            start_tag_start: 0,
            start_tag_end: 5,
            start_tag_end_line: 1,
            end_tag_end_line: Some(1),
        };
        let tagged = tag_html_source_lines_with(html, &[first, duplicate]);
        assert_eq!(tagged.matches("data-pi-l").count(), 1);
    }
}
