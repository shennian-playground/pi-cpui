//! Translated from pi-web components/ImagePreview.tsx.
//!
//! A chat image that opens in a modal dialog: the trigger button shows the
//! thumbnail, the dialog shows the image full size and restores focus to the
//! trigger when it closes.
//!
//! TODO(untranslated): ImagePreview the React `<dialog>`/`<button>`/`<img>`
//! tree, `useRef` handles, `useEffect` and `showModal()`/`focus({preventScroll})`
//! — DOM and focus management have no Rust equivalent. The open/close state
//! machine, the trigger label and the event decisions are translated.

use crate::lib::lib_i18n_format::interpolate_message;
use crate::lib::lib_i18n_messages_en::message;

pub const PREVIEW_IMAGE_KEY: &str = "chat.previewImage";
pub const CLOSE_KEY: &str = "chat.close";
/// `className="image-preview-dialog"`.
pub const PREVIEW_DIALOG_CLASS: &str = "image-preview-dialog";
/// `className="image-preview-image motion-open-dialog"`.
pub const PREVIEW_IMAGE_CLASS: &str = "image-preview-image motion-open-dialog";
/// `className="image-preview-close"`.
pub const PREVIEW_CLOSE_CLASS: &str = "image-preview-close";
/// `id="settings-proxy-error"`-style ids are not used here; the close icon is
/// `16x16` on a 24 grid with `strokeWidth="2"`.
pub const PREVIEW_CLOSE_ICON_SIZE: f32 = 16.0;
pub const PREVIEW_CLOSE_ICON_VIEWBOX: f32 = 24.0;
pub const PREVIEW_CLOSE_ICON_STROKE: f32 = 2.0;
pub const PREVIEW_CLOSE_ICON_PATH: &str = "M6 6l12 12M18 6 6 18";
/// The trigger's own inline style before the caller's `style` overrides it.
pub const TRIGGER_STYLE_DISPLAY: &str = "block";
pub const TRIGGER_CURSOR: &str = "zoom-in";

/// The dialog's open state (`useState(false)`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImagePreviewState {
    Closed,
    Open,
}

impl ImagePreviewState {
    pub fn is_open(self) -> bool {
        self == ImagePreviewState::Open
    }
}

/// `triggerLabel = alt.trim() ? `${previewLabel}: ${alt}` : previewLabel` —
/// the alt text is used as written, only tested trimmed.
pub fn preview_trigger_label(alt: &str) -> String {
    let preview_label = message(PREVIEW_IMAGE_KEY).unwrap_or(PREVIEW_IMAGE_KEY);
    if alt.trim().is_empty() {
        preview_label.to_string()
    } else {
        format!("{}: {}", preview_label, alt)
    }
}

/// One step of the open/close effect, in source order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreviewEffectAction {
    /// `document.body.style.overflow = "hidden"`.
    LockBodyScroll,
    /// `dialog.showModal()`.
    ShowModal,
    /// `closeButtonRef.current?.focus({ preventScroll: true })`.
    FocusCloseButton,
    /// `document.body.style.overflow = previousOverflow`.
    RestoreBodyScroll,
    /// `if (dialog.open) dialog.close()`.
    CloseDialog,
    /// `if (trigger?.isConnected) trigger.focus({ preventScroll: true })`.
    FocusTrigger,
}

/// The effect that runs for a state: nothing while closed.
pub fn preview_effect_actions(state: ImagePreviewState) -> Vec<PreviewEffectAction> {
    match state {
        ImagePreviewState::Closed => Vec::new(),
        ImagePreviewState::Open => vec![
            PreviewEffectAction::LockBodyScroll,
            PreviewEffectAction::ShowModal,
            PreviewEffectAction::FocusCloseButton,
        ],
    }
}

/// The cleanup of that effect, run when `open` goes back to false or the
/// component unmounts.
pub fn preview_cleanup_actions() -> Vec<PreviewEffectAction> {
    vec![
        PreviewEffectAction::RestoreBodyScroll,
        PreviewEffectAction::CloseDialog,
        PreviewEffectAction::FocusTrigger,
    ]
}

