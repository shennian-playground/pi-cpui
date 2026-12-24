//! Translated from pi-web hooks/useTheme.ts, function by function:
//! `STORAGE_KEY = "pi-theme"`, `SERVER_SNAPSHOT = { preference: "auto", theme:
//! "light" }`, `getSystemTheme` (`matchMedia("(prefers-color-scheme: dark)")`,
//! light on the server), `readStoredPreference` (the stored value when
//! `isThemePreference` accepts it, a storage throw or junk is `"auto"`),
//! `resolveTheme` (`"auto"` follows the system, else the preference itself),
//! `applyDomTheme` (no-op when the root's `dataset.theme` already matches;
//! adds `theme-switching`, sets `dataset.theme`, toggles the `dark` class by
//! `isDarkTheme(theme)`, then removes `theme-switching` two animation frames
//! later), `ensureState` (the server snapshot on the server; otherwise the
//! lazily built state: read the preference, resolve, apply, cache),
//! `setThemeState` (apply, optionally persist, cache, emit),
//! `syncAutoThemeFromSystem` (only while the preference is `"auto"`, and only
//! when the system's answer changed, with `persist: false`),
//! `ensureSystemListener` (the `matchMedia` change listener plus a window
//! `focus` and a `visibilitychange` resync — "some browsers delay or miss
//! scheme events while backgrounded"; installed once) and `useTheme`'s
//! `setThemePreference` (a no-op for the same preference; otherwise apply,
//! with a `document.startViewTransition` circle reveal from the toggle's
//! origin — `x = origin?.x ?? innerWidth / 2`, `y = origin?.y ?? innerHeight /
//! 2`, `endRadius = Math.hypot(Math.max(x, innerWidth - x), Math.max(y,
//! innerHeight - y))`, `duration: 450`,
//! `easing: "cubic-bezier(0.22, 0.61, 0.36, 1)"`,
//! `pseudoElement: "::view-transition-new(root)"` — when the API exists and
//! motion is not reduced, else applying at once).
//!
//! TODO(untranslated): `document.documentElement.dataset`/`classList`,
//! `requestAnimationFrame`, `document.startViewTransition`, `Element.animate`,
//! `matchMedia` and `localStorage` — DOM; the state, the transition numbers,
//! the easing, the class names and every guard are below.
//! TODO(untranslated): `useSyncExternalStore`/`useCallback` and the module
//! `listeners` set — React; the store is `ThemeStore`.
//! Integration: `isDarkTheme`, `isThemePreference`, `ThemePreference` and
//! `ResolvedTheme` live in lib/theme.ts (another line); the two themes are
//! the strings `"light"` and `"dark"` and the preferences add `"auto"`.

pub const MODULE: &str = "hooks/useTheme.ts";

pub const THEME_STORAGE_KEY: &str = "pi-theme";
pub const THEME_AUTO: &str = "auto";
pub const THEME_LIGHT: &str = "light";
pub const THEME_DARK: &str = "dark";
/// The media query `getSystemTheme` asks.
pub const PREFERS_DARK_QUERY: &str = "(prefers-color-scheme: dark)";
/// The reduced-motion query the transition checks.
pub const PREFERS_REDUCED_MOTION_QUERY: &str = "(prefers-reduced-motion: reduce)";
/// The class that fades control colors out while the theme changes.
pub const THEME_SWITCHING_CLASS: &str = "theme-switching";
/// The root's class for a dark theme.
pub const THEME_DARK_CLASS: &str = "dark";
/// The `dataset.theme` attribute name.
pub const THEME_DATASET_KEY: &str = "theme";
/// The view transition's numbers and names.
pub const THEME_TRANSITION_DURATION_MS: u64 = 450;
pub const THEME_TRANSITION_EASING: &str = "cubic-bezier(0.22, 0.61, 0.36, 1)";
pub const THEME_TRANSITION_PSEUDO_ELEMENT: &str = "::view-transition-new(root)";
/// The two window events that resync the system theme.
pub const THEME_SYNC_FOCUS_EVENT: &str = "focus";
pub const THEME_SYNC_VISIBILITY_EVENT: &str = "visibilitychange";

