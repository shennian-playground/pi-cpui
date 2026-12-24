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

pub const AUDIO_TONE_FREQUENCIES: [f64;2] = [523.25,659.25];
pub const AUDIO_TONE_STAGGER_SECONDS: f64 = 0.18;
pub const AUDIO_TONE_ATTACK_SECONDS: f64 = 0.02;
pub const AUDIO_TONE_DECAY_SECONDS: f64 = 0.45;
pub const AUDIO_TONE_PEAK_GAIN: f64 = 0.18;
pub const AUDIO_SOUND_STORAGE_KEY: &str = "pi-sound-enabled";
pub fn audio_enabled_from_storage(stored:Option<&str>)->bool{
    match stored {
        None=>true,
        Some(value)=>value=="true",
    }
}
pub fn audio_should_idle_suspend(resuming:u64,holds:u64)->bool{
    resuming==0 && holds==0
}
pub fn audio_chime_stale(elapsed_ms:u64)->bool{ elapsed_ms>AUDIO_STALE_CHIME_MS }
#[cfg(test)]
mod use_audio_extra_tests {
    use super::*;
    #[test]
    fn audio_rules_match_source() {
        assert!(audio_enabled_from_storage(None));
        assert!(audio_enabled_from_storage(Some("true")));
        assert!(!audio_enabled_from_storage(Some("false")));
        assert!(audio_should_idle_suspend(0,0));
        assert!(!audio_should_idle_suspend(1,0));
        assert!(audio_chime_stale(3001));
    }
}
