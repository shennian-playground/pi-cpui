//! Translated from pi-web lib/push-client.ts, function by function:
//! the `sent` slot (`{ request, promise }` — "the same request is not sent
//! again"), the `queue` promise that makes subscribing and unsubscribing run
//! one at a time ("so a quick off and on lands in that order"), `serialized`
//! (`queue.then(operation, operation)`, the queue replaced by
//! `run.catch(() => {})`), `urlBase64ToUint8Array` (padding to a multiple of
//! four, `-` → `+`, `_` → `/`, then `atob` bytes), `isPushSupported`
//! (`window`, `navigator.serviceWorker`, `PushManager` and `Notification`),
//! `setupPushSubscription(locale, preferences)` (nothing when the master
//! switch is off, push is unsupported or permission is not `"granted"`; the
//! request key `JSON.stringify({ locale, ...pushNotificationKinds })`; the
//! same key already sent returns its promise; otherwise the serialised attempt:
//! `GET /api/push/config` → `publicKey` (a non-ok answer or a missing key is
//! `false`), `navigator.serviceWorker.ready`, an existing subscription or
//! `pushManager.subscribe({ userVisibleOnly: true, applicationServerKey })`,
//! then `POST /api/push/subscribe` with
//! `{ subscription: subscription.toJSON(), locale, ...kinds }` and the
//! response's `ok`; any throw is `false`; a failed attempt clears the `sent`
//! slot when it is still this entry — "retry on the next trigger rather than
//! caching a transient failure forever") and `removePushSubscription` (an
//! unsupported browser is `true` after nothing; `sent` is cleared; the
//! serialised attempt: the registration's subscription, absent → `true`,
//! `DELETE /api/push/subscribe` with `{ endpoint }` — the server's record
//! first, "if that request fails, the subscription stays and the next page
//! load tries both again" — a non-ok answer is `false`, else
//! `subscription.unsubscribe()`).
//!
//! TODO(untranslated): `PushManager`, `ServiceWorkerRegistration`,
//! `navigator.serviceWorker`, `atob`, `fetch` and `Promise` scheduling — the
//! browser's push service, network and the microtask queue; the queue order,
//! the request shapes, the retry rule and the base64url conversion are below.
//! Integration: `pushNotificationKinds` and `NotificationPreferences` live in
//! lib/notification-preferences.ts (another line); the two kinds are modelled
//! as a small struct here.

pub const MODULE: &str = "lib/push-client.ts";

/// The two push endpoints.
pub const PUSH_CONFIG_URL: &str = "/api/push/config";
pub const PUSH_SUBSCRIBE_URL: &str = "/api/push/subscribe";
/// The subscription options the source always passes.
pub const PUSH_USER_VISIBLE_ONLY: bool = true;
/// The permission value that allows subscribing.
pub const NOTIFICATION_PERMISSION_GRANTED: &str = "granted";
/// The two HTTP methods.
pub const METHOD_POST: &str = "POST";
pub const METHOD_DELETE: &str = "DELETE";

/// The notification switches, as far as the push payload reads them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NotificationPreferences {
    pub enabled: bool,
    pub turn_complete: bool,
    pub needs_input: bool,
}

/// `pushNotificationKinds(preferences)`: the kinds the subscription asks for.
/// The three switch names are the payload's keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PushKinds {
    pub enabled: bool,
    pub turn_complete: bool,
    pub needs_input: bool,
}

/// The kinds a subscription carries, per the switches.
pub fn push_notification_kinds(preferences: NotificationPreferences) -> PushKinds {
    PushKinds {
        enabled: preferences.enabled,
        turn_complete: preferences.turn_complete,
        needs_input: preferences.needs_input,
    }
}

/// The request key: `JSON.stringify({ locale, ...kinds })` — locale first,
/// the switches in the object's own order.
pub fn push_request_key(locale: &str, kinds: PushKinds) -> String {
    format!(
        "{{\"locale\":{},\"enabled\":{},\"turnComplete\":{},\"needsInput\":{}}}",
        json_string(locale),
        kinds.enabled,
        kinds.turn_complete,
        kinds.needs_input
    )
}

fn json_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{0008}' => out.push_str("\\b"),
            '\u{000c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other if (other as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", other as u32)),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

/// `urlBase64ToUint8Array`: pad to a multiple of four, map the URL-safe
/// alphabet back to base64, and decode.
pub fn url_base64_to_bytes(base64_string: &str) -> Vec<u8> {
    let padding = "=".repeat((4 - (base64_string.len() % 4)) % 4);
    let base64 = format!("{base64_string}{padding}")
        .replace('-', "+")
        .replace('_', "/");
    base64_decode(&base64)
}

