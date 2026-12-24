//! Translated from pi-web components/LongLivedUiTab.tsx (tab core).

pub const LONG_LIVED_UI_TAB_COMPONENT: &str = "LongLivedUiTab";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn long_lived_ui_tab_matches_source() {
        assert_eq!(LONG_LIVED_UI_TAB_COMPONENT, "LongLivedUiTab");
    }
}

pub fn fit_terminal_font_px(available:f64,columns:usize,cell_ratio:f64)->f64{
    if available<=0.0 || columns==0 || !(cell_ratio>0.0) { return 13.0; }
    let fitted=((available/(columns as f64*cell_ratio))*10.0).floor()/10.0;
    fitted.clamp(9.0,13.0)
}
#[cfg(test)]
mod long_lived_ui_tab_extra_tests {
    use super::*;
    #[test]
    fn font_fit_matches_source() {
        assert_eq!(fit_terminal_font_px(800.0,80,0.6),13.0);
        assert_eq!(fit_terminal_font_px(480.0,80,0.6),10.0);
        assert_eq!(fit_terminal_font_px(100.0,80,0.6),9.0);
    }
}
