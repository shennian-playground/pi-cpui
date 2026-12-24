//! Translated from pi-web components/ChatInput.tsx.
//!
//! The composer: the draft, the tool preset, the thinking level, the model and
//! the run's controls, the slash and argument palettes, and the banners above
//! it. Below are the parts that are not DOM: the presets, the stray-click
//! guard, the stacking rule, the image-input check and the palette geometry.
//!
//! TODO(untranslated): ChatInput the React component (its refs, the palette
//! state, the paste and image handling, the draft store), `QueuedMessageRow`,
//! `ModelNoticeBanner`, `MissingCwdBanner` and the palette components, all of
//! which need a DOM. `composer` below is this crate's own drawing, not the
//! source's composer.
//! Numbers from source: composer radius 14, padding desktop
//! "10px 10px 10px 14px" / mobile "6px 6px 6px 12px", gap 8,
//! streaming border rgba(234,179,8,0.4), controlSize mobile 44 /
//! desktop 32, run labels hidden at container <= 480
//! (app/globals.css .chat-composer-row).

use cpui::{IconName, Ui};

use crate::app::Shell;
use crate::lib::panel_layout::layout;
use crate::theme::{self, c};

/// Translated from ChatInput.tsx stacksComposerLayout: whether the
/// composer stacks its draft above its buttons. Quote mode
/// (`compact`) stacks; a phone stacks while streaming.
pub fn stacks_composer_layout(compact: bool, is_mobile: bool, is_streaming: bool) -> bool {
    compact || (is_mobile && is_streaming)
}

pub fn composer(shell: &mut Shell, ui: &mut Ui<'_>) {
    let lay = layout(ui, shell);
    let streaming = shell.stream.is_some();
    let stacked = stacks_composer_layout(false, lay.mobile, streaming);
    // controlSize 44 mobile / 32 desktop maps to large/small.
    let labels = lay.content_w > 480;
    ui.row().w_fill().py(10).children(|ui| {
        ui.spacer();
        ui.column()
            .w(lay.content_w)
            .px(if lay.mobile { 8 } else { 12 })
            .py(if lay.mobile { 6 } else { 10 })
            .gap(8)
            .border(1, c(if streaming { theme::AMBER } else { theme::BORDER }))
            .rounded_lg()
            .bg(c(theme::PANEL))
            .children(|ui| {
                ui.textarea(&mut shell.input)
                    .placeholder("立即引导 / 排队后续消息…")
                    .multiline(2)
                    .unframed();
                // pi-web: Enter sends (steer), the textarea turns it
                // into a trailing newline we consume here.
                if shell.input.ends_with('\n') {
                    shell.input.pop();
                    shell.steer();
                }
                let _ = stacked;
                ui.row().w_fill().gap(8).items_center().children(|ui| {
                    ui.button("").icon(IconName::Paperclip).ghost().small();
                    ui.button("").icon(IconName::Image).ghost().small();
                    if !lay.mobile {
                        ui.icon(IconName::Cpu).size(13).text_color(c(theme::DIM));
                        ui.text("agentline/muse-spark-1.3")
                            .text_size(12)
                            .text_color(c(theme::MUTED));
                    }
                    ui.spacer();
                    ui.icon(IconName::Zap).size(13).text_color(c(theme::DIM));
                    ui.text("off").text_size(12).text_color(c(theme::DIM));
                    if ui
                        .button(if labels { "引导" } else { "" })
                        .icon(IconName::Send)
                        .outline()
                        
                        .clicked()
                    {
                        shell.steer();
                    }
                    if ui
                        .button(if labels { "后续消息" } else { "" })
                        .icon(IconName::ArrowUp)
                        .outline()
                        
                        .clicked()
                    {
                        shell.enqueue();
                    }
                    if ui
                        .button(if labels { "停止" } else { "" })
                        .icon(IconName::Ban)
                        .danger()
                        
                        .clicked()
                    {
                        shell.stop();
                    }
                    ui.button("").icon(IconName::Volume).ghost().small();
                });
            });
        ui.spacer();
    });
}

#[cfg(test)]
mod tests {
    use super::stacks_composer_layout;

    #[test]
    fn stacking_rule() {
        assert!(stacks_composer_layout(true, false, false));
        assert!(stacks_composer_layout(false, true, true));
        assert!(!stacks_composer_layout(false, true, false));
        assert!(!stacks_composer_layout(false, false, true));
    }
}

// ---------------------------------------------------------------------------
// The translated parts of pi-web components/ChatInput.tsx.

