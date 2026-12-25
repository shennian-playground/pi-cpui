//! Translated from pi-web components/TurnWrittenFiles.tsx: the empty check, the
//! file name each button shows, and the button's layout.
//!
//! TODO(untranslated): the `<div>`/`<button>` bodies and `getFileIcon(name, 12)`
//! (an SVG icon tree) — the list's data and geometry are below; the elements
//! need a renderer.

use crate::lib::file_paths::get_file_name;

pub const MODULE: &str = "components/TurnWrittenFiles.tsx";

pub const TURN_FILES_PADDING_Y: f32 = 2.0;
pub const TURN_FILES_PADDING_X: f32 = 8.0;
pub const TURN_FILES_FONT_SIZE: f32 = 12.0;
pub const TURN_FILES_RADIUS: f32 = 6.0;
pub const TURN_FILES_GAP: f32 = 6.0;
pub const TURN_FILES_MARGIN_TOP: f32 = 6.0;
pub const TURN_FILES_BUTTON_GAP: f32 = 4.0;
pub const TURN_FILES_ICON_SIZE: f32 = 12.0;
pub const TURN_FILES_LABEL_KEY: &str = "chat.filesWritten";
pub const TURN_FILES_OPEN_KEY: &str = "chat.openWrittenFile";

/// pi-web `lib/turn-written-files.ts` `WrittenFile`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WrittenFile {
    /// Resolved absolute path of a file this turn wrote.
    pub file_path: String,
}

/// `files.length === 0` draws nothing.
pub fn turn_written_files_visible(file_count: usize) -> bool {
    file_count > 0
}

/// The button's text: the file's name, not its path.
pub fn turn_written_file_name(file_path: &str) -> String {
    get_file_name(file_path)
}

/// One button: its name, the tooltip's path and the label's sentence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TurnWrittenFileButton {
    pub file_path: String,
    pub name: String,
    pub label: String,
}

pub fn turn_written_file_button(
    file: &WrittenFile,
    t: &dyn Fn(&str, &[(&str, &str)]) -> String,
) -> TurnWrittenFileButton {
    let name = turn_written_file_name(&file.file_path);
    TurnWrittenFileButton {
        file_path: file.file_path.clone(),
        label: t(TURN_FILES_OPEN_KEY, &[("name", &name)]),
        name,
    }
}

/// Every button, in the order the files came.
pub fn turn_written_file_buttons(
    files: &[WrittenFile],
    t: &dyn Fn(&str, &[(&str, &str)]) -> String,
) -> Vec<TurnWrittenFileButton> {
    files
        .iter()
        .map(|file| turn_written_file_button(file, t))
        .collect()
}

/// The list's accessible name.
pub fn turn_written_files_label(t: &dyn Fn(&str, &[(&str, &str)]) -> String) -> String {
    t(TURN_FILES_LABEL_KEY, &[])
}

/// The button's style: inline flex, a `4px` gap, `2px 8px`, 12px in the
/// monospace face, the plain text colour on a subtle background with a 1px
/// border and a `6px` radius.
pub const TURN_FILES_BACKGROUND: &str = "var(--bg-subtle)";
pub const TURN_FILES_BORDER: &str = "1px solid var(--border)";
pub const TURN_FILES_FONT_FAMILY: &str = "var(--font-mono)";
pub const TURN_FILES_COLOR: &str = "var(--text)";
pub const TURN_FILES_CURSOR: &str = "pointer";
/// The wrapping flex row around the buttons.
pub const TURN_FILES_DISPLAY: &str = "flex";
pub const TURN_FILES_WRAP: &str = "wrap";
pub const TURN_FILES_ALIGN_ITEMS: &str = "center";
/// The button's own layout.
pub const TURN_FILES_BUTTON_DISPLAY: &str = "inline-flex";
pub const TURN_FILES_BUTTON_TYPE: &str = "button";
pub const TURN_FILES_PADDING: &str = "2px 8px";

#[cfg(test)]
mod tests {
    use super::*;

    fn en(key: &str, params: &[(&str, &str)]) -> String {
        let message = crate::lib::lib_i18n_messages_en::message(key).unwrap_or(key);
        crate::lib::lib_i18n_format::interpolate_message(message, params)
    }

    pub(super) fn file(path: &str) -> WrittenFile {
        WrittenFile {
            file_path: path.to_string(),
        }
    }

    #[test]
    fn module_and_numbers_match_source() {
        assert_eq!(TURN_FILES_PADDING_Y, 2.0);
        assert_eq!(TURN_FILES_PADDING_X, 8.0);
        assert_eq!(TURN_FILES_FONT_SIZE, 12.0);
        assert_eq!(TURN_FILES_RADIUS, 6.0);
        assert_eq!(TURN_FILES_GAP, 6.0);
        assert_eq!(TURN_FILES_MARGIN_TOP, 6.0);
        assert_eq!(TURN_FILES_BUTTON_GAP, 4.0);
        assert_eq!(TURN_FILES_ICON_SIZE, 12.0);
        assert_eq!(TURN_FILES_LABEL_KEY, "chat.filesWritten");
        assert_eq!(TURN_FILES_OPEN_KEY, "chat.openWrittenFile");
    }

