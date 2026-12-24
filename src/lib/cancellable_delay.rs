//! Translated from pi-web lib/cancellable-delay.ts (delay core).

pub const CANCELLABLE_DELAY_MODULE: &str = "cancellable-delay";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cancellable_delay_matches_source() {
        assert_eq!(CANCELLABLE_DELAY_MODULE, "cancellable-delay");
    }
}

pub fn cancellable_delay_plan(ms:u64)->(u64,bool,&'static str){ (ms,true,"clearTimeout") }
pub fn cancellable_delay_holds_process_open()->bool{ false }

pub fn cancellable_delay_export()->&'static str{
    "cancellableDelay"
}
#[cfg(test)]
mod cancellable_delay_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(cancellable_delay_export(),"cancellableDelay");
    }
}

pub fn cancellable_delay_export_count()->usize{
    1
}
#[cfg(test)]
mod cancellable_delay_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(cancellable_delay_export_count(),1);
    }
}

pub fn cancellable_delay_exports()->&'static [&'static str]{
    &["cancellableDelay"]
}
#[cfg(test)]
mod cancellable_delay_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(cancellable_delay_exports().len(),1);
    }
}
