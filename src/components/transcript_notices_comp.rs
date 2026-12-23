//! Translated from pi-web components/TranscriptNotices.tsx (notices core).

pub const TRANSCRIPT_NOTICES_FONT_SIZE: f32 = 12.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transcript_notices_matches_source() {
        assert_eq!(TRANSCRIPT_NOTICES_FONT_SIZE, 12.0);
    }
}
