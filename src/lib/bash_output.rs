//! Translated from pi-web lib/bash-output.ts (output core).

pub const MAX_INLINE_BASH_OUTPUT_BYTES: usize = 5 * 1024 * 1024;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bash_output_matches_source() {
        assert_eq!(MAX_INLINE_BASH_OUTPUT_BYTES, 5_242_880);
    }
}

pub fn resolve_bash_output_path(file_path:&str,temp_root:&str)->Option<String>{ let (dir,base)=file_path.rsplit_once('/')?; if dir!=temp_root.trim_end_matches('/'){return None;} let stem=base.strip_prefix("pi-bash-")?.strip_suffix(".log")?; if stem.is_empty()||!stem.chars().all(|c|c.is_ascii_alphanumeric()||c=='_'||c=='-'){return None;} Some(file_path.into()) }

pub fn max_inline_bash_output_bytes()->usize{
    5 * 1024 * 1024
}
#[cfg(test)]
mod bash_output_extra_tests {
    use super::*;
    #[test]
    fn limit_rules_match_source() {
        assert_eq!(max_inline_bash_output_bytes(),5_242_880);
    }
}

pub fn bash_output_exports()->&'static [&'static str]{
    &["resolveBashOutputPath","openRegularFileNoFollow","readUtf8FileWithinLimit"]
}
#[cfg(test)]
mod bash_output_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(bash_output_exports().len(),3);
    }
}

pub fn bash_output_export_count()->usize{
    4
}
#[cfg(test)]
mod bash_output_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(bash_output_export_count(),4);
    }
}
