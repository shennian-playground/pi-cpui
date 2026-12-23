//! Translated from pi-web lib/chat-lazy-load.ts (pure parts).

pub const VISIBLE_PAGE_SIZE: usize = 50;
pub const CHAT_SCROLL_TAIL_TOLERANCE: f32 = 8.0;
pub const CHAT_SCROLL_REATTACH_TOLERANCE: f32 = 96.0;

pub fn visible_render_window(total_count: usize, visible_count: usize) -> (usize, bool) {
    let clamped = visible_count.min(total_count);
    let start = total_count - clamped;
    (start, start > 0)
}

pub fn next_visible_count(current: usize, page_size: usize) -> usize {
    current + page_size
}

pub fn capture_scroll_distance(scroll_height: f32, scroll_top: f32) -> f32 {
    scroll_height - scroll_top
}

pub fn restore_scroll_top(scroll_height: f32, saved_distance: f32) -> f32 {
    (scroll_height - saved_distance).max(0.0)
}

pub fn is_scroll_at_tail(scroll_top: f32, client_height: f32, scroll_height: f32, tolerance: f32) -> bool {
    scroll_top + client_height >= scroll_height - tolerance
}

pub fn live_follow_attached(
    was_attached: bool,
    previous_scroll_top: f32,
    scroll_top: f32,
    client_height: f32,
    scroll_height: f32,
    reattach_tolerance: f32,
) -> bool {
    if is_scroll_at_tail(scroll_top, client_height, scroll_height, CHAT_SCROLL_TAIL_TOLERANCE) {
        return true;
    }
    if scroll_top < previous_scroll_top {
        return false;
    }
    if !was_attached
        && scroll_top > previous_scroll_top
        && is_scroll_at_tail(scroll_top, client_height, scroll_height, reattach_tolerance)
    {
        return true;
    }
    was_attached
}

pub fn should_show_scroll_to_latest(
    scroll_top: f32,
    client_height: f32,
    scroll_height: f32,
    tolerance: f32,
) -> bool {
    if scroll_height <= client_height {
        return false;
    }
    !is_scroll_at_tail(scroll_top, client_height, scroll_height, tolerance)
}

pub fn prompt_anchor_spacer_height(target_top: f32, content_end: f32, client_height: f32) -> f32 {
    let clamped = target_top.max(0.0);
    if clamped == 0.0 {
        return 0.0;
    }
    (clamped + client_height - content_end.max(0.0)).ceil().max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lazy_matches_source() {
        assert_eq!(visible_render_window(120, 50), (70, true));
        assert_eq!(visible_render_window(30, 50), (0, false));
        assert!(is_scroll_at_tail(492.0, 500.0, 1000.0, CHAT_SCROLL_TAIL_TOLERANCE));
        assert!(!live_follow_attached(true, 500.0, 400.0, 500.0, 2000.0, CHAT_SCROLL_REATTACH_TOLERANCE));
        assert!(should_show_scroll_to_latest(0.0, 500.0, 2000.0, CHAT_SCROLL_TAIL_TOLERANCE));
        assert_eq!(prompt_anchor_spacer_height(0.0, 100.0, 500.0), 0.0);
    }
}
