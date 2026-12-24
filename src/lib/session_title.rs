//! Translated from pi-web lib/session-title.ts (pure parts).

pub const TITLE_TIMEOUT_MS: u64 = 90_000;
pub const TITLE_MAX_TOKENS: usize = 256;
pub const MAX_TITLE_LENGTH: usize = 80;
pub const USER_CHARS: usize = 800;
pub const ASSISTANT_CHARS: usize = 300;
pub const LAST_ASSISTANT_CHARS: usize = 600;
pub const SUMMARY_CHARS: usize = 600;
pub const TRANSCRIPT_CHARS: usize = 6000;
pub const TRANSCRIPT_HEAD_CHARS: usize = 2400;

pub fn clip(text: &str, max: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max {
        text.to_string()
    } else {
        chars[..max].iter().collect::<String>() + "…"
    }
}

fn strip_wrapping_quotes(value: &str) -> String {
    let pairs = [('"', '"'), ('\'', '\''), ('`', '`'), ('\u{201c}', '\u{201d}'), ('\u{300c}', '\u{300d}'), ('\u{300e}', '\u{300f}')];
    for (start, end) in pairs {
        if value.starts_with(start) && value.ends_with(end) && value.chars().count() > 2 {
            let inner: String = value.chars().skip(1).take(value.chars().count() - 2).collect();
            return inner.trim().to_string();
        }
    }
    value.to_string()
}

pub fn parse_generated_session_title(raw: &str) -> Result<String, String> {
    let mut value = raw.trim().to_string();
    if value.starts_with("```") && value.ends_with("```") && value.len() > 6 {
        let inner = &value[3..value.len() - 3];
        let inner = match inner.find('\n') {
            Some(at) if !inner[..at].contains(char::is_whitespace) || inner[..at].trim().len() < inner[..at].len() => &inner[at + 1..],
            _ => inner,
        };
        value = inner.trim().to_string();
    }
    value = value.lines().next().unwrap_or("").to_string();
    for prefix in ["session title", "title", "标题"] {
        let lower = value.to_lowercase();
        if lower.starts_with(prefix) {
            let rest = value[prefix.len()..].trim_start();
            if let Some(stripped) = rest.strip_prefix([':', '：', '-']) {
                value = stripped.trim_start().to_string();
                break;
            }
        }
    }
    value = strip_wrapping_quotes(&value);
    value = value.split_whitespace().collect::<Vec<_>>().join(" ");
    value = value.trim_end_matches(['。', '.', '!']).trim().to_string();
    if !value.chars().any(|c| c.is_alphanumeric()) {
        return Err("The model did not return a usable session title".into());
    }
    let chars: Vec<char> = value.chars().collect();
    if chars.len() > MAX_TITLE_LENGTH {
        value = chars[..MAX_TITLE_LENGTH].iter().collect::<String>().trim().to_string();
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn title_matches_source() {
        assert_eq!(parse_generated_session_title("标题：修复登录。").unwrap(), "修复登录");
        assert_eq!(parse_generated_session_title("\"Hello World\"").unwrap(), "Hello World");
        assert!(parse_generated_session_title("...").is_err());
        assert_eq!(clip("abcdef", 3), "abc…");
    }
}

pub fn resolve_title_thinking_level(reasoning:bool,api:&str,model_id:&str,supported:&[&str])->String{
    if !reasoning {return "off".to_string();}
    let rejects_minimal=api=="google-generative-ai" || model_id.to_ascii_lowercase().contains("gemini");
    if rejects_minimal {
        if let Some(level)=supported.iter().find(|level|**level!="off" && **level!="minimal") {
            return level.to_string();
        }
    }
    supported.first().copied().unwrap_or("off").to_string()
}
#[cfg(test)]
mod session_title_extra_tests {
    use super::*;
    #[test]
    fn thinking_rules_match_source() {
        assert_eq!(resolve_title_thinking_level(false,"openai","gpt",&["off","low"]),"off");
        assert_eq!(resolve_title_thinking_level(true,"google-generative-ai","gemini",&["off","minimal","low"]),"low");
        assert_eq!(resolve_title_thinking_level(true,"openai","gpt",&["off","low"]),"off");
    }
}
