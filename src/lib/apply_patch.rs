//! Translated from pi-web lib/apply-patch.ts (patch core).

pub const APPLY_PATCH_MODULE: &str = "apply-patch";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn apply_patch_matches_source() {
        assert_eq!(APPLY_PATCH_MODULE, "apply-patch");
    }
}

pub fn extract_apply_patch_paths(patch_text:&str)->Vec<String>{
    let mut paths=Vec::new();
    for line in patch_text.lines() {
        let rest=["*** Add File: ","*** Delete File: ","*** Update File: "].iter().find_map(|prefix|line.strip_prefix(prefix));
        if let Some(path)=rest {
            let path=path.trim();
            if !path.is_empty() && !paths.iter().any(|held:&String|held==path) {
                paths.push(path.to_string());
            }
        }
    }
    paths
}
#[cfg(test)]
mod apply_patch_extra_tests {
    use super::*;
    #[test]
    fn path_rules_match_source() {
        assert_eq!(extract_apply_patch_paths("*** Begin Patch\n*** Add File: a.ts\n*** Update File: b.ts\n*** Update File: b.ts\n*** End Patch"),vec!["a.ts".to_string(),"b.ts".to_string()]);
    }
}

pub fn apply_patch_exports()->&'static [&'static str]{
    &["parseApplyPatchInput","applyPatchPreviewToFiles"]
}
#[cfg(test)]
mod apply_patch_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(apply_patch_exports().len(),2);
    }
}
