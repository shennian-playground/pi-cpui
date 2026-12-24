//! Translated from pi-web components/terminal-tab-state.ts (core).

/// `MODULE` mirrors the file's source path.
pub const MODULE: &str = "components/terminal-tab-state.ts";

/// `TERMINAL_TABS_KEY`.
pub const TERMINAL_TABS_KEY: &str = "pi-web:terminal-tabs";

/// One terminal tab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalTab {
    pub id: String,
    pub cwd: String,
    /// Which of its folder's terminals this is, shown as "name (2)" from the
    /// second on. Fixed for the tab's life.
    pub n: u32,
    pub restored: bool,
    /// `"close"` or `"restart"` while the tab is going away.
    pub closing: Option<String>,
}

impl TerminalTab {
    /// A fresh tab.
    pub fn new(id: &str, cwd: &str, n: u32) -> Self {
        TerminalTab {
            id: id.to_string(),
            cwd: cwd.to_string(),
            n,
            restored: false,
            closing: None,
        }
    }
}

/// The restored state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalTabsState {
    pub tabs: Vec<TerminalTab>,
    pub active_id: Option<String>,
    pub open: bool,
}

/// A saved entry as JSON.parse gives it back, every field optional.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SavedTerminalTab {
    pub id: Option<String>,
    pub cwd: Option<String>,
    pub n: Option<f64>,
}

/// The stored value: `{ tabs, activeId, open }`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SavedTerminalTabs {
    pub tabs: Vec<SavedTerminalTab>,
    pub active_id: Option<String>,
    pub open: bool,
}

