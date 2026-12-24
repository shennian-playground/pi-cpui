//! Translated from pi-web lib/runtime-home.ts: `runtimeHome()` returns
//! `homedir()` — the user's home directory as the runtime reports it. The
//! source keeps the call across a module boundary on purpose: Next's file
//! tracer evaluates `homedir()` inside path expressions and can glob the whole
//! build user's profile on Windows when the checkout is on another drive
//! (#2083).
//!
//! TODO(untranslated): `homedir()` from `node:os` — the runtime's answer is
//! supplied by the caller here, so the indirection the source describes is
//! kept and testable.

pub const MODULE: &str = "lib/runtime-home.ts";

/// `runtimeHome()`: the home directory the runtime supplies. The value comes
/// from outside (the OS home directory), never from a path expression here.
pub fn runtime_home(homedir: impl Fn() -> String) -> String {
    homedir()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_home_comes_from_the_runtime() {
        assert_eq!(runtime_home(|| "/home/me".to_string()), "/home/me");
        assert_eq!(runtime_home(|| "".to_string()), "");
    }
}
