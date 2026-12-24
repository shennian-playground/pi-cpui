//! Translated from pi-web hooks/usePrismLanguages.ts (language core).

pub const PRISM_LANGUAGE_HOOK: &str = "usePrismLanguage";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prism_languages_matches_source() {
        assert_eq!(PRISM_LANGUAGE_HOOK, "usePrismLanguage");
    }
}

pub fn prism_language_should_load(ready:bool,enabled:bool)->bool{ !ready && enabled }
#[derive(Debug,Default,Clone,PartialEq,Eq)]
pub struct PrismLanguageState { pub rerender_count: usize, pub active: bool }
impl PrismLanguageState {
    pub fn load_finished(&mut self){ if self.active { self.rerender_count+=1; } }
    pub fn dispose(&mut self){ self.active=false; }
}
#[cfg(test)]
mod use_prism_languages_extra_tests {
    use super::*;
    #[test]
    fn loads_only_when_not_ready_and_enabled() {
        assert!(prism_language_should_load(false,true));
        assert!(!prism_language_should_load(true,true));
        assert!(!prism_language_should_load(false,false));
    }
}
