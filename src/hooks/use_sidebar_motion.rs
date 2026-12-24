//! Translated from pi-web hooks/useSidebarMotion.ts (timing core).

pub const SIDEBAR_MOTION_MS: u64 = 180;
pub const SIDEBAR_MOTION_GRACE_MS: u64 = 120;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarMotionPhase {
    In,
    Out,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sidebar_motion_matches_source() {
        assert_eq!(SIDEBAR_MOTION_MS, 180);
    }
}

pub const REDUCED_MOTION_QUERY: &str = "(prefers-reduced-motion: reduce)";
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct FilesFoldState {
    pub body_hidden: bool,
    pub body_inert: bool,
    pub moving: bool,
    pub open: bool,
}
pub fn files_fold_state(collapsed:bool,phase:Option<SidebarMotionPhase>)->FilesFoldState{
    let folding=collapsed && phase==Some(SidebarMotionPhase::Out);
    let unfolding=!collapsed && phase==Some(SidebarMotionPhase::In);
    FilesFoldState{
        body_hidden:collapsed && !folding,
        body_inert:folding,
        moving:folding||unfolding,
        open:!collapsed && !unfolding,
    }
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct ArchiveViewState {
    pub main_hidden: bool,
    pub main_inert: bool,
    pub archive_mounted: bool,
    pub archive_inert: bool,
    pub archive_class: Option<&'static str>,
}
pub fn archive_view_state(open:bool,phase:Option<SidebarMotionPhase>)->ArchiveViewState{
    let entering=open && phase==Some(SidebarMotionPhase::In);
    let leaving=!open && phase==Some(SidebarMotionPhase::Out);
    ArchiveViewState{
        main_hidden:open && !entering,
        main_inert:entering,
        archive_mounted:open||leaving,
        archive_inert:leaving,
        archive_class:if entering {Some("is-entering")} else if leaving {Some("is-leaving")} else {None},
    }
}
pub fn sidebar_motion_timeout_ms()->u64{ SIDEBAR_MOTION_MS+SIDEBAR_MOTION_GRACE_MS }
#[cfg(test)]
mod use_sidebar_motion_extra_tests {
    use super::*;
    #[test]
    fn fold_and_archive_states_match_source() {
        assert!(files_fold_state(true,Some(SidebarMotionPhase::Out)).body_inert);
        assert!(!files_fold_state(true,Some(SidebarMotionPhase::Out)).body_hidden);
        assert!(files_fold_state(true,None).body_hidden);
        assert_eq!(archive_view_state(true,Some(SidebarMotionPhase::In)).archive_class,Some("is-entering"));
        assert!(archive_view_state(false,Some(SidebarMotionPhase::Out)).archive_mounted);
        assert_eq!(sidebar_motion_timeout_ms(),300);
    }
}
