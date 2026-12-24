//! Translated from pi-web components/CustomUiKeyInput.tsx (input core).

pub const CUSTOM_UI_KEY_INPUT_COMPONENT: &str = "CustomUiKeyInput";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn custom_ui_key_input_matches_source() {
        assert_eq!(CUSTOM_UI_KEY_INPUT_COMPONENT, "CustomUiKeyInput");
    }
}

pub fn custom_ui_keydown_ignored(composing:bool,native_composing:bool,key_code:u32)->bool{
    composing || native_composing || key_code==229
}
pub fn custom_ui_input_ignored(composing:bool,native_composing:bool)->bool{
    composing || native_composing
}
pub const CUSTOM_UI_INPUT_LABEL_KEY: &str = "chat.extensionInput";
pub const CUSTOM_UI_HIDDEN_SIZE: f32 = 1.0;
pub const CUSTOM_UI_HIDDEN_OPACITY: f32 = 0.0;
#[cfg(test)]
mod custom_ui_key_input_extra_tests {
    use super::*;
    #[test]
    fn ime_guards_match_source() {
        assert!(custom_ui_keydown_ignored(false,false,229));
        assert!(custom_ui_keydown_ignored(true,false,65));
        assert!(!custom_ui_keydown_ignored(false,false,65));
        assert!(custom_ui_input_ignored(false,true));
    }
}
