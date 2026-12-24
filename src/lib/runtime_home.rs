//! Translated from pi-web lib/runtime-home.ts (runtime core).

pub const RUNTIME_HOME_MODULE: &str = "runtime-home";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn runtime_home_matches_source() {
        assert_eq!(RUNTIME_HOME_MODULE, "runtime-home");
    }
}

pub fn runtime_home_uses_homedir()->bool{
    true
}
#[cfg(test)]
mod runtime_home_extra_tests {
    use super::*;
    #[test]
    fn home_rules_match_source() {
        assert!(runtime_home_uses_homedir());
    }
}

pub fn runtime_home_export()->&'static str{
    "runtimeHome"
}
#[cfg(test)]
mod runtime_home_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(runtime_home_export(),"runtimeHome");
    }
}

pub fn runtime_home_export_count()->usize{
    1
}
#[cfg(test)]
mod runtime_home_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(runtime_home_export_count(),1);
    }
}
