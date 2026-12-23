//! Translated from pi-web lib/thinking-levels.ts.

pub const THINKING_LEVELS: [&str; 7] =
    ["off", "minimal", "low", "medium", "high", "xhigh", "max"];

pub fn is_thinking_level(value: &str) -> bool {
    THINKING_LEVELS.contains(&value)
}

/// The level pi runs `level` at on a model offering `supported`:
/// the level itself, else the nearest one above, else the nearest
/// below, else "off".
pub fn clamp_thinking_level<'a>(level: &'a str, supported: &[&str]) -> &'a str {
    if supported.contains(&level) {
        return level;
    }
    let index = THINKING_LEVELS.iter().position(|l| *l == level).unwrap_or(0);
    for candidate in &THINKING_LEVELS[index + 1..] {
        if supported.contains(candidate) {
            return candidate;
        }
    }
    for candidate in THINKING_LEVELS[..index].iter().rev() {
        if supported.contains(candidate) {
            return candidate;
        }
    }
    "off"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_matches_source() {
        assert_eq!(clamp_thinking_level("high", &["off", "high"]), "high");
        assert_eq!(clamp_thinking_level("medium", &["off", "high"]), "high");
        assert_eq!(clamp_thinking_level("max", &["off", "low"]), "low");
        assert_eq!(clamp_thinking_level("low", &[]), "off");
        assert!(is_thinking_level("xhigh"));
        assert!(!is_thinking_level("ultra"));
    }
}