/// The server snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemeState {
    pub preference: String,
    pub theme: String,
}

impl Default for ThemeState {
    fn default() -> Self {
        Self {
            preference: THEME_AUTO.to_string(),
            theme: THEME_LIGHT.to_string(),
        }
    }
}

/// `isThemePreference`: the three accepted preferences.
pub fn is_theme_preference(value: Option<&str>) -> bool {
    matches!(value, Some(THEME_AUTO) | Some(THEME_LIGHT) | Some(THEME_DARK))
}

/// `isDarkTheme`: only `"dark"` is dark.
pub fn is_dark_theme(theme: &str) -> bool {
    theme == THEME_DARK
}

/// `readStoredPreference`: an accepted stored value, else `"auto"`; a missing
/// key or a storage throw is the same `"auto"`.
pub fn read_stored_preference(stored: Option<&str>) -> String {
    if is_theme_preference(stored) {
        stored.expect("checked").to_string()
    } else {
        THEME_AUTO.to_string()
    }
}

/// `getSystemTheme`: dark only when the media query matches.
pub fn get_system_theme(system_prefers_dark: bool) -> String {
    if system_prefers_dark {
        THEME_DARK.to_string()
    } else {
        THEME_LIGHT.to_string()
    }
}

/// `resolveTheme`: `"auto"` follows the system, anything else is itself.
pub fn resolve_theme(preference: &str, system_prefers_dark: bool) -> String {
    if preference == THEME_AUTO {
        get_system_theme(system_prefers_dark)
    } else {
        preference.to_string()
    }
}

/// `applyDomTheme`'s early return: the same theme is written once.
pub fn apply_dom_theme_changed(current_dataset_theme: Option<&str>, theme: &str) -> bool {
    current_dataset_theme != Some(theme)
}

/// What `applyDomTheme` does to the root: the class list and the dataset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DomThemeWrite {
    pub add_switching_class: bool,
    pub dataset_theme: String,
    pub dark_class: bool,
    /// Whether a two-frame removal of `theme-switching` is scheduled.
    pub remove_switching_after_frames: u8,
}

pub fn dom_theme_write(theme: &str) -> DomThemeWrite {
    DomThemeWrite {
        add_switching_class: true,
        dataset_theme: theme.to_string(),
        dark_class: is_dark_theme(theme),
        remove_switching_after_frames: 2,
    }
}

/// `applyDomTheme`'s complete guard: an equal dataset theme does nothing at
/// all (no class, no frames scheduled); otherwise the full write.
pub fn apply_dom_theme_write(current_dataset_theme: Option<&str>, theme: &str) -> Option<DomThemeWrite> {
    if apply_dom_theme_changed(current_dataset_theme, theme) {
        Some(dom_theme_write(theme))
    } else {
        None
    }
}

/// The three listeners `ensureSystemListener` registers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeSystemEvent {
    /// `matchMedia("(prefers-color-scheme: dark)").addEventListener("change", …)`
    MediaChange,
    /// `window.addEventListener("focus", …)`
    Focus,
    /// `document.addEventListener("visibilitychange", …)`
    Visibility { visible: bool },
}

/// The visibilitychange listener only resyncs when the document is visible;
/// the media change and focus listeners always resync.
pub fn theme_system_event_syncs(event: ThemeSystemEvent) -> bool {
    match event {
        ThemeSystemEvent::MediaChange | ThemeSystemEvent::Focus => true,
        ThemeSystemEvent::Visibility { visible } => visible,
    }
}

/// The view-transition circle: the two clip-path stops the animate call uses.
pub fn transition_clip_paths(x: f64, y: f64, end_radius: f64) -> [String; 2] {
    [
        format!("circle(0px at {x}px {y}px)"),
        format!("circle({end_radius}px at {x}px {y}px)"),
    ]
}

