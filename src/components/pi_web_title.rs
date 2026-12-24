//! Translated from pi-web components/PiWebTitle.tsx.
//!
//! The sidebar's brand with the files below the sessions, with the old
//! sidebar's easter egg: a click scrambles "Pi Web" into the versions (pi-web's,
//! a "p", pi's) in the accent; they scramble back after `VERSION_SHOWN_MS`, or
//! at once on a second click.
//!
//! TODO(untranslated): PiWebTitle the React `<button>`, `useScramble`'s
//! `requestAnimationFrame` loop, the revert timer, `useLayoutEffect` and the
//! `prefers-reduced-motion` media query. What is translated: the brand and
//! version texts, the scramble frames (with an injectable random source), the
//! click decisions and the accessible name.

use crate::lib::lib_i18n_format::interpolate_message;
use crate::lib::lib_i18n_messages_en::message;

/// `BRAND_TEXT`.
pub const BRAND_TEXT: &str = "Pi Web";
/// How long the versions stay, counted from the click that showed them.
pub const VERSION_SHOWN_MS: u64 = 3_000;
/// The text settles left to right over its length times this many frames.
pub const SCRAMBLE_FRAMES_PER_CHAR: usize = 4;
/// `SCRAMBLE_CHARS`: the alphabet a scrambling character comes from.
pub const SCRAMBLE_CHARS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!@#$%^&*";
/// The button's class, with `is-version` while the versions show.
pub const BRAND_CLASS: &str = "sidebar-brand";
pub const BRAND_VERSION_CLASS: &str = "is-version";
/// The versions' fallback when an environment variable is missing.
pub const VERSION_FALLBACK: &str = "0.0.0";
/// The accessible name's key.
pub const BRAND_LABEL_KEY: &str = "sidebar.brandLabel";

/// `brandVersionText`: "0.11.0p1.1.0".
pub fn brand_version_text(app_version: Option<&str>, pi_version: Option<&str>) -> String {
    format!(
        "{}p{}",
        app_version.unwrap_or(VERSION_FALLBACK),
        pi_version.unwrap_or(VERSION_FALLBACK)
    )
}

/// `scrambleFrameCount`: the text's length times the frames per character.
pub fn scramble_frame_count(target: &str) -> usize {
    target.chars().count() * SCRAMBLE_FRAMES_PER_CHAR
}

/// `scrambleFrame`: the text at `frame` (from 0) — spaces kept, the characters
/// settling left to right, every one not yet settled taken from the alphabet by
/// `random()`; `target` itself from the last frame on.
pub fn scramble_frame(target: &str, frame: usize, random: impl Fn() -> f64) -> String {
    let total = scramble_frame_count(target);
    if frame >= total {
        return target.to_string();
    }
    let characters: Vec<char> = target.chars().collect();
    let settled = ((frame as f64 / total as f64) * characters.len() as f64).floor() as usize;
    let alphabet: Vec<char> = SCRAMBLE_CHARS.chars().collect();
    let mut text = String::with_capacity(target.len());
    for (index, character) in characters.iter().enumerate() {
        if *character == ' ' || index < settled {
            text.push(*character);
        } else {
            let pick = (random() * alphabet.len() as f64).floor() as usize;
            text.push(alphabet[pick.min(alphabet.len() - 1)]);
        }
    }
    text
}

/// The resolved `aria-label`: `Pi Web, versions: web {app}, pi {pi}`.
pub fn brand_label(app_version: Option<&str>, pi_version: Option<&str>) -> String {
    let template = message(BRAND_LABEL_KEY).unwrap_or(BRAND_LABEL_KEY);
    interpolate_message(
        template,
        &[
            ("app", app_version.unwrap_or(VERSION_FALLBACK)),
            ("pi", pi_version.unwrap_or(VERSION_FALLBACK)),
        ],
    )
}

/// `className={`sidebar-brand${versionShown ? " is-version" : ""}`}`.
pub fn brand_class_name(version_shown: bool) -> String {
    if version_shown {
        format!("{} {}", BRAND_CLASS, BRAND_VERSION_CLASS)
    } else {
        BRAND_CLASS.to_string()
    }
}

/// What a click does: a second click takes the versions back at once; the
/// first shows them and arms the revert timer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrandClick {
    /// `setVersionShown(false)` — and the pending timer is cleared.
    Revert,
    /// `setVersionShown(true)` and a timer for `VERSION_SHOWN_MS`.
    Show,
}

pub fn brand_click(version_shown: bool) -> BrandClick {
    if version_shown {
        BrandClick::Revert
    } else {
        BrandClick::Show
    }
}

/// The revert timer's delay for a click that showed the versions.
pub fn brand_revert_delay_ms() -> u64 {
    VERSION_SHOWN_MS
}

/// The brand's text for a state: the versions while shown, else the brand.
pub fn brand_text(version_shown: bool, app_version: Option<&str>, pi_version: Option<&str>) -> String {
    if version_shown {
        brand_version_text(app_version, pi_version)
    } else {
        BRAND_TEXT.to_string()
    }
}

