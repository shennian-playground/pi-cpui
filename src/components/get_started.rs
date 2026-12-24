//! Translated from pi-web components/GetStarted.tsx (started core).

pub const GET_STARTED_ICON_SIZE: f32 = 20.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn get_started_matches_source() {
        assert_eq!(GET_STARTED_ICON_SIZE, 20.0);
    }
}

pub fn get_started_numbered(model_step:&str)->bool{
    model_step!="hidden"
}
pub fn get_started_project_state(project_kind:&str)->&'static str{
    if project_kind=="done" {"done"} else {"active"}
}
pub fn get_started_model_state(model_step:&str)->&'static str{
    if model_step=="pending" {"pending"} else {"active"}
}
#[cfg(test)]
mod get_started_extra_tests {
    use super::*;
    #[test]
    fn step_rules_match_source() {
        assert!(!get_started_numbered("hidden"));
        assert!(get_started_numbered("pending"));
        assert_eq!(get_started_project_state("done"),"done");
        assert_eq!(get_started_model_state("pending"),"pending");
    }
}