/// The origin: the toggle's point, or the window's centre.
pub fn transition_origin(origin: Option<(f64, f64)>, inner_width: f64, inner_height: f64) -> (f64, f64) {
    origin.unwrap_or((inner_width / 2.0, inner_height / 2.0))
}

/// `endRadius = Math.hypot(Math.max(x, innerWidth - x), Math.max(y, innerHeight -
/// y))`.
pub fn transition_end_radius(x: f64, y: f64, inner_width: f64, inner_height: f64) -> f64 {
    let dx = x.max(inner_width - x);
    let dy = y.max(inner_height - y);
    (dx * dx + dy * dy).sqrt()
}

/// Whether `setThemePreference` runs the view transition: the API exists and
/// motion is not reduced.
pub fn should_use_view_transition(supports_view_transition: bool, reduce_motion: bool) -> bool {
    supports_view_transition && !reduce_motion
}

/// `setThemePreference`'s guard: the same preference does nothing.
pub fn theme_preference_changes(current: &str, next: &str) -> bool {
    current != next
}

/// `syncAutoThemeFromSystem`: only while `"auto"`, and only on a real change.
pub fn sync_auto_theme(
    preference: &str,
    current_theme: &str,
    system_prefers_dark: bool,
) -> Option<String> {
    if preference != THEME_AUTO {
        return None;
    }
    let theme = get_system_theme(system_prefers_dark);
    if theme == current_theme {
        return None;
    }
    Some(theme)
}

/// The store: the lazy state, the listener count, whether the system listener
/// is installed, and the record of the resyncs and transitions.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ThemeStore {
    pub state: Option<ThemeState>,
    pub listeners: usize,
    pub system_listening: bool,
    pub writes: Vec<String>,
    pub persisted: Vec<String>,
    pub resyncs: u64,
    /// How many listener callbacks `set_theme_state` has invoked (`emit`).
    pub emits: u64,
}

impl ThemeStore {
    /// `ensureState` (`on_server`: the server snapshot, nothing built).
    pub fn ensure_state(
        &mut self,
        on_server: bool,
        stored: Option<&str>,
        system_prefers_dark: bool,
    ) -> ThemeState {
        if on_server {
            return ThemeState::default();
        }
        if let Some(state) = &self.state {
            return state.clone();
        }
        let preference = read_stored_preference(stored);
        let theme = resolve_theme(&preference, system_prefers_dark);
        if apply_dom_theme_changed(self.writes.last().map(|s| s.as_str()), &theme) {
            self.writes.push(theme.clone());
        }
        let state = ThemeState { preference, theme };
        self.state = Some(state.clone());
        state
    }

    /// `setThemeState(preference, theme, persist)`.
    pub fn set_theme_state(&mut self, preference: &str, theme: &str, persist: bool) {
        if apply_dom_theme_changed(self.writes.last().map(|s| s.as_str()), theme) {
            self.writes.push(theme.to_string());
        }
        if persist {
            self.persisted.push(preference.to_string());
        }
        self.state = Some(ThemeState {
            preference: preference.to_string(),
            theme: theme.to_string(),
        });
        self.emits += self.listeners as u64;
    }

    /// One system listener event: resync automatically when the event is one
    /// that runs `syncAutoThemeFromSystem`.
    pub fn handle_system_event(
        &mut self,
        event: ThemeSystemEvent,
        system_prefers_dark: bool,
    ) -> Option<String> {
        if !theme_system_event_syncs(event) {
            return None;
        }
        self.sync_auto(system_prefers_dark)
    }

    /// `syncAutoThemeFromSystem`.
    pub fn sync_auto(&mut self, system_prefers_dark: bool) -> Option<String> {
        let current = self.ensure_state(false, None, system_prefers_dark);
        let next = sync_auto_theme(&current.preference, &current.theme, system_prefers_dark)?;
        self.resyncs += 1;
        self.set_theme_state(THEME_AUTO, &next, false);
        Some(next)
    }