/// The tool presets the picker offers; "configured" sends no override, so the
/// session follows settings.json's `defaultTools`.
pub const TOOL_PRESETS: [&str; 5] = ["configured", "chat-only", "read-only", "default", "full"];

/// `TOOL_PRESET_MAP`: the value each preset sends.
pub fn tool_preset_value(preset: &str) -> Option<&'static str> {
    Some(match preset {
        "configured" => "configured",
        "chat-only" => "none",
        "read-only" => "read-only",
        "default" => "default",
        "full" => "full",
        _ => return None,
    })
}

/// The preset a stored value came from, if any.
pub fn tool_preset_of(value: &str) -> Option<&'static str> {
    TOOL_PRESETS.iter().copied().find(|preset| tool_preset_value(preset) == Some(value))
}

/// The thinking levels the picker offers.
pub const THINKING_LEVELS: [&str; 8] = ["auto", "off", "minimal", "low", "medium", "high", "xhigh", "max"];

/// `THINKING_LEVEL_DESC_KEYS`.
pub fn thinking_level_desc_key(level: &str) -> Option<&'static str> {
    Some(match level {
        "auto" => "chat.thinkingUseDefault",
        "off" => "chat.thinkingOff",
        "minimal" => "chat.thinkingMinimal",
        "low" => "chat.thinkingLow",
        "medium" => "chat.thinkingMedium",
        "high" => "chat.thinkingHigh",
        "xhigh" => "chat.thinkingXhigh",
        "max" => "chat.thinkingMax",
        _ => return None,
    })
}

/// How long after a run ends a pointer click on Stop's place is ignored.
pub const RUN_END_CLICK_GUARD_MS: i64 = 600;

/// When a run ends, Compact (and the tools button) take the place Stop held in
/// the controls row, so the second click of a double click on Stop, or a click
/// aimed at Stop just as the run ends, lands on them. Such a pointer click is
/// ignored; a keyboard one (Enter/Space, `detail` 0) never is.
pub fn is_run_end_stray_click(detail: u32, ms_since_run_end: i64) -> bool {
    detail > 0 && ms_since_run_end < RUN_END_CLICK_GUARD_MS
}

/// Whether the selected model is known to accept image input (#584). Unknown
/// modality info never blocks the user.
pub fn model_supports_image_input(model: Option<(&str, &str)>, model_list: &[(&str, &str, &str, Option<&[&str]>)]) -> bool {
    let Some((provider, model_id)) = model else {
        return true;
    };
    let entry = model_list
        .iter()
        .find(|(entry_provider, id, _, _)| *entry_provider == provider && *id == model_id);
    match entry {
        Some((_, _, _, Some(input))) => input.contains(&"image"),
        _ => true,
    }
}

/// The scope warning's title: singular for one pattern, plural for several.
pub fn model_scope_warning_title(count: usize) -> Option<&'static str> {
    match count {
        0 => None,
        1 => Some("chat.modelScopeWarning"),
        _ => Some("chat.modelScopeWarnings"),
    }
}

/// A queued message's kind, as its row's pill says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueuedMessageKind {
    Steer,
    FollowUp,
}

impl QueuedMessageKind {
    pub fn as_str(self) -> &'static str {
        match self {
            QueuedMessageKind::Steer => "steer",
            QueuedMessageKind::FollowUp => "follow-up",
        }
    }

    /// The pill's border and color are the accent's for a steer, the border's
    /// for a follow-up.
    pub fn uses_accent(self) -> bool {
        self == QueuedMessageKind::Steer
    }
}

/// `paletteShellStyle`: the slash and argument-completion palettes' shell.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PaletteShellStyle {
    pub left: f64,
    pub right: f64,
    /// `calc(100% + 8px)` above the composer.
    pub bottom_offset: f64,
    pub z_index: u32,
    pub border_radius: f64,
    pub shadow: &'static str,
}

pub fn palette_shell_style() -> PaletteShellStyle {
    PaletteShellStyle {
        left: 0.0,
        right: 0.0,
        bottom_offset: 8.0,
        z_index: 120,
        border_radius: 8.0,
        shadow: "0 -6px 20px rgba(0,0,0,0.12)",
    }
}

/// `paletteHeaderStyle`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PaletteHeaderStyle {
    pub padding: &'static str,
    pub gap: f64,
    pub font_size: f64,
}

pub fn palette_header_style() -> PaletteHeaderStyle {
    PaletteHeaderStyle { padding: "8px 10px", gap: 8.0, font_size: 11.0 }
}

/// `paletteCardStyle`: a row of the palette, in the accent when it is the one
/// the arrows are on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PaletteCardStyle {
    pub padding: &'static str,
    pub border_radius: f64,
    pub gap: f64,
    pub border: &'static str,
    pub background: &'static str,
    pub shadow: &'static str,
}