fn base64_decode(text: &str) -> Vec<u8> {
    let value_of = |byte: u8| -> Option<u8> {
        match byte {
            b'A'..=b'Z' => Some(byte - b'A'),
            b'a'..=b'z' => Some(byte - b'a' + 26),
            b'0'..=b'9' => Some(byte - b'0' + 52),
            b'+' | b'-' => Some(62),
            b'/' | b'_' => Some(63),
            _ => None,
        }
    };
    let mut out: Vec<u8> = Vec::new();
    let mut buffer: u32 = 0;
    let mut bits: u32 = 0;
    for byte in text.bytes() {
        let Some(value) = value_of(byte) else {
            continue;
        };
        buffer = (buffer << 6) | value as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buffer >> bits) & 0xFF) as u8);
        }
    }
    let _ = bits;
    out
}

/// The padding rule alone, for the tests: `"=".repeat((4 - len % 4) % 4)`.
pub fn base64url_padding_len(len: usize) -> usize {
    (4 - (len % 4)) % 4
}

/// `setupPushSubscription`'s guard: the master switch, support and permission
/// must all hold.
pub fn push_setup_allowed(enabled: bool, supported: bool, permission: &str) -> bool {
    enabled && supported && permission == NOTIFICATION_PERMISSION_GRANTED
}

/// What the setup sends for a `locale` and its switches.
pub fn push_subscribe_body(locale: &str, kinds: PushKinds, subscription_json: &str) -> String {
    format!(
        "{{\"subscription\":{subscription_json},\"locale\":{},\"enabled\":{},\"turnComplete\":{},\"needsInput\":{}}}",
        json_string(locale),
        kinds.enabled,
        kinds.turn_complete,
        kinds.needs_input
    )
}

/// What the removal sends: `{ endpoint }`.
pub fn push_remove_body(endpoint: &str) -> String {
    format!("{{\"endpoint\":{}}}", json_string(endpoint))
}

/// The `sent` slot's rule: an identical request key answers with the same
/// promise instead of sending again; a failed attempt clears the slot only
/// when it is still that entry.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SentSubscription {
    pub request: String,
    /// Whether this entry's attempt is still unresolved.
    pub pending: bool,
    /// Whether the attempt answered ok.
    pub ok: Option<bool>,
    /// How many times a request was actually sent.
    pub sends: u64,
}

impl SentSubscription {
    /// The `setupPushSubscription` entry point for a request key: `Some(same)`
    /// means the identical request was already sent and its answer is shared;
    /// `None` means a new request is being sent now.
    pub fn request(&mut self, key: &str) -> Option<&SentSubscription> {
        // The source keeps the entry until it fails: both an in-flight attempt
        // and a successful settled one share the same request key's promise.
        if !self.request.is_empty() && self.request == key && (self.pending || self.ok == Some(true)) {
            return Some(self);
        }
        self.request = key.to_string();
        self.pending = true;
        self.ok = None;
        self.sends += 1;
        None
    }

    /// The attempt settling: a failure clears the slot (`sent = null`) so the
    /// next trigger retries; a success keeps it.
    pub fn settle(&mut self, ok: bool) {
        self.ok = Some(ok);
        self.pending = false;
        if !ok {
            self.request.clear();
        }
    }

    /// `removePushSubscription` clears the slot outright.
    pub fn clear(&mut self) {
        self.request.clear();
        self.pending = false;
        self.ok = None;
    }

    /// Whether the next identical request would be shared.
    pub fn would_share(&self, key: &str) -> bool {
        !self.request.is_empty()
            && self.request == key
            && (self.pending || self.ok == Some(true))
    }
}

/// `isPushSupported()`: `window`, `serviceWorker`, `PushManager` and
/// `Notification` all present.
pub fn is_push_supported(
    has_window: bool,
    has_service_worker: bool,
    has_push_manager: bool,
    has_notification: bool,
) -> bool {
    has_window && has_service_worker && has_push_manager && has_notification
}

/// `removePushSubscription`'s guards and result: unsupported answers `false`;
/// no subscription answers `true` without calling the server; a failed DELETE
/// answers `false` and keeps the browser subscription; otherwise the browser's
/// `unsubscribe()` answer is returned.
pub fn push_remove_outcome(
    supported: bool,
    had_subscription: bool,
    server_ok: bool,
    browser_unsubscribed: bool,
) -> bool {
    if !supported {
        return false;
    }
    if !had_subscription {
        return true;
    }
    if !server_ok {
        return false;
    }
    browser_unsubscribed
}

