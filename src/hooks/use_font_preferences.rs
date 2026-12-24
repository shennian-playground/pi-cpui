//! Translated from pi-web hooks/useFontPreferences.ts (storage core).

pub const FONT_PREFERENCES_HOOK: &str = "useFontPreferences";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn font_preferences_hook_matches_source() {
        assert_eq!(FONT_PREFERENCES_HOOK, "useFontPreferences");
    }
}

pub const FONT_KINDS: [&str;2] = ["ui","mono"];
pub const FONT_WEIGHT_DEFAULT: u32 = 400;
pub fn font_css_property(kind:&str)->String{ format!("--font-{}",kind) }
pub fn font_weight_css_property(kind:&str)->String{ format!("--font-{}-weight",kind) }
pub fn font_weight_property_value(weight:u32)->Option<String>{
    if weight==FONT_WEIGHT_DEFAULT { None } else { Some(weight.to_string()) }
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct FontPreferencesState {
    pub ui: String,
    pub ui_weight: u32,
    pub mono: String,
    pub mono_weight: u32,
}
impl Default for FontPreferencesState {
    fn default()->Self{ Self{ui:String::new(),ui_weight:FONT_WEIGHT_DEFAULT,mono:String::new(),mono_weight:FONT_WEIGHT_DEFAULT} }
}
impl FontPreferencesState {
    pub fn reset(&mut self,kind:&str){
        match kind {
            "ui"=>{ self.ui.clear(); self.ui_weight=FONT_WEIGHT_DEFAULT; }
            "mono"=>{ self.mono.clear(); self.mono_weight=FONT_WEIGHT_DEFAULT; }
            _=>{}
        }
    }
    pub fn changed_keys(&self,next:&FontPreferencesState)->Vec<&'static str>{
        let mut keys=Vec::new();
        if self.ui!=next.ui { keys.push("ui"); }
        if self.ui_weight!=next.ui_weight { keys.push("uiWeight"); }
        if self.mono!=next.mono { keys.push("mono"); }
        if self.mono_weight!=next.mono_weight { keys.push("monoWeight"); }
        keys
    }
}
pub fn font_storage_event_relevant(key:Option<&str>,storage_keys:&[&str])->bool{
    match key {
        None=>true,
        Some(key)=>storage_keys.contains(&key),
    }
}
#[cfg(test)]
mod use_font_preferences_extra_tests {
    use super::*;
    #[test]
    fn reset_and_changed_keys() {
        let mut state=FontPreferencesState{ui:"Inter".into(),ui_weight:500,mono:"Mono".into(),mono_weight:600};
        let before=state.clone();
        state.reset("ui");
        assert_eq!(before.changed_keys(&state),vec!["ui","uiWeight"]);
        assert_eq!(state.mono,"Mono");
        assert_eq!(font_weight_property_value(400),None);
        assert_eq!(font_weight_property_value(500),Some("500".into()));
    }
}
