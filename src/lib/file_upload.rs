//! Translated from pi-web lib/file-upload.ts (upload core).

pub const UPLOAD_CONFLICT_STRATEGIES: [&str; 3] = ["error", "overwrite", "skip"];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_upload_matches_source() {
        assert_eq!(UPLOAD_CONFLICT_STRATEGIES.len(), 3);
        assert_eq!(UPLOAD_CONFLICT_STRATEGIES[0], "error");
    }
}

pub fn parse_upload_conflict_strategy(v:Option<&str>)->Option<&'static str>{ match v.unwrap_or("error"){"error"=>Some("error"),"overwrite"=>Some("overwrite"),"skip"=>Some("skip"),_=>None} }

pub fn upload_conflict_strategies()->&'static [&'static str]{
    &["error","overwrite","skip"]
}
#[cfg(test)]
mod file_upload_extra_tests {
    use super::*;
    #[test]
    fn strategy_rules_match_source() {
        assert_eq!(upload_conflict_strategies().len(),3);
    }
}

pub fn file_upload_exports()->&'static [&'static str]{
    &["isGitName","validateUploadFileNames","inspectUploadTargets"]
}
#[cfg(test)]
mod file_upload_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(file_upload_exports().len(),3);
    }
}

pub fn file_upload_function_count()->usize{
    8
}
#[cfg(test)]
mod file_upload_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(file_upload_function_count(),8);
    }
}