    /// `subscribe`: add the listener, ensure the state and the system
    /// listener, and resync once.
    pub fn subscribe(&mut self, stored: Option<&str>, system_prefers_dark: bool) -> bool {
        let first = self.listeners == 0;
        self.listeners += 1;
        self.ensure_state(false, stored, system_prefers_dark);
        let installed = !self.system_listening;
        self.system_listening = true;
        self.sync_auto(system_prefers_dark);
        let _ = first;
        installed
    }

    pub fn unsubscribe(&mut self) {
        self.listeners = self.listeners.saturating_sub(1);
    }

    /// `setThemePreference`: a no-op for the same preference; otherwise the
    /// theme resolves and is applied (persisting the preference).
    pub fn set_preference(
        &mut self,
        next_preference: &str,
        system_prefers_dark: bool,
        transition: bool,
    ) -> Option<ThemeTransition> {
        let current = self.ensure_state(false, None, system_prefers_dark);
        let next_theme = resolve_theme(next_preference, system_prefers_dark);
        // `if (current.preference === nextPreference) return;` — the same
        // preference is a no-op even if the system's answer moved meanwhile.
        if !theme_preference_changes(&current.preference, next_preference) {
            return None;
        }
        self.set_theme_state(next_preference, &next_theme, true);
        if transition {
            Some(ThemeTransition {
                duration_ms: THEME_TRANSITION_DURATION_MS,
                easing: THEME_TRANSITION_EASING,
                pseudo_element: THEME_TRANSITION_PSEUDO_ELEMENT,
            })
        } else {
            None
        }
    }
}

/// The view transition `setThemePreference` starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemeTransition {
    pub duration_ms: u64,
    pub easing: &'static str,
    pub pseudo_element: &'static str,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_match_source() {
        assert_eq!(THEME_STORAGE_KEY, "pi-theme");
        assert_eq!(PREFERS_DARK_QUERY, "(prefers-color-scheme: dark)");
        assert_eq!(PREFERS_REDUCED_MOTION_QUERY, "(prefers-reduced-motion: reduce)");
        assert_eq!(THEME_SWITCHING_CLASS, "theme-switching");
        assert_eq!(THEME_DARK_CLASS, "dark");
        assert_eq!(THEME_TRANSITION_DURATION_MS, 450);
        assert_eq!(THEME_TRANSITION_EASING, "cubic-bezier(0.22, 0.61, 0.36, 1)");
        assert_eq!(
            THEME_TRANSITION_PSEUDO_ELEMENT,
            "::view-transition-new(root)"
        );
        assert_eq!(ThemeState::default(), ThemeState {
            preference: "auto".into(),
            theme: "light".into()
        });
    }

    #[test]
    fn preferences_and_resolution_match_source() {
        assert!(is_theme_preference(Some("auto")));
        assert!(is_theme_preference(Some("light")));
        assert!(is_theme_preference(Some("dark")));
        assert!(!is_theme_preference(Some("solarized")));
        assert!(!is_theme_preference(None));
        assert_eq!(read_stored_preference(Some("dark")), "dark");
        assert_eq!(read_stored_preference(Some("junk")), "auto");
        assert_eq!(read_stored_preference(None), "auto");
        assert_eq!(resolve_theme("auto", true), "dark");
        assert_eq!(resolve_theme("auto", false), "light");
        assert_eq!(resolve_theme("light", true), "light");
        assert!(is_dark_theme("dark"));
        assert!(!is_dark_theme("light"));
    }

    #[test]
    fn the_dom_write_and_the_circle_match_source() {
        assert!(apply_dom_theme_changed(None, "dark"));
        assert!(!apply_dom_theme_changed(Some("dark"), "dark"));
        assert_eq!(
            dom_theme_write("dark"),
            DomThemeWrite {
                add_switching_class: true,
                dataset_theme: "dark".into(),
                dark_class: true,
                remove_switching_after_frames: 2
            }
        );
        assert!(!dom_theme_write("light").dark_class);
        assert_eq!(
            transition_clip_paths(100.0, 200.0, 500.0),
            [
                "circle(0px at 100px 200px)".to_string(),
                "circle(500px at 100px 200px)".to_string()
            ]
        );
        assert_eq!(
            transition_origin(None, 800.0, 600.0),
            (400.0, 300.0)
        );
        assert_eq!(transition_origin(Some((10.0, 20.0)), 800.0, 600.0), (10.0, 20.0));
        assert_eq!(transition_end_radius(0.0, 0.0, 800.0, 600.0), 1000.0);
        assert_eq!(transition_end_radius(400.0, 300.0, 800.0, 600.0), 500.0);
    }
}

