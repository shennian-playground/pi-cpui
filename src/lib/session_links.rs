//! Translated from pi-web lib/session-links.ts.

fn encode_component(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(byte as char),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

pub fn session_deep_link(session_id: &str) -> String {
    format!("?session={}", encode_component(session_id))
}

pub fn new_session_deep_link(cwd: &str) -> String {
    format!("?cwd={}", encode_component(cwd))
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ActivationEvent {
    pub button: i32,
    pub ctrl_key: bool,
    pub meta_key: bool,
    pub shift_key: bool,
    pub alt_key: bool,
    pub default_prevented: bool,
}

pub fn is_plain_activation(event: ActivationEvent) -> bool {
    !event.default_prevented
        && event.button == 0
        && !event.ctrl_key
        && !event.meta_key
        && !event.shift_key
        && !event.alt_key
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn links_match_source() {
        assert_eq!(session_deep_link("a b"), "?session=a%20b");
        assert!(is_plain_activation(ActivationEvent::default()));
        assert!(!is_plain_activation(ActivationEvent { ctrl_key: true, ..Default::default() }));
    }
}
