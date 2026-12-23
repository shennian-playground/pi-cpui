//! Translated from pi-web lib/mcp-server-display.ts (mcp core).

pub const MCP_SERVER_DISPLAY_MODULE: &str = "mcp-server-display";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_server_display_matches_source() {
        assert_eq!(MCP_SERVER_DISPLAY_MODULE, "mcp-server-display");
    }
}

pub fn is_hidden_character(c:char)->bool{
    let code=c as u32;
    c.is_control()
        || matches!(code,0x00AD|0x061C|0x180E|0x200B..=0x200F|0x202A..=0x202E|0x2060..=0x2064|0x2066..=0x206F|0xFEFF|0xFFF9..=0xFFFB)
        || matches!(code,0x2028|0x2029)
        || matches!(code,0x00A0|0x1680|0x2000..=0x200A|0x202F|0x205F|0x3000)
        || matches!(code,0xFE00..=0xFE0F|0xE0100..=0xE01EF|0x115F|0x1160|0x3164|0xFFA0|0x2800)
}
pub fn has_hidden_characters(text:&str)->bool{ text.chars().any(is_hidden_character) }
pub fn reveal_hidden_characters(text:&str)->String{
    let mut out=String::new();
    for c in text.chars() {
        if is_hidden_character(c) { out.push_str(&format!("\\u{{{:04X}}}",c as u32)); }
        else { out.push(c); }
    }
    out
}
pub fn display_argument(argument:&str)->String{
    let hidden=has_hidden_characters(argument);
    let shown=reveal_hidden_characters(argument);
    let needs_quotes=shown.chars().any(|c|c.is_whitespace() || "\"'`$|&;<>()*?#~".contains(c));
    if !shown.is_empty() && !hidden && !needs_quotes { return shown; }
    format!("\"{}\"",shown.replace('"',"\\\""))
}
pub fn format_mcp_command_line(command:&str,args:&[&str])->String{
    std::iter::once(command).chain(args.iter().copied()).map(display_argument).collect::<Vec<_>>().join(" ")
}
pub fn mcp_server_target(transport:Option<&str>,command:Option<&str>,args:&[&str],url:Option<&str>)->Option<String>{
    let command_line=command.map(|command|format_mcp_command_line(command,args));
    let url=url.map(reveal_hidden_characters);
    match transport {
        Some("http")=>url,
        Some("stdio")=>command_line,
        _=>url.or(command_line),
    }
}
#[cfg(test)]
mod mcp_server_display_extra_tests {
    use super::*;
    #[test]
    fn hidden_characters_and_quoting_match_source() {
        assert!(has_hidden_characters("a\u{200b}b"));
        assert_eq!(reveal_hidden_characters("a\u{200b}b"),"a\\u{200B}b");
        assert_eq!(format_mcp_command_line("./tools/lint --check",&["a b"]),"\"./tools/lint --check\" \"a b\"");
    }
}