    #[test]
    fn an_empty_list_draws_nothing() {
        assert!(!turn_written_files_visible(0));
        assert!(turn_written_files_visible(1));
        assert!(turn_written_files_visible(3));
    }

    #[test]
    fn a_button_shows_the_file_name() {
        assert_eq!(turn_written_file_name("/a/b/c.rs"), "c.rs");
        assert_eq!(turn_written_file_name("src/main.rs"), "main.rs");
        assert_eq!(turn_written_file_name("C:\\work\\app.tsx"), "app.tsx");
    }

    #[test]
    fn the_button_carries_the_path_the_name_and_the_label() {
        let button = turn_written_file_button(&file("/work/src/main.rs"), &en);
        assert_eq!(button.name, "main.rs");
        assert_eq!(button.file_path, "/work/src/main.rs");
        assert_eq!(
            button.label,
            en("chat.openWrittenFile", &[("name", "main.rs")])
        );
        assert!(button.label.contains("main.rs"));
    }

    #[test]
    fn every_file_gets_a_button_in_order() {
        let buttons = turn_written_file_buttons(&[file("/a/one.rs"), file("/a/two.ts")], &en);
        assert_eq!(
            buttons
                .iter()
                .map(|button| button.name.as_str())
                .collect::<Vec<_>>(),
            vec!["one.rs", "two.ts"]
        );
        assert!(turn_written_file_buttons(&[], &en).is_empty());
    }

    #[test]
    fn the_list_label_is_the_written_files_line() {
        assert_eq!(turn_written_files_label(&en), en("chat.filesWritten", &[]));
        assert_eq!(
            turn_written_files_label(&|key, _| key.to_string()),
            "chat.filesWritten"
        );
    }
}

#[cfg(test)]
mod turn_written_files_depth_tests {
    use super::*;
    use super::tests::*;

    fn en(key: &str, params: &[(&str, &str)]) -> String {
        let message = crate::lib::lib_i18n_messages_en::message(key).unwrap_or(key);
        crate::lib::lib_i18n_format::interpolate_message(message, params)
    }

    #[test]
    fn container_and_button_layout_match_the_source() {
        assert_eq!(TURN_FILES_DISPLAY, "flex");
        assert_eq!(TURN_FILES_WRAP, "wrap");
        assert_eq!(TURN_FILES_ALIGN_ITEMS, "center");
        assert_eq!(TURN_FILES_GAP, 6.0);
        assert_eq!(TURN_FILES_MARGIN_TOP, 6.0);
        assert_eq!(TURN_FILES_BUTTON_DISPLAY, "inline-flex");
        assert_eq!(TURN_FILES_ALIGN_ITEMS, "center");
        assert_eq!(TURN_FILES_BUTTON_GAP, 4.0);
        assert_eq!(TURN_FILES_PADDING, "2px 8px");
        assert_eq!(TURN_FILES_PADDING_Y, 2.0);
        assert_eq!(TURN_FILES_PADDING_X, 8.0);
        assert_eq!(TURN_FILES_FONT_SIZE, 12.0);
        assert_eq!(TURN_FILES_FONT_FAMILY, "var(--font-mono)");
        assert_eq!(TURN_FILES_COLOR, "var(--text)");
        assert_eq!(TURN_FILES_BACKGROUND, "var(--bg-subtle)");
        assert_eq!(TURN_FILES_BORDER, "1px solid var(--border)");
        assert_eq!(TURN_FILES_RADIUS, 6.0);
        assert_eq!(TURN_FILES_CURSOR, "pointer");
        assert_eq!(TURN_FILES_BUTTON_TYPE, "button");
        assert_eq!(TURN_FILES_ICON_SIZE, 12.0);
    }

    #[test]
    fn each_button_keeps_the_source_path_as_its_tooltip() {
        let path = "/work/a/b.ts";
        let button = turn_written_file_button(&file(path), &en);
        assert_eq!(button.file_path, path);
        assert_eq!(button.name, "b.ts");
        assert_eq!(button.label, en("chat.openWrittenFile", &[("name", "b.ts")]));
        assert_eq!(button.label, "Open b.ts");
    }

    #[test]
    fn label_interpolates_every_file_name() {
        let buttons = turn_written_file_buttons(&[file("/x/alpha.rs"), file("/x/beta.md")], &en);
        assert_eq!(buttons.len(), 2);
        assert_eq!(buttons[0].label, "Open alpha.rs");
        assert_eq!(buttons[1].label, "Open beta.md");
        assert_eq!(turn_written_files_label(&en), "Files written");
    }
}