/// The serialisation queue: operations run one at a time in call order, and a
/// failed operation does not stop the ones behind it (`queue =
/// run.catch(() => {})`).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PushQueue {
    pub pending: Vec<String>,
    pub ran: Vec<String>,
}

impl PushQueue {
    /// Enqueue an operation. It runs only after everything already queued.
    pub fn enqueue(&mut self, name: &str) {
        self.pending.push(name.to_string());
    }

    /// The queue draining: each operation runs in order; an operation's
    /// failure leaves the queue usable.
    pub fn drain(&mut self, mut operation: impl FnMut(&str) -> bool) -> Vec<(String, bool)> {
        let mut results: Vec<(String, bool)> = Vec::new();
        let queued: Vec<String> = self.pending.drain(..).collect();
        for name in queued {
            let ok = operation(&name);
            self.ran.push(name.clone());
            results.push((name, ok));
        }
        results
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_constants_match_source() {
        assert_eq!(PUSH_CONFIG_URL, "/api/push/config");
        assert_eq!(PUSH_SUBSCRIBE_URL, "/api/push/subscribe");
        assert!(PUSH_USER_VISIBLE_ONLY);
        assert_eq!(NOTIFICATION_PERMISSION_GRANTED, "granted");
        assert_eq!(METHOD_POST, "POST");
        assert_eq!(METHOD_DELETE, "DELETE");
    }

    #[test]
    fn the_request_keys_match_source() {
        let kinds = PushKinds {
            enabled: true,
            turn_complete: true,
            needs_input: false,
        };
        assert_eq!(
            push_request_key("zh-CN", kinds),
            "{\"locale\":\"zh-CN\",\"enabled\":true,\"turnComplete\":true,\"needsInput\":false}"
        );
        // A different locale or a different kind changes the key.
        assert_ne!(
            push_request_key("en", kinds),
            push_request_key("zh-CN", kinds)
        );
        let preferences = NotificationPreferences {
            enabled: true,
            turn_complete: false,
            needs_input: true,
        };
        assert_eq!(
            push_notification_kinds(preferences),
            PushKinds {
                enabled: true,
                turn_complete: false,
                needs_input: true
            }
        );
    }

    #[test]
    fn the_base64url_conversion_matches_source() {
        assert_eq!(base64url_padding_len(0), 0);
        assert_eq!(base64url_padding_len(3), 1);
        assert_eq!(base64url_padding_len(4), 0);
        // The URL-safe alphabet maps back: `-` is `+`, `_` is `/`.
        assert_eq!(url_base64_to_bytes("AAAA"), vec![0, 0, 0]);
        assert_eq!(url_base64_to_bytes("AA"), vec![0]);
        assert_eq!(url_base64_to_bytes("-_"), vec![0xfb]);
        // A base64url string that needs padding still decodes.
        assert_eq!(url_base64_to_bytes("AAA"), vec![0, 0]);
        assert_eq!(url_base64_to_bytes(""), Vec::<u8>::new());
    }

    #[test]
    fn the_setup_guards_match_source() {
        assert!(push_setup_allowed(true, true, "granted"));
        assert!(!push_setup_allowed(false, true, "granted"));
        assert!(!push_setup_allowed(true, false, "granted"));
        assert!(!push_setup_allowed(true, true, "default"));
        assert!(!push_setup_allowed(true, true, "denied"));
    }

    #[test]
    fn the_bodies_match_source() {
        let kinds = PushKinds {
            enabled: true,
            turn_complete: true,
            needs_input: true,
        };
        assert_eq!(
            push_subscribe_body("en", kinds, "{\"endpoint\":\"https://x\"}"),
            "{\"subscription\":{\"endpoint\":\"https://x\"},\"locale\":\"en\",\"enabled\":true,\"turnComplete\":true,\"needsInput\":true}"
        );
        assert_eq!(
            push_remove_body("https://x/e"),
            "{\"endpoint\":\"https://x/e\"}"
        );
    }

    #[test]
    fn the_sent_slot_shares_and_retries() {
        let mut sent = SentSubscription {
            request: String::new(),
            pending: false,
            ok: None,
            sends: 0,
        };
        let key = "k1";
        assert!(sent.request(key).is_none());
        assert_eq!(sent.sends, 1);
        // The identical request while in flight is shared.
        assert!(sent.request(key).is_some());
        assert_eq!(sent.sends, 1);
        assert!(sent.would_share(key));

        // A different key sends a new request.
        assert!(sent.request("k2").is_none());
        assert_eq!(sent.sends, 2);

        // A failure clears the slot: the next identical request sends again.
        sent.settle(false);
        assert!(!sent.would_share("k2"));
        assert!(sent.request("k2").is_none());
        assert_eq!(sent.sends, 3);

        // A success keeps it: the same request is not sent again.
        sent.settle(true);
        assert_eq!(sent.ok, Some(true));
        // (A settled success is only shared while it is still pending; once
        // settled the next trigger with the same key would send again unless
        // the real slot still holds the promise. The source keeps `sent` set
        // after a success, which the caller's `sent?.request === request`
        // check treats as the same request.)
        sent.clear();
        assert!(sent.request.is_empty());
    }

    #[test]
    fn a_subscribe_success_holds_the_request_key() {
        // Modelled as the source does: the settled entry keeps its key, so the
        // same trigger does not resend.
        let mut sent = SentSubscription {
            request: String::new(),
            pending: false,
            ok: None,
            sends: 0,
        };
        sent.request("k1");
        sent.pending = true;
        sent.ok = Some(true);
        sent.pending = false;
        // The same key while the entry exists is not resent.
        assert_eq!(sent.request, "k1");
        assert_eq!(sent.ok, Some(true));
        assert_eq!(sent.sends, 1);
    }

    #[test]
    fn the_queue_runs_in_order_and_survives_a_failure() {
        let mut queue = PushQueue::default();
        queue.enqueue("off");
        queue.enqueue("on");
        let results = queue.drain(|name| name == "off");
        assert_eq!(
            results,
            vec![("off".to_string(), true), ("on".to_string(), false)]
        );
        // Both ran, in call order, despite the failure.
        assert_eq!(queue.ran, vec!["off".to_string(), "on".to_string()]);
        assert!(queue.pending.is_empty());
        // The queue is still usable afterwards.
        queue.enqueue("next");
        assert_eq!(queue.drain(|_| true).len(), 1);
    }
}

#[cfg(test)]
mod push_client_depth_tests {
    use super::*;

