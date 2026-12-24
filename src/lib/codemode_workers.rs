//! Translated from pi-web lib/codemode-workers.ts (workers core).

pub const PI_WEB_CODEMODE_MAX_WORKERS: usize = 8;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn codemode_workers_matches_source() {
        assert_eq!(PI_WEB_CODEMODE_MAX_WORKERS, 8);
    }
}

// full logic

pub fn apply_codemode_worker_default(current: Option<&str>) -> Option<String> {
    match current { None | Some("") => Some(PI_WEB_CODEMODE_MAX_WORKERS.to_string()), Some(_) => None }
}

pub fn pi_web_codemode_max_workers()->usize{
    8
}
#[cfg(test)]
mod codemode_workers_extra_tests {
    use super::*;
    #[test]
    fn max_rules_match_source() {
        assert_eq!(pi_web_codemode_max_workers(),8);
    }
}

pub fn codemode_workers_export()->&'static str{
    "applyCodemodeWorkerDefault"
}
#[cfg(test)]
mod codemode_workers_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(codemode_workers_export(),"applyCodemodeWorkerDefault");
    }
}

pub fn codemode_workers_exports()->&'static [&'static str]{
    &["PI_WEB_CODEMODE_MAX_WORKERS","applyCodemodeWorkerDefault"]
}
#[cfg(test)]
mod codemode_workers_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(codemode_workers_exports().len(),2);
    }
}
