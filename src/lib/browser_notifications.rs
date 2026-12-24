//! Translated from pi-web lib/browser-notifications.ts.
//!
//! The decision state machine is translated; the notification transports
//! (`Notification`, `navigator.serviceWorker`) are browser host objects and
//! are represented by small traits so the fallback order stays testable.
//!
//! TODO(untranslated): getBrowserEnvironment — constructing
//! `new Notification(...)` and reading `"serviceWorker" in navigator` is DOM
//! host code. The environment is injected into `show_browser_notification`.

pub const BROWSER_NOTIFICATIONS_MODULE: &str = "browser-notifications";

/// Minimal shape of a window notification (`onclick`, `close`).
pub trait WindowNotificationLike {
    fn set_onclick(&mut self, handler: Box<dyn FnMut()>);
    fn close(&mut self);
}

/// Minimal shape of a service-worker registration (`showNotification`).
pub trait ServiceWorkerRegistrationLike {
    fn show_notification(
        &self,
        title: &str,
        options: &NotificationOptions,
        data: &ServiceWorkerNotificationData,
    ) -> Result<(), ()>;
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NotificationOptions {
    pub body: String,
    /// Present only when a non-empty tag was supplied; together with
    /// `renotify: true` this replaces a previous notification with that tag.
    pub tag: Option<String>,
}

impl NotificationOptions {
    pub fn renotify(&self) -> bool {
        self.tag.is_some()
    }
}

/// `data` passed to `showNotification`: `{ url, shownAt }`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServiceWorkerNotificationData {
    pub url: String,
    pub shown_at: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BrowserNotificationOptions {
    pub title: String,
    pub body: String,
    pub session_url: String,
    pub tag: Option<String>,
}

/// Result of choosing a delivery transport.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotificationDelivery {
    ServiceWorker,
    Window,
    /// Returned when both transports fail/were unavailable.
    Unsupported,
}

/// Lookup result of `navigator.serviceWorker.getRegistration()`; the source
/// distinguishes "API absent" from "API present but no registration".
pub enum RegistrationLookup<'a> {
    Unsupported,
    Missing,
    Found(&'a dyn ServiceWorkerRegistrationLike),
}

pub struct BrowserNotificationEnvironment<'a> {
    pub registration: RegistrationLookup<'a>,
    /// Creates a window notification, or fails where the constructor is not
    /// supported (many mobile browsers).
    pub create_window_notification: Box<
        dyn FnMut(&str, &NotificationOptions) -> Option<Box<dyn WindowNotificationLike>> + 'a,
    >,
}

/// `shouldShowBrowserNotification`: the page is not visible or lacks focus.
pub fn should_show_browser_notification(visibility_state: &str, has_focus: bool) -> bool {
    visibility_state != "visible" || !has_focus
}

/// `claimExtensionAttentionNotification`: claims each blocking request once.
pub fn claim_extension_attention_notification(
    is_blocking: bool,
    request_id: &str,
    notified_request_ids: &mut std::collections::HashSet<String>,
) -> bool {
    if !is_blocking || notified_request_ids.contains(request_id) {
        return false;
    }
    notified_request_ids.insert(request_id.to_string());
    true
}