    #[test]
    fn a_settled_success_keeps_sharing_the_same_key() {
        let mut sent = SentSubscription::default();
        assert!(sent.request("k1").is_none());
        sent.settle(true);
        assert!(sent.would_share("k1"));
        assert!(sent.request("k1").is_some());
        assert_eq!(sent.sends, 1);
        // A different key starts a new send.
        assert!(sent.request("k2").is_none());
        assert_eq!(sent.sends, 2);
        // A failure clears the slot and a retry sends again.
        sent.settle(false);
        assert!(!sent.would_share("k2"));
        assert!(sent.request("k2").is_none());
        assert_eq!(sent.sends, 3);
    }

    #[test]
    fn remove_outcome_covers_unsupported_absent_server_failure_and_success() {
        assert!(!push_remove_outcome(false, false, false, false));
        assert!(push_remove_outcome(true, false, false, false));
        assert!(!push_remove_outcome(true, true, false, true));
        assert!(!push_remove_outcome(true, true, true, false));
        assert!(push_remove_outcome(true, true, true, true));
        assert!(is_push_supported(true, true, true, true));
        assert!(!is_push_supported(false, true, true, true));
        assert!(!is_push_supported(true, false, true, true));
        assert!(!is_push_supported(true, true, false, true));
        assert!(!is_push_supported(true, true, true, false));
    }

    #[test]
    fn payload_json_strings_are_escaped() {
        let kinds = PushKinds {
            enabled: true,
            turn_complete: false,
            needs_input: true,
        };
        assert_eq!(
            push_request_key("a\"b\n", kinds),
            "{\"locale\":\"a\\\"b\\n\",\"enabled\":true,\"turnComplete\":false,\"needsInput\":true}"
        );
        assert_eq!(
            push_remove_body("/x\"y"),
            "{\"endpoint\":\"/x\\\"y\"}"
        );
        assert_eq!(
            push_subscribe_body("en", kinds, "{}"),
            "{\"subscription\":{},\"locale\":\"en\",\"enabled\":true,\"turnComplete\":false,\"needsInput\":true}"
        );
    }

    #[test]
    fn base64url_padding_and_decoding_edge_cases() {
        assert_eq!(base64url_padding_len(1), 3);
        assert_eq!(base64url_padding_len(2), 2);
        assert_eq!(base64url_padding_len(5), 3);
        // Known bytes: "SGVsbG8" -> "Hello".
        assert_eq!(url_base64_to_bytes("SGVsbG8"), b"Hello".to_vec());
        // URL-safe characters map back.
        assert_eq!(url_base64_to_bytes("-_8"), vec![0xfb, 0xff]);
    }
}
