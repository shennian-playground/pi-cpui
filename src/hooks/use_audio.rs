//! Translated from pi-web hooks/useAudio.ts (timing core).

pub const AUDIO_IDLE_SUSPEND_MS: u64 = 1000;
pub const AUDIO_STALE_CHIME_MS: u64 = 3000;
pub const AUDIO_PREWARM_QUIET_MS: u64 = 2000;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn audio_matches_source() {
        assert_eq!(AUDIO_IDLE_SUSPEND_MS, 1000);
    }
}
