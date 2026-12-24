//! Translated from pi-web lib/web-push.ts, function by function: a browser's
//! subscription record (`endpoint`, `keys: { p256dh, auth }`, `locale`, and
//! the `turnComplete`/`needsInput` switches #2165: `false` turns that kind
//! off, a record from before them has neither and gets both);
//! `stateFilePath()` = `join(getAgentDir(), "web-push.json")`;
//! `vapidSubject()` — `process.env.PI_WEB_PUSH_SUBJECT` trimmed when set,
//! else `https://github.com/agegr/pi-web` (Apple's push service rejects a
//! subject that is not a valid `mailto:`/`https:` URL with 403 BadJwtToken);
//! `PUSH_OPTIONS = { TTL: 2419200, urgency: "high" }` (ask the push service to
//! deliver immediately; lower urgencies let idle devices, especially iOS,
//! defer); `pushStatusCode(error)` — a numeric `statusCode` field or undefined;
//! `subscriptionWants(subscription, kind)` — `subscription[kind] !== false`
//! (only an explicit `false` opts out); `localeText(locale, key)` — the locale
//! plugin's `i18n.<key>` message or the English one;
//! `createWebPushNotifier(environment)` — the state loads from the environment
//! or a fresh `{ vapidKeys: generateVapidKeys(), subscriptions: [] }` (a loaded
//! state is kept only with a public and a private key); `getVapidPublicKey()`
//! saves and answers the public key; `addSubscription` replaces the same
//! endpoint's record and appends (a record moves to the end) then saves;
//! `removeSubscription(endpoint)` drops the record, saving only when one was
//! there; `notifySessionComplete(sessionId, sessionName)` sends kind
//! `turnComplete` with title `sessionName ?? localeText(locale,
//! "sessionComplete")`, body `localeText(locale, "taskFinished")`, url
//! `/?session=${encodeURIComponent(sessionId)}`, tag
//! `pi-session-complete:${sessionId}`; `notifySessionWaiting(...)` sends kind
//! `needsInput` with title `sessionName ?? localeText(locale,
//! "attentionNeeded")`, body `sliceText(message.trim(), 0, 160) ||
//! localeText(locale, "extensionInputNeeded")`, the same url, tag
//! `pi-extension-ui:${requestId}` and `renotify: false` (the page's own
//! notification for this dialog has the same tag: one question, one alert);
//! `sendAll(kind, payloadFor)` — one push per subscription that wants `kind`,
//! in its locale, JSON-stringified; a send error with status 404 or 410 drops
//! that subscription and the state is saved once at the end.
//!
//! TODO(untranslated): `webpush.sendNotification`, `webpush.generateVAPIDKeys`,
//! `existsSync`/`readFileSync`/`mkdirSync`/`writePrivateFileAtomicSync` and
//! the i18n locale plugins — the push library, the filesystem and the message
//! tables; the payload shapes, the prune rule (404/410) and every constant are
//! here.
//! Integration: `enLocale`/`getLocalePlugin` (lib/i18n/*), `writePrivateFileAtomicSync`
//! (lib/atomic-file.ts), `getAgentDir` (lib/session-reader.ts) and `sliceText`
//! (lib/text-cut.ts, this same line) are passed in here.

pub const MODULE: &str = "lib/web-push.ts";

/// The state file's name under the agent directory.
pub const STATE_FILE_NAME: &str = "web-push.json";
/// The default VAPID subject: the project homepage.
pub const DEFAULT_VAPID_SUBJECT: &str = "https://github.com/agegr/pi-web";
/// The environment variable operators use to override the subject.
pub const VAPID_SUBJECT_ENV: &str = "PI_WEB_PUSH_SUBJECT";
/// `PUSH_OPTIONS.TTL`: four weeks in seconds.
pub const PUSH_TTL_SECONDS: u64 = 2_419_200;
/// `PUSH_OPTIONS.urgency`.
pub const PUSH_URGENCY: &str = "high";
/// Longest body sent: a notification shows a line or two, and a push payload
/// is capped at 4 KB.
pub const MAX_PUSH_BODY_CHARS: i64 = 160;
/// The HTTP statuses that mean the push service no longer knows the
/// subscription.
pub const GONE_STATUSES: [u16; 2] = [404, 410];
/// The notification kinds the switches are named after.
pub const KIND_TURN_COMPLETE: &str = "turnComplete";
pub const KIND_NEEDS_INPUT: &str = "needsInput";
/// The message keys looked up in the locale tables.
pub const TEXT_SESSION_COMPLETE: &str = "i18n.sessionComplete";
pub const TEXT_TASK_FINISHED: &str = "i18n.taskFinished";
pub const TEXT_ATTENTION_NEEDED: &str = "i18n.attentionNeeded";
pub const TEXT_EXTENSION_INPUT_NEEDED: &str = "i18n.extensionInputNeeded";
/// The session notification's tag prefix.
pub const SESSION_COMPLETE_TAG_PREFIX: &str = "pi-session-complete:";
/// The extension dialog notification's tag prefix.
pub const EXTENSION_UI_TAG_PREFIX: &str = "pi-extension-ui:";

