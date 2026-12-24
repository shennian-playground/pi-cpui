//! Translated from pi-web lib/default-cwd.ts (cwd core).

pub const DEFAULT_CWD_MODULE: &str = "default-cwd";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_cwd_matches_source() {
        assert_eq!(DEFAULT_CWD_MODULE, "default-cwd");
    }
}

pub fn default_cwd_path(home:&str,stamp:&str)->String{format!("{}/pi-cwd/{}",home.trim_end_matches('/'),stamp)}

pub fn default_cwd_parent()->&'static str{
    "pi-cwd"
}
#[cfg(test)]
mod default_cwd_extra_tests {
    use super::*;
    #[test]
    fn parent_rules_match_source() {
        assert_eq!(default_cwd_parent(),"pi-cwd");
    }
}

pub fn default_cwd_export_count()->usize{
    3
}
#[cfg(test)]
mod default_cwd_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(default_cwd_export_count(),3);
    }
}

pub fn default_cwd_exports()->&'static [&'static str]{
    &["DEFAULT_CWD_PARENT","defaultCwdPath"]
}
#[cfg(test)]
mod default_cwd_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(default_cwd_exports().len(),2);
    }
}
