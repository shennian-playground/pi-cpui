//! Mirrors pi-web components/ChatInput.tsx.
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