#[cfg(test)]
mod use_theme_extra_tests {
    use super::*;

    #[test]
    fn the_transition_needs_the_api_and_no_reduced_motion() {
        assert!(should_use_view_transition(true, false));
        assert!(!should_use_view_transition(true, true));
        assert!(!should_use_view_transition(false, false));
        assert!(!should_use_view_transition(false, true));
    }

    #[test]
    fn the_store_builds_its_state_once() {
        let mut store = ThemeStore::default();
        // The server never builds anything.
        assert_eq!(store.ensure_state(true, Some("dark"), true), ThemeState::default());
        assert!(store.state.is_none());
        // The first client read resolves and applies.
        assert_eq!(
            store.ensure_state(false, Some("dark"), false),
            ThemeState {
                preference: "dark".into(),
                theme: "dark".into()
            }
        );
        assert_eq!(store.writes, vec!["dark".to_string()]);
        // A later read ignores storage and the system.
        assert_eq!(
            store.ensure_state(false, Some("light"), true),
            ThemeState {
                preference: "dark".into(),
                theme: "dark".into()
            }
        );
        assert_eq!(store.writes.len(), 1);
    }

    #[test]
    fn auto_follows_the_system_on_resync_only() {
        let mut store = ThemeStore::default();
        store.ensure_state(false, Some("auto"), false);
        assert_eq!(store.state.as_ref().unwrap().theme, "light");
        assert_eq!(store.sync_auto(true), Some("dark".to_string()));
        assert_eq!(store.state.as_ref().unwrap().theme, "dark");
        // Persist is false on a resync.
        assert!(store.persisted.is_empty());
        // The same system answer changes nothing.
        assert_eq!(store.sync_auto(true), None);
        assert_eq!(store.resyncs, 1);

        // A fixed preference never follows the system.
        let mut fixed = ThemeStore::default();
        fixed.ensure_state(false, Some("light"), false);
        assert_eq!(fixed.sync_auto(true), None);
        assert_eq!(fixed.state.as_ref().unwrap().theme, "light");
    }

    #[test]
    fn setting_a_preference_persists_and_resolves() {
        let mut store = ThemeStore::default();
        store.ensure_state(false, Some("light"), true);
        // Grant the transition.
        let transition = store.set_preference("dark", true, true).unwrap();
        assert_eq!(transition.duration_ms, 450);
        assert_eq!(transition.pseudo_element, "::view-transition-new(root)");
        assert_eq!(
            store.state.as_ref().unwrap().theme,
            "dark"
        );
        assert_eq!(store.persisted, vec!["dark".to_string()]);

        // The same preference is a no-op.
        assert!(store.set_preference("dark", true, true).is_none());
        // Setting "auto" resolves against the system.
        store.set_preference("auto", true, false);
        assert_eq!(store.state.as_ref().unwrap().theme, "dark");
        // Already "auto": setThemePreference returns early; a changed system
        // answer arrives through the system listener's resync, not this call.
        assert!(store.set_preference("auto", false, false).is_none());
        assert_eq!(store.state.as_ref().unwrap().theme, "dark");
        assert_eq!(store.sync_auto(false), Some("light".to_string()));
        assert_eq!(store.state.as_ref().unwrap().theme, "light");
    }

