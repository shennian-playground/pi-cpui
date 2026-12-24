//! Translated from pi-web components/FontSettings.tsx (settings core).

pub const FONT_SETTINGS_ICON_SIZE: f32 = 14.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn font_settings_matches_source() {
        assert_eq!(FONT_SETTINGS_ICON_SIZE, 14.0);
    }
}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct FontField {
    pub kind: &'static str,
    pub label: &'static str,
    pub placeholder: &'static str,
    pub reset: &'static str,
    pub weight_label: &'static str,
}
pub const FONT_FIELDS: [FontField;2] = [
    FontField{kind:"ui",label:"settings.uiFontFamily",placeholder:"settings.uiFontPlaceholder",reset:"settings.resetUiFont",weight_label:"settings.uiFontWeight"},
    FontField{kind:"mono",label:"settings.monoFontFamily",placeholder:"settings.monoFontPlaceholder",reset:"settings.resetMonoFont",weight_label:"settings.monoFontWeight"},
];
pub fn font_reset_disabled(family:&str,weight:u16,default_weight:u16)->bool{
    family.is_empty() && weight==default_weight
}
pub const FONT_WEIGHT_SLIDER_STEP: u16 = 100;
pub const FONT_SETTINGS_RESET_ICON_PATH: &str = "M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8M3 3v5h5";
#[cfg(test)]
mod font_settings_extra_tests {
    use super::*;
    #[test]
    fn fields_and_reset_rule() {
        assert_eq!(FONT_FIELDS[1].kind,"mono");
        assert!(font_reset_disabled("",400,400));
        assert!(!font_reset_disabled("Inter",400,400));
        assert!(!font_reset_disabled("",500,400));
    }
}