/// `showBrowserNotification(options, environment)`: try service worker first,
/// fall back to a window notification, else null.
pub fn show_browser_notification(
    options: &BrowserNotificationOptions,
    now: u64,
    on_click: Box<dyn FnMut()>,
    environment: &mut BrowserNotificationEnvironment<'_>,
) -> NotificationDelivery {
    let notification_options = NotificationOptions {
        body: options.body.clone(),
        tag: options.tag.clone().filter(|tag| !tag.is_empty()),
    };

    if let RegistrationLookup::Found(registration) = &environment.registration {
        let data = ServiceWorkerNotificationData {
            url: options.session_url.clone(),
            shown_at: now,
        };
        if registration
            .show_notification(&options.title, &notification_options, &data)
            .is_ok()
        {
            return NotificationDelivery::ServiceWorker;
        }
    }

    let created = (environment.create_window_notification)(&options.title, &notification_options);
    match created {
        Some(mut notification) => {
            // The window notification stays open until clicked; the host's
            // onclick handler must close it before running this callback.
            notification.set_onclick(on_click);
            NotificationDelivery::Window
        }
        None => NotificationDelivery::Unsupported,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    
    #[test]
    fn attention_state_requires_visible_and_focused() {
        assert!(!should_show_browser_notification("visible", true));
        assert!(should_show_browser_notification("visible", false));
        assert!(should_show_browser_notification("hidden", true));
        assert!(should_show_browser_notification("hidden", false));
    }

    #[test]
    fn claim_ignores_non_blocking_and_duplicates() {
        let mut notified = HashSet::new();
        assert!(!claim_extension_attention_notification(false, "a", &mut notified));
        assert!(claim_extension_attention_notification(true, "a", &mut notified));
        assert!(!claim_extension_attention_notification(true, "a", &mut notified));
        assert!(claim_extension_attention_notification(true, "b", &mut notified));
        assert_eq!(notified.len(), 2);
    }

    #[test]
    fn tag_and_renotify_only_when_tag_present() {
        let plain = NotificationOptions { body: "b".into(), tag: None };
        assert!(!plain.renotify());
        let tagged = NotificationOptions { body: "b".into(), tag: Some("t".into()) };
        assert!(tagged.renotify());
    }

    struct FailedRegistration;
    impl ServiceWorkerRegistrationLike for FailedRegistration {
        fn show_notification(&self, _: &str, _: &NotificationOptions, _: &ServiceWorkerNotificationData) -> Result<(), ()> {
            Err(())
        }
    }

    struct OkRegistration;
    impl ServiceWorkerRegistrationLike for OkRegistration {
        fn show_notification(&self, _: &str, _: &NotificationOptions, _: &ServiceWorkerNotificationData) -> Result<(), ()> {
            Ok(())
        }
    }

    struct RecordingNotification;
    impl WindowNotificationLike for RecordingNotification {
        fn set_onclick(&mut self, _handler: Box<dyn FnMut()>) {}
        fn close(&mut self) {}
    }

    fn options() -> BrowserNotificationOptions {
        BrowserNotificationOptions {
            title: "Done".into(),
            body: "Task finished".into(),
            session_url: "/s/1".into(),
            tag: Some("session-1".into()),
        }
    }

    #[test]
    fn service_worker_success_wins() {
        let registration = OkRegistration;
        let mut env = BrowserNotificationEnvironment {
            registration: RegistrationLookup::Found(&registration),
            create_window_notification: Box::new(|_, _| panic!("must not fall back")),
        };
        assert_eq!(show_browser_notification(&options(), 42, Box::new(|| {}), &mut env), NotificationDelivery::ServiceWorker);
    }

    #[test]
    fn failed_service_worker_falls_back_to_window() {
        let registration = FailedRegistration;
        let mut env = BrowserNotificationEnvironment {
            registration: RegistrationLookup::Found(&registration),
            create_window_notification: Box::new(|_, _| Some(Box::new(RecordingNotification))),
        };
        assert_eq!(show_browser_notification(&options(), 42, Box::new(|| {}), &mut env), NotificationDelivery::Window);
    }

    #[test]
    fn unsupported_window_constructor_returns_unsupported() {
        let mut env = BrowserNotificationEnvironment {
            registration: RegistrationLookup::Unsupported,
            create_window_notification: Box::new(|_, _| None),
        };
        assert_eq!(show_browser_notification(&options(), 42, Box::new(|| {}), &mut env), NotificationDelivery::Unsupported);
    }

    #[test]
    fn missing_registration_goes_to_window() {
        let mut env = BrowserNotificationEnvironment {
            registration: RegistrationLookup::Missing,
            create_window_notification: Box::new(|_, _| None),
        };
        assert_eq!(show_browser_notification(&options(), 42, Box::new(|| {}), &mut env), NotificationDelivery::Unsupported);
    }
}
