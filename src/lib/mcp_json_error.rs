//! Translated from pi-web lib/mcp-json-error.ts (mcp core).

pub const MCP_JSON_ERROR_MODULE: &str = "mcp-json-error";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_json_error_matches_source() {
        assert_eq!(MCP_JSON_ERROR_MODULE, "mcp-json-error");
    }
}

pub const TOKEN_CONTEXT: usize = 10;
pub fn describe_position(text:&str,position:usize)->String{
    let before:String=text.chars().take(position).collect();
    let line=before.matches('\n').count()+1;
    let column=match before.rfind('\n') {
        Some(index)=>before[index..].chars().count(),
        None=>position+1,
    };
    format!("at position {} (line {} column {})",position,line,column)
}
pub fn shown_token(token:char)->String{
    if token.is_alphanumeric() { return String::new(); }
    if token.is_ascii_punctuation() || "+<=>^`|~$".contains(token) { return format!(" '{}'",token); }
    format!(" U+{:04X}",token as u32)
}
pub fn unexpected_token_message(token:char,position:Option<usize>,text:&str)->String{
    match position {
        Some(position)=>format!("Unexpected token{} in JSON {}",shown_token(token),describe_position(text,position)),
        None=>format!("Unexpected token{} in JSON",shown_token(token)),
    }
}
pub fn scrub_mcp_load_error_prefix<'a>(message:&str,paths:&[&'a str])->String{
    for path in paths {
        let prefix=format!("{}: ",path);
        if message.starts_with(&prefix) { return prefix; }
    }
    String::new()
}
pub fn quotes_source(message:&str)->bool{ message.ends_with("is not valid JSON") }
#[cfg(test)]
mod mcp_json_error_extra_tests {
    use super::*;
    #[test]
    fn position_and_token_display_match_source() {
        assert_eq!(describe_position("ab\ncd",4),"at position 4 (line 2 column 2)");
        assert_eq!(shown_token('\'')," '\''");
        assert_eq!(shown_token('a'),"");
        assert!(quotes_source("x is not valid JSON"));
    }
}