    #[test]
    fn subscribing_installs_the_system_listener_once() {
        let mut store = ThemeStore::default();
        assert!(store.subscribe(Some("auto"), false));
        assert_eq!(store.listeners, 1);
        assert!(store.system_listening);
        assert_eq!(store.resyncs, 0);
        // A second subscriber neither reinstalls nor resyncs needlessly.
        assert!(!store.subscribe(Some("auto"), false));
        assert_eq!(store.listeners, 2);
        store.unsubscribe();
        store.unsubscribe();
        assert_eq!(store.listeners, 0);
        // The system listener stays installed for the next subscriber.
        assert!(!store.subscribe(Some("auto"), false));
    }

    #[test]
    fn a_subscriber_catches_up_on_the_systems_answer() {
        let mut store = ThemeStore {
            state: Some(ThemeState {
                preference: "auto".into(),
                theme: "light".into(),
            }),
            ..Default::default()
        };
        store.subscribe(Some("auto"), true);
        assert_eq!(store.state.as_ref().unwrap().theme, "dark");
        assert_eq!(store.resyncs, 1);
    }
}

#[cfg(test)]
mod use_theme_depth_tests {
    use super::*;

    #[test]
    fn dom_write_skips_equal_theme_and_emits_on_state_changes() {
        assert_eq!(apply_dom_theme_write(Some("dark"), "dark"), None);
        let write = apply_dom_theme_write(Some("light"), "dark").unwrap();
        assert!(write.add_switching_class);
        assert_eq!(write.dataset_theme, "dark");
        assert!(write.dark_class);

        let mut store = ThemeStore::default();
        store.subscribe(Some("light"), false);
        assert_eq!(store.emits, 0);
        store.set_theme_state("dark", "dark", true);
        assert_eq!(store.emits, 1);
        // The same theme still stores/emits but does not write the DOM again.
        store.set_theme_state("dark", "dark", false);
        assert_eq!(store.emits, 2);
        assert_eq!(store.writes, vec!["light".to_string(), "dark".to_string()]);
    }

    #[test]
    fn system_events_only_resync_when_the_source_does() {
        assert!(theme_system_event_syncs(ThemeSystemEvent::MediaChange));
        assert!(theme_system_event_syncs(ThemeSystemEvent::Focus));
        assert!(theme_system_event_syncs(ThemeSystemEvent::Visibility { visible: true }));
        assert!(!theme_system_event_syncs(ThemeSystemEvent::Visibility { visible: false }));

        let mut store = ThemeStore::default();
        store.subscribe(Some("auto"), false);
        assert_eq!(
            store.handle_system_event(ThemeSystemEvent::Visibility { visible: false }, true),
            None
        );
        assert_eq!(
            store.handle_system_event(ThemeSystemEvent::Focus, true),
            Some("dark".to_string())
        );
        // Persist stays false on a system resync.
        assert!(store.persisted.is_empty());
    }

    #[test]
    fn subscribe_resyncs_starting_state_without_persisting() {
        let mut store = ThemeStore::default();
        assert!(store.subscribe(Some("auto"), true));
        assert_eq!(store.state.as_ref().unwrap().theme, "dark");
        // ensureState already resolved the system answer; syncAuto finds no change.
        assert_eq!(store.resyncs, 0);
        assert!(store.persisted.is_empty());
        // A second subscriber leaves the already-updated state alone.
        assert!(!store.subscribe(Some("auto"), true));
        assert_eq!(store.resyncs, 0);
    }

    #[test]
    fn origin_and_radius_are_clamped_by_window_edges() {
        assert_eq!(transition_origin(Some((0.0, 0.0)), 800.0, 600.0), (0.0, 0.0));
        assert_eq!(transition_end_radius(0.0, 0.0, 800.0, 600.0), 1000.0);
        assert_eq!(transition_end_radius(800.0, 600.0, 800.0, 600.0), 1000.0);
        assert_eq!(transition_end_radius(400.0, 300.0, 800.0, 600.0), 500.0);
    }
}