pub fn palette_card_style(active: bool) -> PaletteCardStyle {
    if active {
        PaletteCardStyle {
            padding: "8px 10px",
            border_radius: 7.0,
            gap: 4.0,
            border: "var(--accent)",
            background: "var(--bg-selected)",
            shadow: "0 0 0 1px color-mix(in srgb, var(--accent) 28%, transparent)",
        }
    } else {
        PaletteCardStyle {
            padding: "8px 10px",
            border_radius: 7.0,
            gap: 4.0,
            border: "var(--border)",
            background: "var(--bg-panel)",
            shadow: "none",
        }
    }
}

#[cfg(test)]
mod translated_tests {
    use super::*;
    use crate::lib::lib_i18n_messages_en::message;

    #[test]
    fn presets_and_thinking_levels() {
        assert_eq!(TOOL_PRESETS.len(), 5);
        assert_eq!(tool_preset_value("configured"), Some("configured"));
        assert_eq!(tool_preset_value("chat-only"), Some("none"));
        assert_eq!(tool_preset_value("read-only"), Some("read-only"));
        assert_eq!(tool_preset_value("nope"), None);
        assert_eq!(tool_preset_of("none"), Some("chat-only"));
        assert_eq!(tool_preset_of("configured"), Some("configured"));
        assert_eq!(tool_preset_of("everything"), None);

        assert_eq!(THINKING_LEVELS.len(), 8);
        assert_eq!(THINKING_LEVELS[0], "auto");
        assert_eq!(THINKING_LEVELS[7], "max");
        assert_eq!(message(thinking_level_desc_key("auto").unwrap()), Some("Use pi default"));
        assert_eq!(message(thinking_level_desc_key("off").unwrap()), Some("Reasoning off"));
        assert_eq!(message(thinking_level_desc_key("xhigh").unwrap()), Some("Extra-high reasoning"));
        assert_eq!(thinking_level_desc_key("nope"), None);
    }

    #[test]
    fn the_stray_click_guard() {
        assert_eq!(RUN_END_CLICK_GUARD_MS, 600);
        assert!(is_run_end_stray_click(1, 0));
        assert!(is_run_end_stray_click(1, 599));
        assert!(!is_run_end_stray_click(1, 600));
        // A keyboard activation never counts.
        assert!(!is_run_end_stray_click(0, 0));
    }

    #[test]
    fn image_input_is_only_blocked_when_known_unsupported() {
        let list = [("anthropic", "claude", "Claude", Some(&["text", "image"][..])), ("local", "tiny", "Tiny", Some(&["text"][..]))];
        assert!(model_supports_image_input(None, &list));
        assert!(model_supports_image_input(Some(("anthropic", "claude")), &list));
        assert!(!model_supports_image_input(Some(("local", "tiny")), &list));
        // An unknown model, or one with no modality info, never blocks.
        assert!(model_supports_image_input(Some(("other", "m")), &list));
        let unknown = [("local", "mystery", "Mystery", None)];
        assert!(model_supports_image_input(Some(("local", "mystery")), &unknown));

        assert_eq!(model_scope_warning_title(0), None);
        assert_eq!(model_scope_warning_title(1), Some("chat.modelScopeWarning"));
        assert_eq!(model_scope_warning_title(3), Some("chat.modelScopeWarnings"));
        assert_eq!(message("chat.modelScopeWarning"), Some("Model scope warning"));
        assert_eq!(message("chat.modelError"), Some("Model error"));
    }

    #[test]
    fn queued_rows_and_the_palette() {
        assert_eq!(QueuedMessageKind::Steer.as_str(), "steer");
        assert_eq!(QueuedMessageKind::FollowUp.as_str(), "follow-up");
        assert!(QueuedMessageKind::Steer.uses_accent());
        assert!(!QueuedMessageKind::FollowUp.uses_accent());

        let shell = palette_shell_style();
        assert_eq!(shell.z_index, 120);
        assert_eq!(shell.bottom_offset, 8.0);
        assert_eq!(shell.border_radius, 8.0);
        let header = palette_header_style();
        assert_eq!(header.padding, "8px 10px");
        assert_eq!(header.font_size, 11.0);
        let active = palette_card_style(true);
        assert_eq!(active.border, "var(--accent)");
        assert_eq!(active.background, "var(--bg-selected)");
        let idle = palette_card_style(false);
        assert_eq!(idle.border, "var(--border)");
        assert_eq!(idle.shadow, "none");
        assert_eq!(idle.border_radius, 7.0);
    }
}
