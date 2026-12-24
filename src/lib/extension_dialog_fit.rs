//! Translated from pi-web `lib/extension-dialog-fit.ts`: how wide an extension dialog
//! has to be so none of its code blocks or tables scrolls sideways.
//!
//! The measurement itself (`scrollWidth - clientWidth` of each block) is the DOM's job;
//! this file keeps the arithmetic that turns those overflows into a dialog width.

pub const MODULE: &str = "lib/extension-dialog-fit.ts";

/// Width of an extension dialog before its content asks for more (#947).
pub const EXTENSION_DIALOG_BASE_WIDTH: f64 = 560.0;

/// A block scrolling by a pixel or less is sub-pixel rounding, not content cut off.
pub const OVERFLOW_TOLERANCE_PX: f64 = 1.0;

/// Round up so a late reflow does not creep the dialog wider a few pixels at a time.
pub const WIDTH_STEP_PX: f64 = 40.0;

/// Width (px) an extension dialog needs so that none of its code blocks or tables
/// scrolls sideways, or `None` when none does.
///
/// `overflows` is each block's `scrollWidth - clientWidth`. A block fills the dialog's
/// inner width, so the dialog has to grow by exactly the widest overflow. Prose wraps
/// and never shows up here, which keeps ordinary dialogs at their default width. The
/// result may exceed what the screen can show; the dialog is capped to its container.
pub fn fit_extension_dialog_width(dialog_width: f64, overflows: &[f64]) -> Option<f64> {
    let mut widest = 0.0_f64;
    for overflow in overflows {
        if *overflow > OVERFLOW_TOLERANCE_PX && *overflow > widest {
            widest = *overflow;
        }
    }
    if widest == 0.0 {
        return None;
    }
    Some(((dialog_width + widest) / WIDTH_STEP_PX).ceil() * WIDTH_STEP_PX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_base_width_and_steps_match_the_source() {
        assert_eq!(EXTENSION_DIALOG_BASE_WIDTH, 560.0);
        assert_eq!(OVERFLOW_TOLERANCE_PX, 1.0);
        assert_eq!(WIDTH_STEP_PX, 40.0);
    }

    #[test]
    fn prose_that_wraps_asks_for_no_width() {
        assert_eq!(fit_extension_dialog_width(560.0, &[]), None);
        assert_eq!(fit_extension_dialog_width(560.0, &[0.0, 1.0, 1.0]), None);
        assert_eq!(fit_extension_dialog_width(560.0, &[0.5]), None);
    }

    #[test]
    fn the_widest_overflow_is_rounded_up_to_the_next_step() {
        assert_eq!(fit_extension_dialog_width(560.0, &[2.0]), Some(600.0));
        assert_eq!(fit_extension_dialog_width(560.0, &[41.0]), Some(640.0));
        assert_eq!(fit_extension_dialog_width(560.0, &[1.5, 37.0, 4.0]), Some(600.0));
        assert_eq!(fit_extension_dialog_width(560.0, &[40.0]), Some(600.0));
        assert_eq!(fit_extension_dialog_width(560.0, &[39.0]), Some(600.0));
    }

    #[test]
    fn a_dialog_already_wider_keeps_its_step() {
        assert_eq!(fit_extension_dialog_width(600.0, &[30.0]), Some(640.0));
        assert_eq!(fit_extension_dialog_width(300.0, &[5.0]), Some(320.0));
    }

    #[test]
    fn a_negative_overflow_is_no_overflow() {
        assert_eq!(fit_extension_dialog_width(560.0, &[-20.0]), None);
        assert_eq!(fit_extension_dialog_width(560.0, &[-20.0, 21.0]), Some(600.0));
    }
}
