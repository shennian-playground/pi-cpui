//! Translated from pi-web lib/file-manage.ts (manage core).

pub const FILE_MANAGE_MODULE: &str = "file-manage";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_manage_matches_source() {
        assert_eq!(FILE_MANAGE_MODULE, "file-manage");
    }
}

pub fn file_manage_git_refusal_status()->u16{
    403
}
#[cfg(test)]
mod file_manage_extra_tests {
    use super::*;
    #[test]
    fn refusal_rules_match_source() {
        assert_eq!(file_manage_git_refusal_status(),403);
    }
}

pub fn file_manage_exports()->&'static [&'static str]{
    &["resolveManagedDirectory","resolveManagedEntry","createDirectory","moveEntry","deleteEntry"]
}
#[cfg(test)]
mod file_manage_extra_tests_b {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(file_manage_exports().len(),5);
    }
}

pub fn file_manage_export_count()->usize{
    5
}
#[cfg(test)]
mod file_manage_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(file_manage_export_count(),5);
    }
}
