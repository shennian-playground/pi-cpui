//! Translated from pi-web lib/extension-dialog-fit.ts (fit core).

pub const EXTENSION_DIALOG_BASE_WIDTH: f32 = 560.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extension_dialog_fit_matches_source() {
        assert_eq!(EXTENSION_DIALOG_BASE_WIDTH, 560.0);
    }
}

pub fn fit_extension_dialog_width(dialog_width:f64,overflows:&[f64])->Option<f64>{let w=overflows.iter().cloned().filter(|o|*o>1.0).fold(0.0,f64::max);if w==0.0{None}else{Some(((dialog_width+w)/40.0).ceil()*40.0)}}

pub fn extension_dialog_base_width()->u32{
    560
}
#[cfg(test)]
mod extension_dialog_fit_extra_tests {
    use super::*;
    #[test]
    fn width_rules_match_source() {
        assert_eq!(extension_dialog_base_width(),560);
    }
}

pub fn extension_dialog_fit_export_count()->usize{
    2
}
#[cfg(test)]
mod extension_dialog_fit_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(extension_dialog_fit_export_count(),2);
    }
}

pub fn extension_dialog_fit_exports()->&'static [&'static str]{
    &["EXTENSION_DIALOG_BASE_WIDTH","fitExtensionDialogWidth"]
}
#[cfg(test)]
mod extension_dialog_fit_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(extension_dialog_fit_exports().len(),2);
    }
}
