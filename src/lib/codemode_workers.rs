//! Translated from pi-web lib/codemode-workers.ts.
//!
//! pi lets two codemode workers live per process; pi-web runs every session in
//! one process, so it raises the default. A value the user set, valid or not,
//! is kept.

/// The SDK variable pi reads on every script.
pub const PI_CODEMODE_MAX_WORKERS_ENV: &str = "PI_CODEMODE_MAX_WORKERS";
/// Two workers per process are pi's default; pi-web needs more.
pub const PI_WEB_CODEMODE_MAX_WORKERS: u32 = 8;

/// `applyCodemodeWorkerDefault(env)`: set the variable only when it is absent
/// or an empty string, leaving any user value untouched.
pub fn apply_codemode_worker_default(env: &mut std::collections::HashMap<String, String>) {
    match env.get(PI_CODEMODE_MAX_WORKERS_ENV) {
        Some(value) if !value.is_empty() => {}
        _ => {
            env.insert(
                PI_CODEMODE_MAX_WORKERS_ENV.to_string(),
                PI_WEB_CODEMODE_MAX_WORKERS.to_string(),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn env(entries: &[(&str, &str)]) -> HashMap<String, String> {
        entries.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect()
    }

    #[test]
    fn absent_variable_gets_the_web_default() {
        let mut values = HashMap::new();
        apply_codemode_worker_default(&mut values);
        assert_eq!(values.get(PI_CODEMODE_MAX_WORKERS_ENV).map(String::as_str), Some("8"));
    }

    #[test]
    fn empty_variable_gets_the_web_default() {
        let mut values = env(&[(PI_CODEMODE_MAX_WORKERS_ENV, "")]);
        apply_codemode_worker_default(&mut values);
        assert_eq!(values.get(PI_CODEMODE_MAX_WORKERS_ENV).map(String::as_str), Some("8"));
    }

    #[test]
    fn user_values_are_kept_even_if_invalid() {
        for value in ["1", "16", "many", "  "] {
            let mut values = env(&[(PI_CODEMODE_MAX_WORKERS_ENV, value)]);
            apply_codemode_worker_default(&mut values);
            assert_eq!(values.get(PI_CODEMODE_MAX_WORKERS_ENV).map(String::as_str), Some(value));
        }
    }

    #[test]
    fn other_variables_are_untouched() {
        let mut values = env(&[("OTHER", "x")]);
        apply_codemode_worker_default(&mut values);
        assert_eq!(values.get("OTHER").map(String::as_str), Some("x"));
    }
}
