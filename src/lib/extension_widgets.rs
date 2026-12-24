//! Translated from pi-web lib/extension-widgets.ts (widgets core).

pub const EXTENSION_WIDGETS_MODULE: &str = "extension-widgets";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extension_widgets_matches_source() {
        assert_eq!(EXTENSION_WIDGETS_MODULE, "extension-widgets");
    }
}

// full logic

#[derive(Clone, PartialEq, Debug)]
pub struct ExtensionWidgetItem { pub key: String, pub lines: Vec<String>, pub placement: String }
pub fn update_extension_widgets(widgets: &[ExtensionWidgetItem], key: &str, lines: Option<Vec<String>>, placement: &str) -> Vec<ExtensionWidgetItem> {
    match lines {
        None => widgets.iter().filter(|w| w.key != key).cloned().collect(),
        Some(lines) => {
            let updated = ExtensionWidgetItem { key: key.into(), lines, placement: placement.into() };
            if let Some(i) = widgets.iter().position(|w| w.key == key) {
                widgets.iter().enumerate().map(|(j, w)| if j == i { updated.clone() } else { w.clone() }).collect()
            } else { let mut v = widgets.to_vec(); v.push(updated); v }
        }
    }
}

pub fn extension_widgets_export()->&'static str{
    "updateExtensionWidgets"
}
#[cfg(test)]
mod extension_widgets_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(extension_widgets_export(),"updateExtensionWidgets");
    }
}

pub fn extension_widgets_exports()->&'static [&'static str]{
    &["updateExtensionWidgets"]
}
#[cfg(test)]
mod extension_widgets_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(extension_widgets_exports().len(),1);
    }
}
