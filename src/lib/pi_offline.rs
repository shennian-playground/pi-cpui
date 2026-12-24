//! Translated from pi-web lib/pi-offline.ts, function by function:
//! `isPiOffline()` — `process.env.PI_OFFLINE !== undefined`, i.e. any defined
//! value counts, empty string included. The comment's reason: pi reads the
//! variable more than one way (its CLI and package manager take only `1`,
//! `true` or `yes`), while the SDK's `ModelRuntime`, which runs inside
//! pi-web's process, takes any value as "never touch the network"; pi-web
//! follows the runtime so that no request of pi-web's goes out while the SDK
//! in the same process stays offline. The requests it guards: the model
//! catalog refresh, plugin update checks and the Pi Web update check.
//!
//! TODO(untranslated): reading `process.env` — the platform's environment;
//! the defined-ness rule is below.

pub const MODULE: &str = "lib/pi-offline.ts";

/// The environment variable pi reads.
pub const PI_OFFLINE_ENV: &str = "PI_OFFLINE";

/// `isPiOffline()`: `process.env.PI_OFFLINE !== undefined`. An empty value,
/// `"0"`, `"false"` — any defined value — is offline.
pub fn is_pi_offline(env_value: Option<&str>) -> bool {
    env_value.is_some()
}

/// The values pi's CLI and package manager accept, named by the comment; the
/// SDK (and so pi-web) accepts any defined value.
pub const PI_OFFLINE_CLI_VALUES: [&str; 3] = ["1", "true", "yes"];

/// The CLI's reading of the same variable, for reference: only those three.
pub fn is_pi_offline_for_cli(env_value: Option<&str>) -> bool {
    matches!(env_value, Some(value) if PI_OFFLINE_CLI_VALUES.contains(&value))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn any_defined_value_is_offline() {
        assert!(is_pi_offline(Some("1")));
        assert!(is_pi_offline(Some("true")));
        // The runtime takes any value, empty included.
        assert!(is_pi_offline(Some("")));
        assert!(is_pi_offline(Some("0")));
        assert!(!is_pi_offline(None));
    }

    #[test]
    fn the_cli_reading_is_stricter() {
        assert!(is_pi_offline_for_cli(Some("1")));
        assert!(is_pi_offline_for_cli(Some("true")));
        assert!(is_pi_offline_for_cli(Some("yes")));
        assert!(!is_pi_offline_for_cli(Some("0")));
        assert!(!is_pi_offline_for_cli(Some("")));
        assert!(!is_pi_offline_for_cli(None));
        assert_eq!(PI_OFFLINE_ENV, "PI_OFFLINE");
        assert_eq!(PI_OFFLINE_CLI_VALUES, ["1", "true", "yes"]);
    }
}