/// `/^[a-f0-9]{32}$/` — the id a saved tab must carry.
pub fn terminal_id_valid(id: &str) -> bool {
    id.len() == 32
        && id
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// `newTerminalTab(cwd, n = 1)`:
/// `Array.from(crypto.getRandomValues(new Uint8Array(16)), byte =>
/// byte.toString(16).padStart(2, "0")).join("")`.
///
/// TODO(untranslated): `crypto.getRandomValues` — the browser's CSPRNG is not
/// translated here; the id is passed in.
pub fn new_terminal_tab(id: &str, cwd: &str, n: u32) -> TerminalTab {
    TerminalTab::new(id, cwd, n)
}

/// `byte.toString(16).padStart(2, "0")` for all 16 bytes — the id format the
/// generator produces.
pub fn terminal_id_from_bytes(bytes: &[u8; 16]) -> String {
    bytes.iter().map(|byte| format!("{:02x}", byte)).collect()
}

/// `nextTerminalNumber(tabs, cwd)`: the lowest number no open terminal of `cwd`
/// has, so a closed terminal's number is used again.
pub fn next_terminal_number(tabs: &[TerminalTab], cwd: &str) -> u32 {
    let mut n = 1;
    while tabs.iter().any(|tab| tab.cwd == cwd && tab.n == n) {
        n += 1;
    }
    n
}

/// `tab.n > 1 ? `${folderName} (${tab.n})` : folderName`.
pub fn terminal_tab_label(folder_name: &str, n: u32) -> String {
    if n > 1 {
        format!("{} ({})", folder_name, n)
    } else {
        folder_name.to_string()
    }
}

/// `terminalTabLabel(tab, folderName)`.
pub fn terminal_tab_label_of(tab: &TerminalTab, folder_name: &str) -> String {
    terminal_tab_label(folder_name, tab.n)
}

/// `restoreTerminalTabs(raw)`: keep a tab whose id is 32 lowercase hex digits,
/// whose cwd is a non-blank string, and which is not already kept; tabs saved
/// before a folder could have several terminals have no number, so each was its
/// folder's only one (`n: 1`). Restored tabs carry `restored: true`.
pub fn restore_terminal_tabs(saved: Option<&SavedTerminalTabs>) -> TerminalTabsState {
    let saved = match saved {
        Some(saved) => saved,
        None => return terminal_tabs_restore_failed(),
    };
    let mut tabs: Vec<TerminalTab> = Vec::new();
    for tab in &saved.tabs {
        let id = match &tab.id {
            Some(id) if terminal_id_valid(id) => id,
            _ => continue,
        };
        let cwd = match &tab.cwd {
            Some(cwd) if !cwd.trim().is_empty() => cwd,
            _ => continue,
        };
        if tabs.iter().any(|existing| &existing.id == id) {
            continue;
        }
        let n = match tab.n {
            Some(n) if n.is_finite() && n.fract() == 0.0 && n > 0.0 && n <= u32::MAX as f64 => n as u32,
            _ => 1,
        };
        tabs.push(TerminalTab {
            id: id.clone(),
            cwd: cwd.clone(),
            n,
            restored: true,
            closing: None,
        });
    }
    let active_id = saved
        .active_id
        .as_ref()
        .filter(|active_id| tabs.iter().any(|tab| &tab.id == *active_id))
        .cloned();
    TerminalTabsState {
        tabs,
        active_id,
        open: saved.open,
    }
}

/// `catch { return { tabs: [], activeId: null, open: false } }`.
pub fn terminal_tabs_restore_failed() -> TerminalTabsState {
    TerminalTabsState {
        tabs: Vec::new(),
        active_id: None,
        open: false,
    }
}

// TODO(untranslated): JSON.parse and localStorage — the browser's storage API is
// not translated here; `restore_terminal_tabs` takes the parsed value.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn module_matches_source() { assert!(MODULE.contains('/')); }
    #[test]
    fn labels() {
        assert_eq!(terminal_tab_label("repo", 1), "repo");
        assert_eq!(terminal_tab_label("repo", 2), "repo (2)");
        assert_eq!(terminal_tab_label_of(&TerminalTab::new("id", "/c", 3), "repo"), "repo (3)");
        assert_eq!(TERMINAL_TABS_KEY, "pi-web:terminal-tabs");
    }
    #[test]
    fn numbering_reuses_the_lowest_free() {
        let tabs = vec![
            TerminalTab::new("a", "/c", 1),
            TerminalTab::new("b", "/c", 3),
            TerminalTab::new("c", "/d", 2),
        ];
        assert_eq!(next_terminal_number(&tabs, "/c"), 2);
        assert_eq!(next_terminal_number(&tabs, "/d"), 1);
        assert_eq!(next_terminal_number(&[], "/c"), 1);
        let full = vec![TerminalTab::new("a", "/c", 1), TerminalTab::new("b", "/c", 2)];
        assert_eq!(next_terminal_number(&full, "/c"), 3);
    }
    #[test]
    fn id_generation_and_validation() {
        assert_eq!(
            terminal_id_from_bytes(&[0x00; 16]),
            "00000000000000000000000000000000"
        );
        assert_eq!(terminal_id_from_bytes(&[0xab; 16]).len(), 32);
        assert!(terminal_id_valid(&terminal_id_from_bytes(&[0xab; 16])));
        assert!(terminal_id_valid(&"0".repeat(32)));
        assert!(!terminal_id_valid(&"A".repeat(32)));
        assert!(!terminal_id_valid(&"a".repeat(31)));
        assert_eq!(new_terminal_tab("id", "/c", 1), TerminalTab::new("id", "/c", 1));
    }
    #[test]
    fn restore_rules() {
        let good = "a".repeat(32);
        let saved = SavedTerminalTabs {
            tabs: vec![
                SavedTerminalTab { id: Some(good.clone()), cwd: Some("/c".into()), n: Some(2.0) },
                // A duplicate id is skipped.
                SavedTerminalTab { id: Some(good.clone()), cwd: Some("/other".into()), n: Some(1.0) },
                // A tab saved before numbers existed.
                SavedTerminalTab { id: Some("b".repeat(32)), cwd: Some("/c".into()), n: None },
                // An invalid id, a blank cwd and an out-of-range number.
                SavedTerminalTab { id: Some("zz".into()), cwd: Some("/c".into()), n: Some(1.0) },
                SavedTerminalTab { id: Some("c".repeat(32)), cwd: Some("  ".into()), n: Some(1.0) },
                SavedTerminalTab { id: Some("d".repeat(32)), cwd: Some("/c".into()), n: Some(0.0) },
            ],
            active_id: Some(good.clone()),
            open: true,
        };
        let restored = restore_terminal_tabs(Some(&saved));
        assert_eq!(restored.tabs.len(), 3);
        assert_eq!(restored.tabs[0].n, 2);
        assert!(restored.tabs[0].restored);
        assert_eq!(restored.tabs[1].n, 1);
        assert_eq!(restored.tabs[2].n, 1);
        assert_eq!(restored.active_id.as_deref(), Some(good.as_str()));
        assert!(restored.open);
    }
    #[test]
    fn restore_without_storage() {
        let restored = restore_terminal_tabs(None);
        assert_eq!(restored, terminal_tabs_restore_failed());
        let saved = SavedTerminalTabs {
            tabs: vec![SavedTerminalTab { id: Some("a".repeat(32)), cwd: Some("/c".into()), n: Some(1.0) }],
            active_id: Some("z".repeat(32)),
            open: false,
        };
        let restored = restore_terminal_tabs(Some(&saved));
        assert_eq!(restored.active_id, None);
        assert!(!restored.open);
    }
}