/// The scramble's state machine (`useScramble`): it never scrambles on mount,
/// only when the target changes, and swaps at once under reduced motion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScrambleState {
    /// The text shown now.
    pub text: String,
    /// The target it was last set to (`shownRef`).
    pub shown: String,
    /// The frame the animation is on; `None` when no animation runs.
    pub frame: Option<usize>,
}

impl ScrambleState {
    /// Mount: the target is shown as it is.
    pub fn mount(target: &str) -> Self {
        ScrambleState { text: target.to_string(), shown: target.to_string(), frame: None }
    }

    /// What a target change does: nothing for the same target, the text at
    /// once under reduced motion, else the frame loop.
    pub fn on_target(&mut self, target: &str, reduced_motion: bool) -> ScrambleStep {
        if self.shown == target {
            return ScrambleStep::None;
        }
        self.shown = target.to_string();
        if reduced_motion {
            self.text = target.to_string();
            self.frame = None;
            return ScrambleStep::SwapAtOnce;
        }
        self.frame = Some(0);
        ScrambleStep::Animate { total_frames: scramble_frame_count(target) }
    }

    /// One animation step: the text at `frame`, and whether another frame is
    /// asked for.
    pub fn step(&mut self, target: &str, random: impl Fn() -> f64) -> bool {
        let frame = match self.frame {
            Some(frame) => frame + 1,
            None => return false,
        };
        self.frame = Some(frame);
        self.text = scramble_frame(target, frame, random);
        frame < scramble_frame_count(target)
    }
}

/// The outcome of a target change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrambleStep {
    None,
    SwapAtOnce,
    Animate { total_frames: usize },
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A random source that always picks the first alphabet character.
    fn first_random() -> impl Fn() -> f64 {
        || 0.0
    }

    #[test]
    fn pi_web_title_matches_source() {
        assert_eq!(BRAND_TEXT, "Pi Web");
        assert_eq!(VERSION_SHOWN_MS, 3_000);
        assert_eq!(SCRAMBLE_FRAMES_PER_CHAR, 4);
        assert_eq!(SCRAMBLE_CHARS.len(), 68);
        assert_eq!(BRAND_CLASS, "sidebar-brand");
    }

    #[test]
    fn version_text_and_labels() {
        assert_eq!(brand_version_text(Some("0.11.0"), Some("1.1.0")), "0.11.0p1.1.0");
        assert_eq!(brand_version_text(None, Some("1.1.0")), "0.0.0p1.1.0");
        assert_eq!(brand_version_text(Some("0.11.0"), None), "0.11.0p0.0.0");
        assert_eq!(brand_label(Some("0.11.0"), Some("1.1.0")), "Pi Web, versions: web 0.11.0, pi 1.1.0");
        assert_eq!(brand_text(true, Some("1.0.0"), Some("2.0.0")), "1.0.0p2.0.0");
        assert_eq!(brand_text(false, Some("1.0.0"), Some("2.0.0")), "Pi Web");
    }

    #[test]
    fn scramble_settles_left_to_right() {
        assert_eq!(scramble_frame_count("Pi Web"), 24);
        // Frame 0: nothing settled, spaces kept.
        assert_eq!(scramble_frame("Pi Web", 0, first_random()), "AA AAA");
        // The last frame is the target itself.
        assert_eq!(scramble_frame("Pi Web", 24, first_random()), "Pi Web");
        assert_eq!(scramble_frame("Pi Web", 99, first_random()), "Pi Web");
        // Frame 6 of 24 settles 6/24 * 6 = 1 character.
        assert_eq!(scramble_frame("Pi Web", 6, first_random()), "PA AAA");
        // A different pick takes a different character, never the space.
        let last = || 0.999;
        assert_eq!(scramble_frame("Pi Web", 0, last), "** ***");
        assert_eq!(scramble_frame("Pi Web", 0, first_random()).chars().count(), "Pi Web".chars().count());
    }

    #[test]
    fn scramble_state_follows_the_hook() {
        let mut state = ScrambleState::mount("Pi Web");
        assert_eq!(state.on_target("Pi Web", false), ScrambleStep::None);
        assert_eq!(state.on_target("1.0.0p2.0.0", false), ScrambleStep::Animate { total_frames: 44 });
        assert_eq!(state.frame, Some(0));
        assert!(state.step("1.0.0p2.0.0", first_random()));
        assert_eq!(state.frame, Some(1));
        // Stepping to the end stops the loop and shows the target.
        let mut frame = 0;
        while state.step("1.0.0p2.0.0", first_random()) {
            frame += 1;
            assert!(frame < 100, "the loop must end");
        }
        assert_eq!(state.text, "1.0.0p2.0.0");
        assert_eq!(state.on_target("Pi Web", true), ScrambleStep::SwapAtOnce);
        assert_eq!(state.text, "Pi Web");
        assert_eq!(state.frame, None);
    }

    #[test]
    fn click_decisions() {
        assert_eq!(brand_click(false), BrandClick::Show);
        assert_eq!(brand_click(true), BrandClick::Revert);
        assert_eq!(brand_revert_delay_ms(), 3_000);
        assert_eq!(brand_class_name(false), "sidebar-brand");
        assert_eq!(brand_class_name(true), "sidebar-brand is-version");
    }
}
