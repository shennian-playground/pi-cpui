//! App versions shown in the new-session hero (`web v… → v… · pi v…`),
//! ported from pi-web: NEXT_PUBLIC_APP_VERSION / NEXT_PUBLIC_PI_VERSION are
//! the installed @agegr/pi-web and bundled pi-coding-agent package versions;
//! the `→ vX` is the npm `latest` when it is a newer stable version
//! (lib/app-update.ts, app/api/app-update).

use std::sync::{Mutex, OnceLock};
use std::time::Instant;

fn package_version(path: &str) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    let v: serde_json::Value = serde_json::from_str(&text).ok()?;
    v.get("version")?.as_str().map(|s| s.to_string())
}

fn find_pi_web_package() -> Option<(String, Option<String>)> {
    let candidates = [
        "/usr/local/lib/node_modules/@agegr/pi-web",
        "/usr/lib/node_modules/@agegr/pi-web",
    ];
    for dir in candidates {
        if let Some(app) = package_version(&format!("{dir}/package.json")) {
            let pi = package_version(&format!(
                "{dir}/node_modules/@earendil-works/pi-coding-agent/package.json"
            ));
            return Some((app, pi));
        }
    }
    None
}

/// (web version, pi version) once per process.
pub fn versions() -> &'static (String, String) {
    static V: OnceLock<(String, String)> = OnceLock::new();
    V.get_or_init(|| match find_pi_web_package() {
        Some((app, pi)) => (app, pi.unwrap_or_else(|| "0.0.0".to_string())),
        None => ("0.0.0".to_string(), "0.0.0".to_string()),
    })
}

fn parse_stable(version: &str) -> Option<[u64; 3]> {
    let mut parts = version.split('.');
    let mut out = [0u64; 3];
    for slot in &mut out {
        *slot = parts.next()?.parse().ok()?;
    }
    if parts.next().is_some() {
        return None;
    }
    Some(out)
}

/// `isNewerStableVersion`: both must be x.y.z; a pre-release candidate is
/// never newer.
pub fn is_newer_stable(candidate: &str, current: &str) -> bool {
    let (Some(c), Some(cur)) = (parse_stable(candidate), parse_stable(current)) else {
        return false;
    };
    for i in 0..3 {
        if c[i] != cur[i] {
            return c[i] > cur[i];
        }
    }
    false
}

struct LatestState {
    started: bool,
    started_at: Option<Instant>,
    done: bool,
    value: Option<String>,
}

fn fetch_latest() -> Option<String> {
    let url = "https://registry.npmjs.org/@agegr%2Fpi-web/latest";
    let text = crate::http::get_text(url, 5)?;
    let v: serde_json::Value = serde_json::from_str(&text).ok()?;
    let ver = v.get("version")?.as_str()?.to_string();
    parse_stable(&ver).map(|_| ver)
}

/// The npm `latest` version, fetched once on a background thread. Returns
/// `(cached, pending)` — while pending the caller may keep repainting so the
/// update link appears as soon as the check answers.
pub fn latest_version() -> (Option<String>, bool) {
    static LATEST: OnceLock<Mutex<LatestState>> = OnceLock::new();
    let cell = LATEST.get_or_init(|| {
        Mutex::new(LatestState {
            started: false,
            started_at: None,
            done: false,
            value: None,
        })
    });
    let mut guard = match cell.lock() {
        Ok(g) => g,
        Err(_) => return (None, false),
    };
    if !guard.started {
        guard.started = true;
        guard.started_at = Some(Instant::now());
        drop(guard);
        let _ = std::thread::Builder::new()
            .name("pi-cpui-update-check".into())
            .spawn(|| {
                let latest = fetch_latest();
                if let Some(cell) = LATEST.get() {
                    if let Ok(mut g) = cell.lock() {
                        g.done = true;
                        g.value = latest;
                    }
                }
            });
        return (None, true);
    }
    if guard.done {
        return (guard.value.clone(), false);
    }
    // Keep waiting briefly; after the fetch timeout stop asking for repaints.
    let pending = guard
        .started_at
        .map(|t| t.elapsed().as_secs_f32() < 6.0)
        .unwrap_or(false);
    (None, pending)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newer_stable_rules() {
        assert!(is_newer_stable("0.27.0", "0.22.2"));
        assert!(!is_newer_stable("0.22.2", "0.22.2"));
        assert!(!is_newer_stable("0.22.2-rc.1", "0.22.2"));
        assert!(!is_newer_stable("bad", "0.22.2"));
        assert!(is_newer_stable("1.0.0", "0.99.9"));
    }
}
