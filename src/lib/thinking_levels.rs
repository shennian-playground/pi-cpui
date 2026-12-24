//! Translated from pi-web lib/thinking-levels.ts, function by function:
//! `THINKING_LEVELS` — pi-ai's `MODEL_THINKING_LEVELS` spelled out so client
//! code can use it without loading pi's schema module (`thinking-levels.test.mjs`
//! keeps the two equal): `["off", "minimal", "low", "medium", "high", "xhigh",
//! "max"]`; `isThinkingLevel(value)` — a string in that set; and
//! `clampThinkingLevel(level, supported)` — the level itself when `supported`
//! includes it, else the nearest one above (`THINKING_LEVELS.slice(index +
//! 1).find(...)`), else the nearest below (`THINKING_LEVELS.slice(0, index)
//! .findLast(...)`), else `"off"`. This is pi-ai's `clampThinkingLevel`, which
//! takes the model itself.

pub const MODULE: &str = "lib/thinking-levels.ts";

/// pi-ai's `MODEL_THINKING_LEVELS`, in ascending order.
pub const THINKING_LEVELS: [&str; 7] = ["off", "minimal", "low", "medium", "high", "xhigh", "max"];
/// The level `clampThinkingLevel` falls back to when nothing fits.
pub const FALLBACK_LEVEL: &str = "off";

/// `isThinkingLevel(value)`: a string in the table.
pub fn is_thinking_level(value: &str) -> bool {
    THINKING_LEVELS.contains(&value)
}

/// The index of a level in `THINKING_LEVELS`, or `None` when it is not one.
pub fn thinking_level_index(level: &str) -> Option<usize> {
    THINKING_LEVELS.iter().position(|candidate| *candidate == level)
}

/// `clampThinkingLevel(level, supported)`: the level itself, else the nearest
/// supported one above, else the nearest supported one below, else `"off"`.
pub fn clamp_thinking_level(level: &str, supported: &[String]) -> String {
    if supported.iter().any(|candidate| candidate == level) {
        return level.to_string();
    }
    let index = match thinking_level_index(level) {
        Some(index) => index,
        // A level outside the table is the source's `indexOf` -1: `slice(0)`
        // of everything above, `slice(0, -1)` below it (all but the last).
        None => return clamp_from_unknown(supported),
    };
    if let Some(above) = THINKING_LEVELS[index + 1..]
        .iter()
        .find(|candidate| supported.iter().any(|value| value == *candidate))
    {
        return (*above).to_string();
    }
    if let Some(below) = THINKING_LEVELS[..index]
        .iter()
        .rev()
        .find(|candidate| supported.iter().any(|value| value == *candidate))
    {
        return (*below).to_string();
    }
    FALLBACK_LEVEL.to_string()
}

/// `clampThinkingLevel` for a level not in the table: JavaScript's
/// `indexOf` answers -1, so `slice(-1 + 1)` is the whole table searched from
/// the bottom, and `slice(0, -1)` is never reached if that finds anything.
fn clamp_from_unknown(supported: &[String]) -> String {
    if let Some(found) = THINKING_LEVELS
        .iter()
        .find(|candidate| supported.iter().any(|value| value == *candidate))
    {
        return (*found).to_string();
    }
    FALLBACK_LEVEL.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn supported(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_string()).collect()
    }

    #[test]
    fn the_levels_match_source() {
        assert_eq!(
            THINKING_LEVELS,
            ["off", "minimal", "low", "medium", "high", "xhigh", "max"]
        );
        assert_eq!(FALLBACK_LEVEL, "off");
    }

    #[test]
    fn the_type_guard_matches_source() {
        assert!(is_thinking_level("off"));
        assert!(is_thinking_level("max"));
        assert!(!is_thinking_level("none"));
        assert!(!is_thinking_level(""));
        assert_eq!(thinking_level_index("medium"), Some(3));
        assert_eq!(thinking_level_index("none"), None);
    }

    #[test]
    fn a_supported_level_is_kept() {
        let levels = supported(&["low", "medium", "high"]);
        assert_eq!(clamp_thinking_level("medium", &levels), "medium");
        assert_eq!(clamp_thinking_level("low", &levels), "low");
    }

    #[test]
    fn an_unsupported_level_clamps_up_first() {
        let levels = supported(&["low", "high"]);
        // medium is not there: the nearest above is high.
        assert_eq!(clamp_thinking_level("medium", &levels), "high");
        // minimal is not there: the nearest above is low.
        assert_eq!(clamp_thinking_level("minimal", &levels), "low");
    }

    #[test]
    fn it_clamps_down_when_nothing_is_above() {
        let levels = supported(&["off", "low"]);
        // xhigh is not there and nothing above is: the nearest below is low.
        assert_eq!(clamp_thinking_level("xhigh", &levels), "low");
        // max: the nearest below is low.
        assert_eq!(clamp_thinking_level("max", &levels), "low");
    }

    #[test]
    fn nothing_supported_falls_back_to_off() {
        assert_eq!(clamp_thinking_level("high", &[]), "off");
        // An empty support list answers off for every level.
        for level in THINKING_LEVELS {
            assert_eq!(clamp_thinking_level(level, &[]), "off");
        }
        // A level outside the table with nothing supported also answers off.
        assert_eq!(clamp_thinking_level("bogus", &[]), "off");
    }
}
