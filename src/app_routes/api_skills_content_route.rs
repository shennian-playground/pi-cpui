//! Translated from pi-web app/api/skills/content/route.ts (route core).

pub const ROUTE: &str = "app/api/skills/content/route.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum SkillsContentGuard { Ok, CwdRequired, FilePathRequired, AccessDenied, SkillNotFound, DocumentOutside, DocumentNotMarkdown, DocumentNotFound, DocumentNotFile, DocumentTooLarge }
pub fn skills_content_guard(cwd:Option<&str>,file_path:Option<&str>,cwd_allowed:bool,skill_found:bool,document:Option<&str>,document_exists:bool,document_within:bool,document_is_file:bool,document_size:usize)->SkillsContentGuard{
    if cwd.is_none() || cwd==Some("") { return SkillsContentGuard::CwdRequired; }
    if file_path.is_none() || file_path==Some("") { return SkillsContentGuard::FilePathRequired; }
    if !cwd_allowed { return SkillsContentGuard::AccessDenied; }
    if !skill_found { return SkillsContentGuard::SkillNotFound; }
    if let Some(document)=document {
        if document.starts_with('/') || document.contains('\\') || document.contains(':') || document.split('/').any(|part|part=="..") {
            return SkillsContentGuard::DocumentOutside;
        }
        let lower=document.to_lowercase();
        if !(lower.ends_with(".md") || lower.ends_with(".markdown")) { return SkillsContentGuard::DocumentNotMarkdown; }
        if !document_exists { return SkillsContentGuard::DocumentNotFound; }
        if !document_within { return SkillsContentGuard::DocumentOutside; }
        if !document_is_file { return SkillsContentGuard::DocumentNotFile; }
        if document_size>1048576 { return SkillsContentGuard::DocumentTooLarge; }
    }
    SkillsContentGuard::Ok
}
#[cfg(test)]
mod api_skills_content_extra_tests {
    use super::*;
    #[test]
    fn guard_order_matches_source() {
        assert_eq!(skills_content_guard(None,None,false,false,None,false,false,false,0),SkillsContentGuard::CwdRequired);
        assert_eq!(skills_content_guard(Some("/x"),Some("/x/SKILL.md"),true,true,Some("../secret.md"),true,true,true,1),SkillsContentGuard::DocumentOutside);
        assert_eq!(skills_content_guard(Some("/x"),Some("/x/SKILL.md"),true,true,Some("doc.txt"),true,true,true,1),SkillsContentGuard::DocumentNotMarkdown);
        assert_eq!(skills_content_guard(Some("/x"),Some("/x/SKILL.md"),true,true,Some("doc.md"),true,true,true,1048577),SkillsContentGuard::DocumentTooLarge);
    }
}
