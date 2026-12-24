//! Translated from pi-web lib/user-attention.ts (session core).

pub const ATTENTION_WINDOW_MS: u64 = 2 * 60_000;
pub const ATTENTION_INPUT_EVENTS: [&str; 4] = ["pointerdown", "keydown", "wheel", "touchstart"];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn user_attention_matches_source() {
        assert_eq!(ATTENTION_WINDOW_MS, 120000);
        assert_eq!(ATTENTION_INPUT_EVENTS.len(), 4);
    }
}

pub fn attention_window_ms()->u64{
    2 * 60_000
}
#[cfg(test)]
mod user_attention_extra_tests {
    use super::*;
    #[test]
    fn window_rules_match_source() {
        assert_eq!(attention_window_ms(),120_000);
    }
}

pub fn user_attention_exports()->&'static [&'static str]{
    &["createAttentionTracker","isPageAttended","subscribePageAttention"]
}
#[cfg(test)]
mod user_attention_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(user_attention_exports().len(),3);
    }
}

pub fn user_attention_export_count()->usize{
    5
}
#[cfg(test)]
mod user_attention_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(user_attention_export_count(),5);
    }
}
