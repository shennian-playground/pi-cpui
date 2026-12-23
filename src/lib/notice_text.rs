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
