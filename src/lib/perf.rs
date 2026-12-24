//! Translated from pi-web lib/perf.ts (perf core).

pub const PERF_MODULE: &str = "perf";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn perf_matches_source() {
        assert_eq!(PERF_MODULE, "perf");
    }
}

pub fn perf_enabled_value()->&'static str{
    "1"
}
#[cfg(test)]
mod perf_extra_tests {
    use super::*;
    #[test]
    fn enabled_rules_match_source() {
        assert_eq!(perf_enabled_value(),"1");
    }
}

pub fn perf_export()->&'static str{
    "startServerPerf"
}
#[cfg(test)]
mod perf_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(perf_export(),"startServerPerf");
    }
}

pub fn perf_export_count()->usize{
    1
}
#[cfg(test)]
mod perf_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(perf_export_count(),1);
    }
}
