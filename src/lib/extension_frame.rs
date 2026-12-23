//! Translated from pi-web lib/extension-frame.ts (frame core).

pub const MAX_EXTENSION_FRAME_COLUMNS: usize = 400;
pub const FOOTER_DATA_MODULE: &str = "dist/core/footer-data-provider.js";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extension_frame_matches_source() {
        assert_eq!(MAX_EXTENSION_FRAME_COLUMNS, 400);
    }
}

pub fn same_lines(a:Option<&[String]>,b:Option<&[String]>)->bool{
    match (a,b) {
        (None,None)=>true,
        (Some(a),Some(b))=>a.len()==b.len() && a.iter().zip(b.iter()).all(|(x,y)|x==y),
        _=>false,
    }
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct ExtensionFrameSlotState {
    pub active: bool,
    pub generation: u64,
    pub columns: usize,
}
impl Default for ExtensionFrameSlotState {
    fn default()->Self{ Self{active:false,generation:0,columns:92} }
}
impl ExtensionFrameSlotState {
    pub fn set_component(&mut self,present:bool){
        self.active=present;
        self.generation+=1;
    }
}
#[cfg(test)]
mod extension_frame_extra_tests {
    use super::*;
    #[test]
    fn frame_slot_defaults_match_source() {
        let mut slot=ExtensionFrameSlotState::default();
        assert_eq!(slot.columns,92);
        slot.set_component(true);
        assert!(slot.active && slot.generation==1);
        assert!(same_lines(None,None));
    }
}
