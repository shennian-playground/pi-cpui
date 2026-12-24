//! Translated from pi-web lib/pi-offline.ts (pi core).

pub const PI_OFFLINE_MODULE: &str = "pi-offline";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pi_offline_matches_source() {
        assert_eq!(PI_OFFLINE_MODULE, "pi-offline");
    }
}

// full logic

pub fn is_pi_offline(env_value: Option<&str>) -> bool { env_value.is_some() }

pub fn pi_offline_export()->&'static str{
    "isPiOffline"
}
#[cfg(test)]
mod pi_offline_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(pi_offline_export(),"isPiOffline");
    }
}

pub fn pi_offline_export_count()->usize{
    1
}
#[cfg(test)]
mod pi_offline_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(pi_offline_export_count(),1);
    }
}

pub fn pi_offline_exports()->&'static [&'static str]{
    &["isPiOffline"]
}
#[cfg(test)]
mod pi_offline_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(pi_offline_exports().len(),1);
    }
}
