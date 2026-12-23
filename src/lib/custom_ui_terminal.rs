//! Translated from pi-web lib/custom-ui-terminal.ts (terminal core).

pub const DEFAULT_CUSTOM_UI_COLUMNS: usize = 92;
pub const DEFAULT_CUSTOM_UI_ROWS: usize = 40;
pub const MIN_CUSTOM_UI_COLUMNS: usize = 20;
pub const MAX_CUSTOM_UI_COLUMNS: usize = 140;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn custom_ui_terminal_matches_source() {
        assert_eq!(DEFAULT_CUSTOM_UI_COLUMNS, 92);
        assert_eq!(MAX_CUSTOM_UI_COLUMNS, 140);
    }
}

pub const NO_TERMINAL_HANDOVER: &str = "Pi Web draws this extension's UI in the browser and has no terminal to hand over (tui.stop/tui.start)";
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct HeadlessCustomUiTui {
    pub columns: usize,
    pub rows: usize,
    pub kitty_protocol_active: bool,
    show_hardware_cursor: bool,
}
impl HeadlessCustomUiTui {
    pub fn write(&self,_data:&str) {}
    pub fn request_render(&self,force:bool)->bool{ force }
    pub fn get_show_hardware_cursor(&self)->bool{ self.show_hardware_cursor }
    pub fn set_show_hardware_cursor(&mut self,enabled:bool){ self.show_hardware_cursor=enabled; }
    pub fn stop(&self)->Result<(),&'static str>{ Err(NO_TERMINAL_HANDOVER) }
    pub fn start(&self)->Result<(),&'static str>{ Err(NO_TERMINAL_HANDOVER) }
}
pub fn create_headless_custom_ui_tui(columns:Option<usize>,rows:Option<usize>)->HeadlessCustomUiTui{
    HeadlessCustomUiTui{columns:columns.unwrap_or(DEFAULT_CUSTOM_UI_COLUMNS),rows:rows.unwrap_or(DEFAULT_CUSTOM_UI_ROWS),kitty_protocol_active:false,show_hardware_cursor:false}
}
#[cfg(test)]
mod custom_ui_terminal_extra_tests {
    use super::*;
    #[test]
    fn headless_tui_defaults_match_source() {
        let mut tui=create_headless_custom_ui_tui(None,None);
        assert_eq!((tui.columns,tui.rows,tui.kitty_protocol_active),(92,40,false));
        tui.set_show_hardware_cursor(true);
        assert!(tui.get_show_hardware_cursor());
        assert_eq!(tui.stop(),Err(NO_TERMINAL_HANDOVER));
    }
}
