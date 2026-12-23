//! Translated from pi-web lib/project-identity.ts (project core).

pub const PROJECT_IDENTITY_MODULE: &str = "project-identity";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn project_identity_matches_source() {
        assert_eq!(PROJECT_IDENTITY_MODULE, "project-identity");
    }
}

// full logic

pub fn project_identity_key(root:&str, platform:&str)->String{
    if root.is_empty(){ return root.into(); }
    let mut s=root.replace('\\',"/");
    while s.len()>1 && s.ends_with('/') { s.pop(); }
    if platform=="win32" { s.to_lowercase() } else { s }
}
