//! Translated from pi-web components/PlantUmlBlock.tsx (block core).

pub const PLANT_UML_BLOCK_COMPONENT: &str = "PlantUmlBlock";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plant_uml_block_matches_source() {
        assert_eq!(PLANT_UML_BLOCK_COMPONENT, "PlantUmlBlock");
    }
}

pub fn plantuml_preview_visible(code:&str,shown_code:Option<&str>,is_streaming:bool)->bool{
    !code.trim().is_empty() && shown_code==Some(code) && !is_streaming
}
#[cfg(test)]
mod plant_uml_block_extra_tests {
    use super::*;
    #[test]
    fn preview_rules_match_source() {
        assert!(plantuml_preview_visible("@startuml",Some("@startuml"),false));
        assert!(!plantuml_preview_visible("@startuml",Some("other"),false));
        assert!(!plantuml_preview_visible("  ",Some("  "),false));
        assert!(!plantuml_preview_visible("@startuml",Some("@startuml"),true));
    }
}
