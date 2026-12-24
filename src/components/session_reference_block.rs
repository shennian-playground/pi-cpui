//! Translated from pi-web components/SessionReferenceBlock.tsx (block core).

pub const SESSION_REFERENCE_BLOCK_COMPONENT: &str = "SessionReferenceBlock";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_reference_block_matches_source() {
        assert_eq!(SESSION_REFERENCE_BLOCK_COMPONENT, "SessionReferenceBlock");
    }
}

pub fn session_reference_title(title:&str,id:&str)->String{
    let trimmed=title.trim();
    if !trimmed.is_empty() { trimmed.to_string() }
    else { id.chars().take(8).collect() }
}
pub fn session_reference_project(cwd:Option<&str>)->String{
    match cwd {
        Some(cwd) if !cwd.is_empty()=>cwd.rsplit(['\\','/']).next().unwrap_or("").to_string(),
        _=>"".to_string(),
    }
}
pub fn session_reference_tooltip(project:&str,updated:&str,path:Option<&str>,id:&str)->String{
    let joined=[project,updated].iter().filter(|part|!part.is_empty()).cloned().collect::<Vec<_>>().join(" · ");
    if !joined.is_empty() { joined }
    else if let Some(path)=path.filter(|path|!path.is_empty()) { path.to_string() }
    else { id.to_string() }
}
pub const SESSION_REFERENCE_LABEL_KEY: &str = "chat.referencedSession";
pub const SESSION_REFERENCE_COUNT_KEY: &str = "chat.referencedMessages";
pub const SESSION_REFERENCE_OMITTED_KEY: &str = "chat.referencedOmitted";
#[cfg(test)]
mod session_reference_block_extra_tests {
    use super::*;
    #[test]
    fn title_and_tooltip_fallbacks() {
        assert_eq!(session_reference_title("  ","123456789"),"12345678");
        assert_eq!(session_reference_project(Some("/home/user/project")),"project");
        assert_eq!(session_reference_tooltip("proj","2h",None,"id"),"proj · 2h");
        assert_eq!(session_reference_tooltip("","",Some("/p"),"id"),"/p");
    }
}