/// A browser's subscription.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PushSubscriptionRecord {
    pub endpoint: String,
    pub p256dh: String,
    pub auth: String,
    pub locale: String,
    /// `None` is an absent switch (both kinds on); `Some(false)` opts out.
    pub turn_complete: Option<bool>,
    pub needs_input: Option<bool>,
}

/// The VAPID key pair.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VapidKeys {
    pub public_key: String,
    pub private_key: String,
}

/// What the service worker shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PushPayload {
    pub title: String,
    pub body: String,
    pub url: String,
    pub tag: String,
    /// `renotify: false`: the tag names one event, so a notification already
    /// showing it is replaced without a second alert.
    pub renotify: bool,
}

impl PushPayload {
    /// `JSON.stringify(payload)`'s shape.
    pub fn to_json(&self) -> String {
        let mut out = format!(
            "{{\"title\":{},\"body\":{},\"url\":{},\"tag\":{}",
            json_string(&self.title),
            json_string(&self.body),
            json_string(&self.url),
            json_string(&self.tag)
        );
        if !self.renotify {
            out.push_str(",\"renotify\":false");
        }
        out.push('}');
        out
    }
}

fn json_string(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() {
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

/// `encodeURIComponent` for the session id in the url.
pub fn encode_uri_component(value: &str) -> String {
    const UNRESERVED: &[u8] = b"-_.!~*'()";
    let mut out = String::new();
    for byte in value.as_bytes() {
        if byte.is_ascii_alphanumeric() || UNRESERVED.contains(byte) {
            out.push(*byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// `vapidSubject()`: the configured subject, else the project homepage.
pub fn vapid_subject(configured: Option<&str>) -> String {
    match configured.map(str::trim) {
        Some(configured) if !configured.is_empty() => configured.to_string(),
        _ => DEFAULT_VAPID_SUBJECT.to_string(),
    }
}

/// `stateFilePath()`: `join(getAgentDir(), "web-push.json")`.
pub fn state_file_path(agent_dir: &str) -> String {
    if agent_dir.is_empty() {
        return STATE_FILE_NAME.to_string();
    }
    let base = agent_dir.trim_end_matches('/');
    if base.is_empty() {
        format!("/{STATE_FILE_NAME}")
    } else {
        format!("{base}/{STATE_FILE_NAME}")
    }
}

/// `pushStatusCode(error)`: the error's numeric `statusCode`, or `None`.
pub fn push_status_code(status_code: Option<f64>) -> Option<f64> {
    // `typeof error.statusCode === "number" ? error.statusCode : undefined`
    status_code.filter(|value| !value.is_nan())
}

/// Whether a raw numeric status code is one of the gone statuses (404/410).
pub fn prunes_status_number(status_code: Option<f64>) -> bool {
    matches!(status_code, Some(status) if status == 404.0 || status == 410.0)
}

/// `subscriptionWants(subscription, kind)`: only an explicit `false` opts out.
pub fn subscription_wants(subscription: &PushSubscriptionRecord, kind: &str) -> bool {
    let flag = match kind {
        KIND_TURN_COMPLETE => subscription.turn_complete,
        KIND_NEEDS_INPUT => subscription.needs_input,
        _ => None,
    };
    flag != Some(false)
}

/// `localeText(locale, key)`: the locale's `i18n.<key>` message, else the
/// English one.
pub fn locale_text(
    locale: &str,
    key: &str,
    lookup: impl Fn(&str, &str) -> Option<String>,
    english: impl Fn(&str) -> String,
) -> String {
    let message_key = format!("i18n.{key}");
    lookup(locale, &message_key)
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| english(&message_key))
}

/// The payload of `notifySessionComplete` for one locale.
pub fn session_complete_payload(
    session_id: &str,
    session_name: Option<&str>,
    locale: &str,
    lookup: impl Fn(&str, &str) -> Option<String>,
    english: impl Fn(&str) -> String,
) -> PushPayload {
    let title = match session_name {
        Some(name) => name.to_string(),
        None => locale_text(locale, "sessionComplete", &lookup, &english),
    };
    PushPayload {
        title,
        body: locale_text(locale, "taskFinished", &lookup, &english),
        url: format!("/?session={}", encode_uri_component(session_id)),
        tag: format!("{SESSION_COMPLETE_TAG_PREFIX}{session_id}"),
        renotify: true,
    }
}

/// `sliceText(text, 0, max)` from lib/text-cut.ts: a UTF-16 unit budget that
/// never splits a surrogate pair (the character at the cut is dropped whole).
pub fn slice_text_utf16(text: &str, start: usize, end: usize) -> String {
    let units: Vec<u16> = text.encode_utf16().collect();
    let length = units.len();
    let mut from = start.min(length);
    let mut to = end.min(length);
    let is_high = |unit: u16| (0xd800..=0xdbff).contains(&unit);
    let is_low = |unit: u16| (0xdc00..=0xdfff).contains(&unit);
    if from > 0 && from < length && is_low(units[from]) && is_high(units[from - 1]) {
        from += 1;
    }
    if to > 0 && to < length && is_high(units[to - 1]) && is_low(units[to]) {
        to -= 1;
    }
    if from < to {
        String::from_utf16_lossy(&units[from..to])
    } else {
        String::new()
    }
}

/// The payload of `notifySessionWaiting` for one locale.
pub fn session_waiting_payload(
    session_id: &str,
    session_name: Option<&str>,
    request_id: &str,
    message: &str,
    locale: &str,
    lookup: impl Fn(&str, &str) -> Option<String>,
    english: impl Fn(&str) -> String,
) -> PushPayload {
    let title = match session_name {
        Some(name) => name.to_string(),
        None => locale_text(locale, "attentionNeeded", &lookup, &english),
    };
    // `sliceText(message.trim(), 0, 160) || localeText(locale, "extensionInputNeeded")`
    let trimmed = message.trim();
    let sliced = slice_text_utf16(trimmed, 0, MAX_PUSH_BODY_CHARS as usize);
    let body = if sliced.is_empty() {
        locale_text(locale, "extensionInputNeeded", &lookup, &english)
    } else {
        sliced
    };
    PushPayload {
        title,
        body,
        url: format!("/?session={}", encode_uri_component(session_id)),
        // The page's own notification for this dialog has the same tag: one
        // question, one alert.
        tag: format!("{EXTENSION_UI_TAG_PREFIX}{request_id}"),
        renotify: false,
    }
}

/// The notifier's persisted state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PushState {
    pub vapid_keys: VapidKeys,
    pub subscriptions: Vec<PushSubscriptionRecord>,
}

/// The initial state rule: a loaded state counts only with both keys.
pub fn initial_state(
    loaded: Option<PushState>,
    generate_vapid_keys: impl FnOnce() -> VapidKeys,
) -> PushState {
    match loaded {
        Some(state)
            if !state.vapid_keys.public_key.is_empty()
                && !state.vapid_keys.private_key.is_empty() =>
        {
            state
        }
        _ => PushState {
            vapid_keys: generate_vapid_keys(),
            subscriptions: Vec::new(),
        },
    }
}

/// `addSubscription`: replace the same endpoint's record and append the new
/// one at the end.
pub fn add_subscription(state: &mut PushState, subscription: PushSubscriptionRecord) {
    let endpoint = subscription.endpoint.clone();
    state
        .subscriptions
        .retain(|existing| existing.endpoint != endpoint);
    state.subscriptions.push(subscription);
}

/// `removeSubscription`: drop the record; whether anything was removed.
pub fn remove_subscription(state: &mut PushState, endpoint: &str) -> bool {
    let before = state.subscriptions.len();
    state
        .subscriptions
        .retain(|existing| existing.endpoint != endpoint);
    state.subscriptions.len() != before
}

/// `sendAll(kind, payloadFor)`'s decision: the subscriptions to send to, and
/// which errors prune the subscription (404 or 410).
pub fn send_targets(state: &PushState, kind: &str) -> Vec<PushSubscriptionRecord> {
    state
        .subscriptions
        .iter()
        .filter(|subscription| subscription_wants(subscription, kind))
        .cloned()
        .collect()
}

/// Whether a send error prunes the subscription.
pub fn prunes_subscription(status_code: Option<u16>) -> bool {
    matches!(status_code, Some(status) if GONE_STATUSES.contains(&status))
}

/// The result of one `sendAll` pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendAllOutcome {
    pub attempted: usize,
    pub pruned: Vec<String>,
    pub saved: bool,
}

/// `sendAll(kind, payloadFor)`: one send per subscription that wants `kind`,
/// JSON-stringified payload in that subscription's locale; a 404/410 error
/// drops that subscription and the state is saved once at the end.
pub fn send_all(
    state: &mut PushState,
    kind: &str,
    mut payload_for: impl FnMut(&str) -> PushPayload,
    mut send: impl FnMut(&PushSubscriptionRecord, &str) -> Result<(), Option<f64>>,
    mut save: impl FnMut(&PushState),
) -> SendAllOutcome {
    let targets = send_targets(state, kind);
    let mut attempted = 0usize;
    let mut pruned: Vec<String> = Vec::new();
    let mut pruned_any = false;
    for subscription in targets {
        attempted += 1;
        let payload = payload_for(&subscription.locale).to_json();
        if let Err(status) = send(&subscription, &payload) {
            if prunes_status_number(status) {
                let endpoint = subscription.endpoint.clone();
                state
                    .subscriptions
                    .retain(|existing| existing.endpoint != endpoint);
                pruned.push(endpoint);
                pruned_any = true;
            }
        }
    }
    if pruned_any {
        save(state);
    }
    SendAllOutcome {
        attempted,
        pruned,
        saved: pruned_any,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn subscription(endpoint: &str, locale: &str) -> PushSubscriptionRecord {
        PushSubscriptionRecord {
            endpoint: endpoint.to_string(),
            p256dh: "p".into(),
            auth: "a".into(),
            locale: locale.to_string(),
            turn_complete: None,
            needs_input: None,
        }
    }

    fn state(subscriptions: Vec<PushSubscriptionRecord>) -> PushState {
        PushState {
            vapid_keys: VapidKeys {
                public_key: "pub".into(),
                private_key: "priv".into(),
            },
            subscriptions,
        }
    }

    #[test]
    fn the_constants_match_source() {
        assert_eq!(STATE_FILE_NAME, "web-push.json");
        assert_eq!(DEFAULT_VAPID_SUBJECT, "https://github.com/agegr/pi-web");
        assert_eq!(VAPID_SUBJECT_ENV, "PI_WEB_PUSH_SUBJECT");
        assert_eq!(PUSH_TTL_SECONDS, 2_419_200);
        assert_eq!(PUSH_URGENCY, "high");
        assert_eq!(MAX_PUSH_BODY_CHARS, 160);
        assert_eq!(GONE_STATUSES, [404, 410]);
        assert_eq!(KIND_TURN_COMPLETE, "turnComplete");
        assert_eq!(KIND_NEEDS_INPUT, "needsInput");
        assert_eq!(TEXT_SESSION_COMPLETE, "i18n.sessionComplete");
        assert_eq!(TEXT_TASK_FINISHED, "i18n.taskFinished");
        assert_eq!(TEXT_ATTENTION_NEEDED, "i18n.attentionNeeded");
        assert_eq!(TEXT_EXTENSION_INPUT_NEEDED, "i18n.extensionInputNeeded");
        assert_eq!(SESSION_COMPLETE_TAG_PREFIX, "pi-session-complete:");
        assert_eq!(EXTENSION_UI_TAG_PREFIX, "pi-extension-ui:");
    }

    #[test]
    fn the_subject_defaults_and_trims() {
        assert_eq!(vapid_subject(None), DEFAULT_VAPID_SUBJECT);
        assert_eq!(vapid_subject(Some("  ")), DEFAULT_VAPID_SUBJECT);
        assert_eq!(
            vapid_subject(Some(" mailto:me@example.com ")),
            "mailto:me@example.com"
        );
    }

    #[test]
    fn the_state_path_and_status_code_match_source() {
        assert_eq!(state_file_path("/home/me/.pi"), "/home/me/.pi/web-push.json");
        assert_eq!(state_file_path("/home/me/.pi/"), "/home/me/.pi/web-push.json");
        assert_eq!(push_status_code(Some(404.0)), Some(404.0));
        assert_eq!(push_status_code(None), None);
        // `typeof === "number"` accepts any non-NaN number; comparisons only
        // match exact 404/410.
        assert_eq!(push_status_code(Some(404.5)), Some(404.5));
        assert_eq!(push_status_code(Some(-1.0)), Some(-1.0));
        assert_eq!(push_status_code(Some(f64::NAN)), None);
        assert!(!prunes_status_number(Some(404.5)));
        assert!(prunes_status_number(Some(410.0)));
    }

    #[test]
    fn the_kind_switches_only_opt_out_on_false() {
        // A record from before the switches gets both.
        let record = subscription("https://push/1", "en");
        assert!(subscription_wants(&record, KIND_TURN_COMPLETE));
        assert!(subscription_wants(&record, KIND_NEEDS_INPUT));
        // An explicit false opts out of that kind only.
        let mut record = subscription("https://push/1", "en");
        record.turn_complete = Some(false);
        assert!(!subscription_wants(&record, KIND_TURN_COMPLETE));
        assert!(subscription_wants(&record, KIND_NEEDS_INPUT));
        // An explicit true keeps it on.
        let mut record = subscription("https://push/1", "en");
        record.needs_input = Some(true);
        assert!(subscription_wants(&record, KIND_NEEDS_INPUT));
    }

    #[test]
    fn the_locale_text_falls_back_to_english() {
        let lookup = |locale: &str, key: &str| {
            (locale == "de" && key == "i18n.sessionComplete")
                .then(|| "Sitzung abgeschlossen".to_string())
        };
        let english = |key: &str| match key {
            "i18n.sessionComplete" => "Session complete".to_string(),
            "i18n.taskFinished" => "Task finished".to_string(),
            _ => key.to_string(),
        };
        assert_eq!(
            locale_text("de", "sessionComplete", lookup, english),
            "Sitzung abgeschlossen"
        );
        // An unknown locale falls back to English.
        assert_eq!(
            locale_text("fr", "sessionComplete", lookup, english),
            "Session complete"
        );
    }

    #[test]
    fn the_complete_payload_matches_source() {
        let lookup = |_: &str, _: &str| None;
        let english = |key: &str| match key {
            "i18n.sessionComplete" => "Session complete".to_string(),
            "i18n.taskFinished" => "Task finished".to_string(),
            _ => key.to_string(),
        };
        // No session name: the locale title.
        let payload = session_complete_payload("s1", None, "en", lookup, english);
        assert_eq!(payload.title, "Session complete");
        assert_eq!(payload.body, "Task finished");
        assert_eq!(payload.url, "/?session=s1");
        assert_eq!(payload.tag, "pi-session-complete:s1");
        assert!(payload.renotify);
        // With a name, the name titles it.
        let payload = session_complete_payload("s 1", Some("Deploy"), "en", lookup, english);
        assert_eq!(payload.title, "Deploy");
        assert_eq!(payload.url, "/?session=s%201");
    }

    #[test]
    fn the_waiting_payload_matches_source() {
        let lookup = |_: &str, _: &str| None;
        let english = |key: &str| match key {
            "i18n.attentionNeeded" => "Pi needs your attention".to_string(),
            "i18n.extensionInputNeeded" => {
                "An extension is waiting for your input.".to_string()
            }
            _ => key.to_string(),
        };
        // A dialog message: the trimmed message is the body.
        let payload = session_waiting_payload(
            "s1",
            None,
            "r1",
            "  Which branch?  ",
            "en",
            lookup,
            english,
        );
        assert_eq!(payload.title, "Pi needs your attention");
        assert_eq!(payload.body, "Which branch?");
        assert_eq!(payload.tag, "pi-extension-ui:r1");
        assert!(!payload.renotify);
        // An empty message: the fallback body.
        let payload = session_waiting_payload("s1", Some("Deploy"), "r1", "   ", "en", lookup, english);
        assert_eq!(payload.title, "Deploy");
        assert_eq!(
            payload.body,
            "An extension is waiting for your input."
        );
        // A long message is cut at 160 characters.
        let long = "x".repeat(200);
        let payload = session_waiting_payload("s1", None, "r1", &long, "en", lookup, english);
        assert_eq!(payload.body.chars().count(), 160);
    }

    #[test]
    fn the_payload_json_matches_source() {
        let payload = PushPayload {
            title: "T".into(),
            body: "B".into(),
            url: "/?session=s1".into(),
            tag: "pi-session-complete:s1".into(),
            renotify: true,
        };
        assert_eq!(
            payload.to_json(),
            "{\"title\":\"T\",\"body\":\"B\",\"url\":\"/?session=s1\",\"tag\":\"pi-session-complete:s1\"}"
        );
        let payload = PushPayload {
            renotify: false,
            ..payload
        };
        assert_eq!(
            payload.to_json(),
            "{\"title\":\"T\",\"body\":\"B\",\"url\":\"/?session=s1\",\"tag\":\"pi-session-complete:s1\",\"renotify\":false}"
        );
    }

    #[test]
    fn the_initial_state_needs_both_keys() {
        let loaded = state(vec![subscription("https://push/1", "en")]);
        // A valid loaded state is kept.
        let initial = initial_state(Some(loaded.clone()), || panic!("no generation needed"));
        assert_eq!(initial, loaded);
        // Missing keys: a new pair and no subscriptions.
        let mut broken = loaded.clone();
        broken.vapid_keys.private_key = String::new();
        let initial = initial_state(Some(broken), || VapidKeys {
            public_key: "newpub".into(),
            private_key: "newpriv".into(),
        });
        assert_eq!(initial.vapid_keys.public_key, "newpub");
        assert!(initial.subscriptions.is_empty());
        // No loaded state at all: also fresh.
        let initial = initial_state(None, || VapidKeys {
            public_key: "newpub".into(),
            private_key: "newpriv".into(),
        });
        assert_eq!(initial.vapid_keys.private_key, "newpriv");
    }

    #[test]
    fn the_subscription_list_operations_match_source() {
        let mut current = state(vec![
            subscription("https://push/1", "en"),
            subscription("https://push/2", "en"),
        ]);
        // Adding an endpoint already on record moves it to the end.
        let mut updated = subscription("https://push/1", "de");
        updated.turn_complete = Some(false);
        add_subscription(&mut current, updated.clone());
        assert_eq!(current.subscriptions.len(), 2);
        assert_eq!(current.subscriptions[0].endpoint, "https://push/2");
        assert_eq!(current.subscriptions[1], updated);
        // Removing an endpoint drops it; a missing one changes nothing.
        assert!(remove_subscription(&mut current, "https://push/2"));
        assert_eq!(current.subscriptions.len(), 1);
        assert!(!remove_subscription(&mut current, "https://push/none"));
        assert_eq!(current.subscriptions.len(), 1);
    }

    #[test]
    fn the_send_targets_and_prune_rule_match_source() {
        let mut opted_out = subscription("https://push/2", "en");
        opted_out.turn_complete = Some(false);
        let current = state(vec![subscription("https://push/1", "en"), opted_out]);
        // The complete kind skips the opted-out subscription.
        let targets = send_targets(&current, KIND_TURN_COMPLETE);
        assert_eq!(targets.len(), 1);
        assert_eq!(targets[0].endpoint, "https://push/1");
        // The input kind sends to both.
        assert_eq!(send_targets(&current, KIND_NEEDS_INPUT).len(), 2);
        // 404 and 410 prune; anything else keeps the subscription.
        assert!(prunes_subscription(Some(404)));
        assert!(prunes_subscription(Some(410)));
        assert!(!prunes_subscription(Some(500)));
        assert!(!prunes_subscription(None));
    }
}

#[cfg(test)]
mod web_push_depth_tests {
    use super::*;

    fn subscription(endpoint: &str, locale: &str) -> PushSubscriptionRecord {
        PushSubscriptionRecord {
            endpoint: endpoint.to_string(),
            p256dh: "p".into(),
            auth: "a".into(),
            locale: locale.to_string(),
            turn_complete: None,
            needs_input: None,
        }
    }

    fn state(subscriptions: Vec<PushSubscriptionRecord>) -> PushState {
        PushState {
            vapid_keys: VapidKeys { public_key: "pub".into(), private_key: "priv".into() },
            subscriptions,
        }
    }

    #[test]
    fn state_path_handles_empty_root_and_trailing_slashes() {
        assert_eq!(state_file_path(""), "web-push.json");
        assert_eq!(state_file_path("/"), "/web-push.json");
        assert_eq!(state_file_path("///"), "/web-push.json");
        assert_eq!(state_file_path("/agent//"), "/agent/web-push.json");
    }

    #[test]
    fn waiting_body_uses_utf16_slice_without_splitting_a_surrogate() {
        // 159 ASCII + emoji (2 units) = 161 units: cutting at 160 would split
        // the surrogate, so the emoji is dropped whole and the body is 159.
        let message = format!("{}😀", "a".repeat(159));
        let payload = session_waiting_payload(
            "s1",
            None,
            "r1",
            &message,
            "en",
            |_, _| None,
            |key| key.to_string(),
        );
        assert_eq!(payload.body, "a".repeat(159));
        // 158 ASCII + emoji = 160 units exactly: kept whole.
        let exact = format!("{}😀", "a".repeat(158));
        let payload = session_waiting_payload(
            "s1",
            None,
            "r1",
            &exact,
            "en",
            |_, _| None,
            |key| key.to_string(),
        );
        assert_eq!(payload.body, exact);
        assert_eq!(slice_text_utf16("a😀b", 0, 2), "a");
        assert_eq!(slice_text_utf16("a😀b", 0, 3), "a😀");
    }

    #[test]
    fn send_all_sends_wants_in_order_prunes_gone_and_saves_once() {
        let mut first = subscription("https://push/1", "en");
        first.turn_complete = Some(false);
        let mut current = state(vec![
            first,
            subscription("https://push/2", "de"),
            subscription("https://push/3", "fr"),
        ]);
        let mut sent: Vec<(String, String)> = Vec::new();
        let mut saves = 0;
        let outcome = send_all(
            &mut current,
            KIND_TURN_COMPLETE,
            |locale| PushPayload {
                title: locale.to_string(),
                body: "b".into(),
                url: "/?session=s1".into(),
                tag: "t".into(),
                renotify: true,
            },
            |sub, payload| {
                sent.push((sub.endpoint.clone(), payload.to_string()));
                match sub.endpoint.as_str() {
                    "https://push/2" => Err(Some(410.0)),
                    "https://push/3" => Err(Some(500.0)),
                    _ => Ok(()),
                }
            },
            |_| saves += 1,
        );
        assert_eq!(outcome.attempted, 2);
        assert_eq!(outcome.pruned, vec!["https://push/2".to_string()]);
        assert!(outcome.saved);
        assert_eq!(saves, 1);
        // The opted-out subscription was never sent to.
        assert_eq!(sent.len(), 2);
        assert!(sent[0].1.contains("\"title\":\"de\""));
        // 500 keeps the subscription; 410 removed only endpoint 2.
        let endpoints: Vec<&str> = current.subscriptions.iter().map(|s| s.endpoint.as_str()).collect();
        assert_eq!(endpoints, vec!["https://push/1", "https://push/3"]);
    }

    #[test]
    fn payload_json_escapes_controls_and_renotify_shape() {
        let payload = PushPayload {
            title: "a\u{0008}\u{0001}".into(),
            body: "b\"c".into(),
            url: "/?session=s1".into(),
            tag: "t".into(),
            renotify: false,
        };
        assert_eq!(
            payload.to_json(),
            "{\"title\":\"a\\b\\u0001\",\"body\":\"b\\\"c\",\"url\":\"/?session=s1\",\"tag\":\"t\",\"renotify\":false}"
        );
        // An empty session name is kept (nullish coalescing, not truthiness).
        let payload = session_complete_payload(
            "s1",
            Some(""),
            "en",
            |_, _| None,
            |key| key.to_string(),
        );
        assert_eq!(payload.title, "");
    }

    #[test]
    fn initial_state_requires_non_empty_keys_and_resets_subscriptions() {
        let loaded = state(vec![subscription("https://push/1", "en")]);
        let mut empty_public = loaded.clone();
        empty_public.vapid_keys.public_key = String::new();
        let initial = initial_state(Some(empty_public), || VapidKeys {
            public_key: "new".into(),
            private_key: "newp".into(),
        });
        assert_eq!(initial.vapid_keys.public_key, "new");
        assert!(initial.subscriptions.is_empty());
        // `null` loaded state also generates.
        let initial = initial_state(None, || VapidKeys {
            public_key: "p".into(),
            private_key: "s".into(),
        });
        assert_eq!(initial.subscriptions.len(), 0);
    }
}
