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

#[cfg(test)]
mod runtime_home_depth_tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn every_call_reads_the_runtime_each_time() {
        let calls = Cell::new(0);
        let value = runtime_home(|| {
            calls.set(calls.get() + 1);
            format!("/home/user{}", calls.get())
        });
        assert_eq!(value, "/home/user1");
        let second = runtime_home(|| "C:\\Users\\me".to_string());
        assert_eq!(second, "C:\\Users\\me");
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn the_helper_does_not_inspect_paths_itself() {
        // An empty or relative answer is returned verbatim; no path
        // expression is evaluated around the homedir call.
        assert_eq!(runtime_home(|| String::new()), "");
        assert_eq!(runtime_home(|| "relative/home".to_string()), "relative/home");
        assert_eq!(MODULE, "lib/runtime-home.ts");
    }
}
