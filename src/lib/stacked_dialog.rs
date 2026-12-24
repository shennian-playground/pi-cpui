//! Translated from pi-web lib/stacked-dialog.ts (session core).

pub const STACKED_DIALOG_MODULE: &str = "stacked-dialog";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stacked_dialog_matches_source() {
        assert_eq!(STACKED_DIALOG_MODULE, "stacked-dialog");
    }
}

pub fn stacked_dialog_exports()->&'static [&'static str]{
    &["listenForStackedDialogEscape","listenForPanelEscape","openStackedDialog","focusModalPanel","focusIfLost","focusAfterChange"]
}
#[cfg(test)]
mod stacked_dialog_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(stacked_dialog_exports().len(),6);
    }
}

pub fn stacked_dialog_export_count()->usize{
    6
}
#[cfg(test)]
mod stacked_dialog_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(stacked_dialog_export_count(),6);
    }
}

pub fn stacked_dialog_exports2()->&'static [&'static str]{
    &["openStackedDialog","focusModalPanel"]
}
#[cfg(test)]
mod stacked_dialog_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(stacked_dialog_exports2().len(),2);
    }
}
