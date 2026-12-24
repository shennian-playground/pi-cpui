//! Translated from pi-web lib/pi-offline.ts: `isPiOffline()` is
//! `process.env.PI_OFFLINE !== undefined` — whether pi's `PI_OFFLINE` is set,
//! for every network request pi-web makes on its own (model catalog refresh,
//! plugin update checks, the Pi Web update check). The source notes pi reads
//! the variable more than one way: its CLI and package manager take only `1`,
//! `true` or `yes`, while the SDK's `ModelRuntime`, which runs inside pi-web's
//! process, takes any value — empty included — as "never touch the network".
//! pi-web follows the runtime, so no request of pi-web's goes out while the
//! SDK in the same process stays offline.
//!
//! The port keeps that exact rule: presence, not value.

pub const MODULE: &str = "lib/pi-offline.ts";

/// The environment variable pi reads.
pub const PI_OFFLINE_ENV: &str = "PI_OFFLINE";

/// `isPiOffline()`: true whenever `PI_OFFLINE` is defined at all — an empty
/// string counts, as the SDK's runtime reads it.
pub fn is_pi_offline(value: Option<&str>) -> bool {
    value.is_some()
}

/// The env lookup by name, the way `process.env.PI_OFFLINE` reads it.
pub fn is_pi_offline_from_env(env: impl Fn(&str) -> Option<String>) -> bool {
    is_pi_offline(env(PI_OFFLINE_ENV).as_deref())
}

/// The CLI/package-manager reading the source contrasts with the runtime:
/// only `1`, `true` or `yes` mean offline there. Kept for callers that need
/// that distinction; pi-web itself uses `is_pi_offline`.
pub const PI_OFFLINE_CLI_VALUES: [&str; 3] = ["1", "true", "yes"];

pub fn pi_offline_cli_value(value: Option<&str>) -> bool {
    matches!(value, Some("1") | Some("true") | Some("yes"))
}

/// The earlier name of the CLI reading, kept so existing callers still find
/// it.
pub fn is_pi_offline_for_cli(env_value: Option<&str>) -> bool {
    pi_offline_cli_value(env_value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presence_alone_means_offline() {
        assert!(is_pi_offline(None).eq(&false));
        assert!(is_pi_offline(Some("1")));
        // Any value counts, empty included.
        assert!(is_pi_offline(Some("")));
        assert!(is_pi_offline(Some("no")));
        assert!(is_pi_offline(Some("0")));
    }

    #[test]
    fn the_env_reader_looks_up_the_variable() {
        assert!(is_pi_offline_from_env(|_| Some(String::new())));
        assert!(!is_pi_offline_from_env(|_| None));
        // The name read is PI_OFFLINE.
        assert!(is_pi_offline_from_env(|name| {
            (name == "PI_OFFLINE").then(|| "1".to_string())
        }));
    }

    #[test]
    fn the_cli_reading_is_the_stricter_one() {
        assert!(pi_offline_cli_value(Some("1")));
        assert!(pi_offline_cli_value(Some("true")));
        assert!(pi_offline_cli_value(Some("yes")));
        // The runtime reading is wider than the CLI's.
        assert!(!pi_offline_cli_value(Some("")));
        assert!(!pi_offline_cli_value(Some("no")));
        assert!(!pi_offline_cli_value(None));
    }
}