/// `closePreview()`: close the dialog if it is open, then clear the state.
pub fn close_preview() -> ImagePreviewState {
    ImagePreviewState::Closed
}

/// The trigger's `onClick`: `setOpen(true)`.
pub fn open_preview() -> ImagePreviewState {
    ImagePreviewState::Open
}

/// `onKeyDown`: only Escape closes (after preventDefault/stopPropagation).
pub fn preview_key_closes(key: &str) -> bool {
    key == "Escape"
}

/// `onClick`: a click on the dialog itself (not on the image or the button)
/// closes; `event.target === event.currentTarget`.
pub fn preview_click_closes(target_is_current_target: bool) -> bool {
    target_is_current_target
}

/// `onCancel` always closes: it calls `preventDefault()` and `stopPropagation()`
/// first, so the browser's own dismissal never wins.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PreviewCancelDecision {
    pub prevent_default: bool,
    pub stop_propagation: bool,
    pub next_state: ImagePreviewState,
}

pub fn preview_cancel_decision() -> PreviewCancelDecision {
    PreviewCancelDecision {
        prevent_default: true,
        stop_propagation: true,
        next_state: close_preview(),
    }
}

/// The message with `{model}`-style placeholders left alone; kept for callers
/// that interpolate their own copy of the label.
pub fn preview_trigger_label_with_params(alt: &str, params: &[(&str, &str)]) -> String {
    let template = message(PREVIEW_IMAGE_KEY).unwrap_or(PREVIEW_IMAGE_KEY);
    let preview_label = interpolate_message(template, params);
    if alt.trim().is_empty() {
        preview_label
    } else {
        format!("{}: {}", preview_label, alt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_preview_matches_source() {
        assert_eq!(PREVIEW_DIALOG_CLASS, "image-preview-dialog");
        assert_eq!(PREVIEW_CLOSE_ICON_SIZE, 16.0);
        assert_eq!(PREVIEW_CLOSE_ICON_PATH, "M6 6l12 12M18 6 6 18");
    }

    #[test]
    fn trigger_label_uses_trimmed_alt_only_as_a_test() {
        assert_eq!(preview_trigger_label(""), "Preview image");
        assert_eq!(preview_trigger_label("   "), "Preview image");
        assert_eq!(preview_trigger_label("Chart"), "Preview image: Chart");
        assert_eq!(preview_trigger_label("  Chart "), "Preview image:   Chart ");
    }

    #[test]
    fn effect_runs_only_while_open() {
        assert!(preview_effect_actions(ImagePreviewState::Closed).is_empty());
        assert_eq!(
            preview_effect_actions(ImagePreviewState::Open),
            vec![
                PreviewEffectAction::LockBodyScroll,
                PreviewEffectAction::ShowModal,
                PreviewEffectAction::FocusCloseButton
            ]
        );
        assert_eq!(
            preview_cleanup_actions(),
            vec![
                PreviewEffectAction::RestoreBodyScroll,
                PreviewEffectAction::CloseDialog,
                PreviewEffectAction::FocusTrigger
            ]
        );
    }

    #[test]
    fn close_and_open_transitions() {
        assert_eq!(open_preview(), ImagePreviewState::Open);
        assert_eq!(close_preview(), ImagePreviewState::Closed);
        assert!(open_preview().is_open());
    }

    #[test]
    fn escape_and_backdrop_close_other_keys_do_not() {
        assert!(preview_key_closes("Escape"));
        assert!(!preview_key_closes("Enter"));
        assert!(preview_click_closes(true));
        assert!(!preview_click_closes(false));
        let cancel = preview_cancel_decision();
        assert!(cancel.prevent_default && cancel.stop_propagation);
        assert_eq!(cancel.next_state, ImagePreviewState::Closed);
    }
}
