//! Translated from pi-web components/FileIcons.tsx, function by function:
//! `CATPPUCCIN_ICONS_ROOT`, `CatppuccinIcon`'s CSS variables, `FolderIcon`,
//! `GenericFileIcon`, `EXTENSION_ICONS`, `getSpecialFileIcon`, `getFileIcon`.
//!
//! itself — it draws a Catppuccin SVG through two CSS variables, which is a
//! renderer's job. Everything the element is given (the icon name, the size,
//! the light and dark URLs) is below.

pub const MODULE: &str = "components/FileIcons.tsx";
pub const FILE_ICONS_COMPONENT: &str = "FileIcons";

/// The default icon size when a caller names none.
pub const FILE_ICON_DEFAULT_SIZE: f32 = 14.0;

/// Where the Catppuccin set is served from.
pub const CATPPUCCIN_ICONS_ROOT: &str = "/icons/catppuccin";

/// The two CSS variables the icon span sets.
pub const CATPPUCCIN_ICON_LIGHT_VAR: &str = "--catppuccin-icon-light";
pub const CATPPUCCIN_ICON_DARK_VAR: &str = "--catppuccin-icon-dark";
pub const CATPPUCCIN_ICON_CLASS: &str = "catppuccin-file-icon";
/// The span hides the decorative icon from assistive tech.
pub const CATPPUCCIN_ICON_ARIA_HIDDEN: bool = true;

/// The flavour folders: Latte for the light scheme, Mocha for the dark one.
pub const CATPPUCCIN_LIGHT_FLAVOUR: &str = "latte";
pub const CATPPUCCIN_DARK_FLAVOUR: &str = "mocha";

/// The URL the light variable carries for an icon.
pub fn catppuccin_icon_light_url(name: &str) -> String {
    format!("url({CATPPUCCIN_ICONS_ROOT}/{CATPPUCCIN_LIGHT_FLAVOUR}/{name}.svg)")
}

/// The URL the dark variable carries for an icon.
pub fn catppuccin_icon_dark_url(name: &str) -> String {
    format!("url({CATPPUCCIN_ICONS_ROOT}/{CATPPUCCIN_DARK_FLAVOUR}/{name}.svg)")
}

/// `CatppuccinIcon({ name, size = 14 })`: the icon's name, size and both URLs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatppuccinIcon {
    pub name: &'static str,
    pub size: u32,
    pub light_url: String,
    pub dark_url: String,
}

pub fn catppuccin_icon(name: &'static str, size: u32) -> CatppuccinIcon {
    CatppuccinIcon {
        name,
        size,
        light_url: catppuccin_icon_light_url(name),
        dark_url: catppuccin_icon_dark_url(name),
    }
}

/// `FolderIcon`: the open or closed folder.
pub fn folder_icon_name(open: bool) -> &'static str {
    if open {
        "_folder_open"
    } else {
        "_folder"
    }
}

pub fn folder_icon(size: u32, open: bool) -> CatppuccinIcon {
    catppuccin_icon(folder_icon_name(open), size)
}

/// `GenericFileIcon`.
pub fn generic_file_icon(size: u32) -> CatppuccinIcon {
    catppuccin_icon("_file", size)
}

/// `EXTENSION_ICONS`: the icon an extension gets, before the generic file.
pub const EXTENSION_ICONS: [(&str, &str); 33] = [
    ("ts", "typescript"),
    ("tsx", "typescript-react"),
    ("js", "javascript"),
    ("mjs", "javascript"),
    ("cjs", "javascript"),
    ("jsx", "javascript-react"),
    ("py", "python"),
    ("json", "json"),
    ("jsonl", "json"),
    ("css", "css"),
    ("less", "css"),
    ("scss", "sass"),
    ("html", "html"),
    ("htm", "html"),
    ("md", "markdown"),
    ("mdx", "markdown"),
    ("yaml", "yaml"),
    ("yml", "yaml"),
    ("toml", "toml"),
    ("sh", "bash"),
    ("bash", "bash"),
    ("zsh", "bash"),
    ("fish", "bash"),
    ("rs", "rust"),
    ("go", "go"),
    ("sql", "database"),
    ("graphql", "graphql"),
    ("gql", "graphql"),
    ("tf", "terraform"),
    ("hcl", "terraform"),
    ("docx", "ms-word"),
    ("pdf", "pdf"),
    ("lock", "lock"),
];

/// The icon an extension gets, if it has one.
pub fn extension_icon(ext: &str) -> Option<&'static str> {
    EXTENSION_ICONS
        .iter()
        .find(|(held, _)| *held == ext)
        .map(|(_, icon)| *icon)
}

/// `getSpecialFileIcon`: a whole file name's own icon, before the extension.
pub fn special_file_icon(name: &str) -> Option<&'static str> {
    if name == "dockerfile" || name.starts_with("dockerfile.") {
        return Some("docker");
    }
    if name == ".env" || name.starts_with(".env.") {
        return Some("env");
    }
    if matches!(name, ".gitignore" | ".gitattributes" | ".gitmodules") {
        return Some("git");
    }
    if name == "package-lock.json" {
        return Some("npm-lock");
    }
    if name == "bun.lock" {
        return Some("bun-lock");
    }
    if matches!(
        name,
        "next.config.js" | "next.config.mjs" | "next.config.cjs" | "next.config.ts"
    ) {
        return Some("next");
    }
    if matches!(
        name,
        ".eslintrc"
            | ".eslintrc.js"
            | ".eslintrc.json"
            | ".eslintrc.yml"
            | "eslint.config.mjs"
            | "eslint.config.js"
    ) {
        return Some("eslint");
    }
    if matches!(name, "yarn.lock" | "pnpm-lock.yaml" | "cargo.lock") {
        return Some("lock");
    }
    if [".config.ts", ".config.js", ".config.mjs", ".config.cjs"]
        .iter()
        .any(|suffix| name.ends_with(suffix))
    {
        return Some("config");
    }
    None
}

/// `getFileIcon(name, size)`: the special name, else the extension, else the
/// generic file.
pub fn file_icon(name: &str, size: u32) -> CatppuccinIcon {
    let lower = name.to_lowercase();
    if let Some(icon) = special_file_icon(&lower) {
        return catppuccin_icon(icon, size);
    }
    // `lower.split(".").pop() ?? ""`
    let ext = lower.rsplit('.').next().unwrap_or("");
    match extension_icon(ext) {
        Some(icon) => catppuccin_icon(icon, size),
        None => generic_file_icon(size),
    }
}

/// The icon's name alone, as the source's `getFileIcon` picks it.
pub fn file_icon_name(name: &str) -> &'static str {
    file_icon(name, FILE_ICON_DEFAULT_SIZE as u32).name
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_and_root_match_source() {
        assert_eq!(FILE_ICONS_COMPONENT, "FileIcons");
        assert_eq!(CATPPUCCIN_ICONS_ROOT, "/icons/catppuccin");
        assert_eq!(CATPPUCCIN_LIGHT_FLAVOUR, "latte");
        assert_eq!(CATPPUCCIN_DARK_FLAVOUR, "mocha");
        assert_eq!(FILE_ICON_DEFAULT_SIZE, 14.0);
    }

    #[test]
    fn the_urls_are_css_variables_with_a_flavour() {
        assert_eq!(
            catppuccin_icon_light_url("rust"),
            "url(/icons/catppuccin/latte/rust.svg)"
        );
        assert_eq!(
            catppuccin_icon_dark_url("rust"),
            "url(/icons/catppuccin/mocha/rust.svg)"
        );
        let icon = catppuccin_icon("_file", 14);
        assert_eq!(icon.size, 14);
        assert_eq!(icon.light_url, "url(/icons/catppuccin/latte/_file.svg)");
    }

    #[test]
    fn folders_switch_by_state() {
        assert_eq!(folder_icon_name(true), "_folder_open");
        assert_eq!(folder_icon_name(false), "_folder");
        assert_eq!(folder_icon(14, true).name, "_folder_open");
    }

    #[test]
    fn the_generic_icon_is_the_file() {
        assert_eq!(generic_file_icon(14).name, "_file");
        assert_eq!(generic_file_icon(12).size, 12);
    }

    #[test]
    fn special_names_win_over_extensions() {
        assert_eq!(special_file_icon("dockerfile"), Some("docker"));
        assert_eq!(special_file_icon("dockerfile.dev"), Some("docker"));
        assert_eq!(special_file_icon(".env"), Some("env"));
        assert_eq!(special_file_icon(".env.local"), Some("env"));
        assert_eq!(special_file_icon(".gitignore"), Some("git"));
        assert_eq!(special_file_icon("package-lock.json"), Some("npm-lock"));
        assert_eq!(special_file_icon("bun.lock"), Some("bun-lock"));
        assert_eq!(special_file_icon("next.config.ts"), Some("next"));
        assert_eq!(special_file_icon("eslint.config.js"), Some("eslint"));
        assert_eq!(special_file_icon("pnpm-lock.yaml"), Some("lock"));
        assert_eq!(special_file_icon("vite.config.ts"), Some("config"));
        assert_eq!(special_file_icon("main.rs"), None);
    }

    #[test]
    fn extensions_map_to_their_icons() {
        assert_eq!(extension_icon("ts"), Some("typescript"));
        assert_eq!(extension_icon("tsx"), Some("typescript-react"));
        assert_eq!(extension_icon("jsonl"), Some("json"));
        assert_eq!(extension_icon("less"), Some("css"));
        assert_eq!(extension_icon("mdx"), Some("markdown"));
        assert_eq!(extension_icon("gql"), Some("graphql"));
        assert_eq!(extension_icon("hcl"), Some("terraform"));
        assert_eq!(extension_icon("lock"), Some("lock"));
        assert_eq!(extension_icon("xyz"), None);
        // The table is the source's 33 entries.
        assert_eq!(EXTENSION_ICONS.len(), 33);
    }

    #[test]
    fn the_lookup_lowercases_first() {
        assert_eq!(file_icon_name("MAIN.TSX"), "typescript-react");
        assert_eq!(file_icon_name("Dockerfile.dev"), "docker");
        assert_eq!(file_icon_name("vite.config.ts"), "config");
        assert_eq!(file_icon_name("notes.md"), "markdown");
        // A dotfile has no extension: `.bashrc`.split(".").pop() is "bashrc".
        assert_eq!(file_icon_name("unknown.xyz"), "_file");
        assert_eq!(file_icon_name("Makefile"), "_file");
    }

    #[test]
    fn the_size_reaches_the_icon() {
        assert_eq!(file_icon("main.rs", 12).size, 12);
        assert_eq!(file_icon("main.rs", 12).name, "rust");
    }
}

#[cfg(test)]
mod file_icons_depth_tests {
    use super::*;

    #[test]
    fn the_span_carries_both_flavour_urls_and_the_default_size() {
        let icon = file_icon("main.rs", FILE_ICON_DEFAULT_SIZE as u32);
        assert_eq!(
            icon.light_url,
            "url(/icons/catppuccin/latte/rust.svg)"
        );
        assert_eq!(icon.dark_url, "url(/icons/catppuccin/mocha/rust.svg)");
        assert_eq!(CATPPUCCIN_ICON_LIGHT_VAR, "--catppuccin-icon-light");
        assert_eq!(CATPPUCCIN_ICON_DARK_VAR, "--catppuccin-icon-dark");
        assert_eq!(CATPPUCCIN_ICON_CLASS, "catppuccin-file-icon");
        assert!(CATPPUCCIN_ICON_ARIA_HIDDEN);
    }

    #[test]
    fn folder_defaults_to_closed_and_generic_is_under_file() {
        assert_eq!(folder_icon(14, false).name, "_folder");
        assert_eq!(folder_icon(14, true).name, "_folder_open");
        assert_eq!(folder_icon(14, true).light_url, "url(/icons/catppuccin/latte/_folder_open.svg)");
        assert_eq!(generic_file_icon(14).name, "_file");
        assert_eq!(generic_file_icon(14).dark_url, "url(/icons/catppuccin/mocha/_file.svg)");
    }

    #[test]
    fn special_names_are_checked_after_lowercasing_in_file_icon() {
        assert_eq!(file_icon_name("PACKAGE-LOCK.JSON"), "npm-lock");
        assert_eq!(file_icon_name("Dockerfile"), "docker");
        assert_eq!(file_icon_name(".ENV.local"), "env");
        assert_eq!(file_icon_name("tsconfig.json"), "json");
        assert_eq!(file_icon_name("next.config.MJS"), "next");
        assert_eq!(file_icon_name("my.config.ts"), "config");
        assert_eq!(file_icon_name("README"), "_file");
    }

    #[test]
    fn every_extension_entry_maps_to_a_known_catppuccin_name() {
        for (ext, icon) in EXTENSION_ICONS {
            assert_eq!(extension_icon(ext), Some(icon));
            assert!(catppuccin_icon(icon, 14).light_url.contains(&format!("/{icon}.svg")));
        }
    }
}

use cpui::{Color, LineCap, LineJoin, Path, StrokeStyle, Ui};

/// (icon, theme, stroke hex, stroke width, path d) on a 16 grid.
static ICONS: &[(&str, &str, u32, f32, &str)] = &[
    ("_file", "mocha", 0xcdd6f4, 1.0, "M13.5 6.5v6a2 2 0 01-2 2h-7a2 2 0 01-2-2v-9c0-1.1.9-2 2-2h4.01m-.01 0 5 5h-4a1 1 0 01-1-1z"),
    ("_folder", "mocha", 0xcdd6f4, 1.0, "M4.5 4.5H12c.83 0 1.5.67 1.5 1.5v6c0 .83-.67 1.5-1.5 1.5H2A1.5 1.5 0 01.5 12V3.5a1 1 0 011-1h5a1 1 0 011 1v1"),
    ("_folder_open", "mocha", 0xcdd6f4, 1.0, "m1.87 8 .7-2.74a1 1 0 01.96-.76h10.94a1 1 0 01.97 1.24l-1.75 7a1 1 0 01-.97.76H2A1.5 1.5 0 01.5 12V3.5a1 1 0 011-1h5a1 1 0 011 1v1"),
    ("bash", "mocha", 0xa6e3a1, 1.0, "M2 15.5c-.7 0-1.5-.8-1.5-1.5V5c0-.7.8-1.5 1.5-1.5h9c.7 0 1.5.8 1.5 1.5v9c0 .7-.8 1.5-1.5 1.5z"),
    ("bash", "mocha", 0xa6e3a1, 1.0, "m1.2 3.8 3.04-2.5S5.17.5 5.7.5h8.4c.66 0 1.4.73 1.4 1.4v7.73a2.7 2.7 0 01-.7 1.75l-2.68 3.51"),
    ("bash", "mocha", 0xa6e3a1, 1.0, "M6 8.75c0-.69-.54-1.25-1.2-1.25h-.6c-.66 0-1.2.56-1.2 1.25S3.54 10 4.2 10h.6c.66 0 1.2.56 1.2 1.25s-.54 1.25-1.2 1.25h-.6c-.66 0-1.2-.56-1.2-1.25M4.5 6.5v1m0 5v1"),
    ("config", "mocha", 0x7f849c, 1.711, "m7.997 9.694a1.726 1.695 0 1 0 0-3.39 1.726 1.695 0 0 0 0 3.39m3.021-6.78 3.021 5.085-3.021 5.085h-6.042l-3.021-5.085 3.021-5.085z"),
    ("css", "mocha", 0xcba6f7, 1.0, "m4 1.5h8c1.38 0 2.5 1.12 2.5 2.5v8c0 1.38-1.12 2.5-2.5 2.5h-8c-1.38 0-2.5-1.12-2.5-2.5v-8c0-1.38 1.12-2.5 2.5-2.5z"),
    ("css", "mocha", 0xcba6f7, 0.814, "m 10.240861,11.529149 c 0,0.58011 0.437448,1.039154 0.96002,1.035371 l 0.451635,-0.0032 c 0.522572,-0.0036 0.949379,-0.451477 0.949379,-1.032848 0,-0.581372 -0.426807,-1.065638 -0.949379,-1.065638 l -0.451635,3.4e-5 c -0.522572,3.9e-5 -0.949379,-0.4855273 -0.949379,-1.0656374 0,-0.5801104 0.426807,-1.0378931 0.949379,-1.0378931 l 0.451635,2.825e-4 c 0.522572,3.267e-4 0.951743,0.4577827 0.951743,1.0378931 M 6.8003972,11.529149 c 0,0.58011 0.4374474,1.039154 0.9600196,1.035371 l 0.46464,-0.0032 c 0.5225722,-0.0035 0.9363738,-0.451477 0.9363738,-1.031587 0,-0.580111 -0.4090724,-1.065638 -0.9316446,-1.065638 l -0.4693692,3.4e-5 c -0.5225722,3.8e-5 -0.949379,-0.4855272 -0.949379,-1.0656373 0,-0.5801104 0.4268068,-1.0378931 0.949379,-1.0378931 h 0.4516348 c 0.5225722,0 0.9635665,0.4577827 0.9635665,1.0378931 M 3.4072246,11.529149 c 0,0.58011 0.4374474,1.051765 0.9600196,1.051765 H 4.818879 c 0.5225722,0 0.949379,-0.456521 0.949379,-1.037893 m 0.01129,-2.1312747 c 0,-0.5801103 -0.4374474,-1.037893 -0.9600196,-1.037893 L 4.3678939,8.3741358 C 3.8453217,8.3744624 3.4078743,8.8420074 3.4078743,9.4233788 v 2.1186642"),
    ("database", "mocha", 0xf9e2af, 1.0, "M8 6.5c3.59 0 6.5-1.4 6.5-2.68S11.59 1.5 8 1.5 1.5 2.54 1.5 3.82 4.41 6.5 8 6.5M14.5 8c0 .83-1.24 1.79-3.25 2.2s-4.49.41-6.5 0S1.5 8.83 1.5 8m13 4.18c0 .83-1.24 1.6-3.25 2-2.01.42-4.49.42-6.5 0-2.01-.4-3.25-1.17-3.25-2m0-8.3v8.3m13-8.3v8.3"),
    ("docker", "mocha", 0x89b4fa, 1.0, "M.5 8.5H11l.75-.5a5.35 5.35 0 010-3.5c1 .6 1 1.88 1.74 2 .77-.09 1.23.01 2 .52 0 0-.97 1.77-2.5 1.98-1.93 3.65-4.5 5.5-6.98 5.5C0 14.5.5 8.5.5 8.5m1 0v-2m0 0h8m-6 2v-4m0 0h4m-2-2h2m-2 6v-6m2 6v-6m2 6v-2"),
    ("env", "mocha", 0xf9e2af, 1.0, "M5.5 8.5V12m0-6.5V4m0 4.5a1.5 1.5 0 100-3 1.5 1.5 0 000 3m5 3.5v-1.5m0-3V4m0 6.5a1.5 1.5 0 100-3 1.5 1.5 0 000 3M4 1.5h8A2.5 2.5 0 0114.5 4v8a2.5 2.5 0 01-2.5 2.5H4A2.5 2.5 0 011.5 12V4A2.5 2.5 0 014 1.5"),
    ("git", "mocha", 0xcdd6f4, 1.0, "M8.5 10.5a1 1 0 01-1 1 1 1 0 01-1-1 1 1 0 011-1 1 1 0 011 1m0-6a1 1 0 01-1 1 1 1 0 01-1-1 1 1 0 011-1 1 1 0 011 1m3 3a1 1 0 01-1 1 1 1 0 01-1-1 1 1 0 011-1 1 1 0 011 1m-4-2v4m-1-6-1-1m4 4-1-1"),
    ("git", "mocha", 0xfab387, 1.0, "m9.06 1.06 5.88 5.88a1.5 1.5 0 010 2.12l-5.88 5.88a1.5 1.5 0 01-2.12 0L1.06 9.06a1.5 1.5 0 010-2.12l5.88-5.88a1.5 1.5 0 012.12 0"),
    ("graphql", "mocha", 0xf5c2e7, 1.0, "M9 1.5a1 1 0 01-1 1 1 1 0 01-1-1 1 1 0 011-1 1 1 0 011 1m-5.5 3a1 1 0 01-1 1 1 1 0 01-1-1 1 1 0 011-1 1 1 0 011 1m0 7a1 1 0 01-1 1 1 1 0 01-1-1 1 1 0 011-1 1 1 0 011 1m11 0a1 1 0 01-1 1 1 1 0 01-1-1 1 1 0 011-1 1 1 0 011 1m-5.5 3a1 1 0 01-1 1 1 1 0 01-1-1 1 1 0 011-1 1 1 0 011 1m5.5-10a1 1 0 01-1 1 1 1 0 01-1-1 1 1 0 011-1 1 1 0 011 1m-12 1v5m11-5v5m-10 1h9m-6 2.5-3-1.5m6 1.5 3-1.5m-9-2 4-8m5 8-4-8m-5 1 3-1.5m3 0 3 1.5"),
    ("html", "mocha", 0xfab387, 1.0, "M1.5 1.5h13L13 13l-5 2-5-2z"),
    ("html", "mocha", 0xcdd6f4, 1.0, "M11 4.5H5l.25 3h5.5l-.25 3-2.5 1-2.5-1-.08-1"),
    ("javascript", "mocha", 0xf9e2af, 1.0, "M4.5 11c0 .828427.6715729 1.5 1.5 1.5.8284271 0 1.5-.671573 1.5-1.5V7.5M12.5 8.75C12.5 8.05964406 11.9627417 7.5 11.3 7.5L10.7 7.5C10.0372583 7.5 9.5 8.05964406 9.5 8.75 9.5 9.44035594 10.0372583 10 10.7 10L11.3 10C11.9627417 10 12.5 10.5596441 12.5 11.25 12.5 11.9403559 11.9627417 12.5 11.3 12.5L10.7 12.5C10.0372583 12.5 9.5 11.9403559 9.5 11.25"),
    ("javascript", "mocha", 0xf9e2af, 1.0, "m 4,1.5 h 8 c 1.385,0 2.5,1.115 2.5,2.5 v 8 c 0,1.385 -1.115,2.5 -2.5,2.5 H 4 C 2.615,14.5 1.5,13.385 1.5,12 V 4 C 1.5,2.615 2.615,1.5 4,1.5 Z"),
    ("javascript-react", "mocha", 0x89dceb, 1.0, "M8 10.8c4.14 0 7.5-1.25 7.5-2.8S12.14 5.2 8 5.2.5 6.45.5 8s3.36 2.8 7.5 2.8"),
    ("javascript-react", "mocha", 0x89dceb, 1.0, "M5.52 9.4c2.07 3.5 4.86 5.72 6.23 4.95 1.37-.78.8-4.24-1.27-7.75C8.41 3.1 5.62.88 4.25 1.65c-1.37.78-.8 4.24 1.27 7.75"),
    ("javascript-react", "mocha", 0x89dceb, 1.0, "M5.52 6.6c-2.07 3.5-2.64 6.97-1.27 7.75 1.37.77 4.16-1.45 6.23-4.95s2.64-6.97 1.27-7.75C10.38.88 7.59 3.1 5.52 6.6"),
    ("javascript-react", "mocha", 0x89dceb, 1.0, "M8.5 8a.5.5 0 01-.5.5.5.5 0 01-.5-.5.5.5 0 01.5-.5.5.5 0 01.5.5"),
    ("json", "mocha", 0xf9e2af, 1.0, "M4.5 2.5H4c-.75 0-1.5.75-1.5 1.5v2c0 1.1-1 2-1.83 2 .83 0 1.83.9 1.83 2v2c0 .75.75 1.5 1.5 1.5h.5m7-11h.5c.75 0 1.5.75 1.5 1.5v2c0 1.1 1 2 1.83 2-.83 0-1.83.9-1.83 2v2c0 .74-.75 1.5-1.5 1.5h-.5m-6.5-3a.5.5 0 100-1 .5.5 0 000 1m3 0a.5.5 0 100-1 .5.5 0 000 1m3 0a.5.5 0 100-1 .5.5 0 000 1"),
    ("lock", "mocha", 0x7f849c, 1.744, "m12.36 7.104c0.4817 0 0.8722 0.3903 0.8722 0.8717v5.23c0 0.4814-0.3905 0.8717-0.8722 0.8717h-8.721c-0.4817 0-0.8722-0.3903-0.8722-0.8717v-5.23c0-0.4814 0.3905-0.8717 0.8722-0.8717zm-6.977 0v-2.616c0-1.445 1.172-2.616 2.617-2.616 1.445 0 2.617 1.171 2.617 2.616v2.616"),
    ("npm-lock", "mocha", 0x7f849c, 1.0, "M15 11.5c.27 0 .5.22.5.5v3a.5.5 0 01-.5.5h-5a.5.5 0 01-.5-.5v-3c0-.28.22-.5.5-.5zm-4 0V10a1.5 1.5 0 013 0v1.5"),
    ("npm-lock", "mocha", 0xcdd6f4, 1.0, "M9.5 9V5.5h-2v6h-4v-8h8v3"),
    ("npm-lock", "mocha", 0xf38ba8, 1.0, "M7.54 13.5H3A1.5 1.5 0 011.5 12V3c0-.83.67-1.5 1.5-1.5h9c.83 0 1.5.67 1.5 1.5v3.5"),
    ("bun-lock", "mocha", 0x7f849c, 1.0, "M15 11.51c.28 0 .5.23.5.5v3a.5.5 0 01-.5.5h-5a.5.5 0 01-.5-.5v-3c0-.27.22-.5.5-.5zm-4 0v-1.5a1.5 1.5 0 113 0v1.5"),
    ("bun-lock", "mocha", 0xf5e0dc, 1.0, "M14.5 7.01c0-3.69-4.2-5.57-7-6.5-2.8.93-7 2.81-7 6.5 0 4.85 5.13 5.5 7 5.5"),
    ("bun-lock", "mocha", 0xeba0ac, 1.0, "M5.5 8.51h4c-.67.67-1.33 1-2 1s-1.33-.33-2-1"),
    ("bun-lock", "mocha", 0xcdd6f4, 1.0, "M5 6.51a.5.5 0 100-1 .5.5 0 000 1m5 0a.5.5 0 100-1 .5.5 0 000 1"),
    ("next", "mocha", 0xcdd6f4, 1.0, "M12.33 12.85a6.5 6.5 0 111.55-2.08"),
    ("next", "mocha", 0xcdd6f4, 1.0, "M12.33 12.85 5.5 4.5v7m5-7v3"),
    ("eslint", "mocha", 0xcba6f7, 1.0, "M11.71 1.5 15.42 8l-3.71 6.5H4.29L.58 8l3.71-6.5z"),
    ("eslint", "mocha", 0xb4befe, 1.0, "m8 4.07 3.5 1.97v3.92L8 11.93 4.5 9.96V6.04z"),
    ("markdown", "mocha", 0x74c7ec, 1.0, "m9.25 8.25 2.25 2.25 2.25-2.25M3.5 11V5.5l2.04 3 1.96-3V11m4-.5V5M1.65 2.5h12.7c.59 0 1.15.49 1.15 1v9c0 .51-.56 1-1.15 1H1.65c-.59 0-1.15-.49-1.15-1V3.58c0-.5.56-1.08 1.15-1.08"),
    ("ms-word", "mocha", 0x89b4fa, 1.0, "M2.5 3.13c0-.77.86-1.63 1.62-1.63h9.76c.76 0 1.62.86 1.62 1.63v9.75c0 .76-.86 1.62-1.62 1.62H4.13c-.77 0-1.63-.86-1.63-1.62"),
    ("ms-word", "mocha", 0x89b4fa, 1.0, "m.5 5.5 1 5 1-5 1 5 .97-5m3.03 1h4m-4 3h4"),
    ("pdf", "mocha", 0xf38ba8, 1.0, "M2.8 14.34c1.81-1.25 3.02-3.16 3.91-5.5.9-2.33 1.86-4.33 1.44-6.63-.06-.36-.57-.73-.83-.7-1.02.06-.95 1.21-.85 1.9.24 1.71 1.56 3.7 2.84 5.56 1.27 1.87 2.32 2.16 3.78 2.26.5.03 1.25-.14 1.37-.58.77-2.8-9.02-.54-12.28 2.08-.4.33-.86 1-.6 1.46.2.36.87.4 1.23.15h0Z"),
    ("python", "mocha", 0x89b4fa, 1.0, "M8.5 5.5h-3m6 0V3c0-.8-.7-1.5-1.5-1.5H7c-.8 0-1.5.7-1.5 1.5v2.5H3c-.8 0-1.5.7-1.5 1.5v2c0 .8.7 1.5 1.48 1.5"),
    ("python", "mocha", 0xf9e2af, 1.0, "M10.5 10.5h-3m-3 0V13c0 .8.7 1.5 1.5 1.5h3c.8 0 1.5-.7 1.5-1.5v-2.5H13c.8 0 1.5-.7 1.5-1.5V7c0-.8-.7-1.5-1.48-1.5H11.5c0 1.5 0 2-1 2h-2"),
    ("python", "mocha", 0x89b4fa, 1.0, "M2.98 10.5H4.5c0-1.5 0-2 1-2h2M7.5 3.5v0"),
    ("python", "mocha", 0xf9e2af, 1.0, "m 8.5,12.5 v 0"),
    ("rust", "mocha", 0xfab387, 1.0, "M15.5 9.5Q8 13.505.5 9.5l1-1-1-2 2-.5V4.5h2l.5-2 1.5 1 1.5-2 1.5 2 1.5-1 .5 2h2V6l2 .5-1 2z"),
    ("rust", "mocha", 0xfab387, 1.0, "M6.5 7.5a1 1 0 01-1 1 1 1 0 01-1-1 1 1 0 011-1 1 1 0 011 1m5 0a1 1 0 01-1 1 1 1 0 01-1-1 1 1 0 011-1 1 1 0 011 1M4 11.02c-.67.37-1.5.98-1.5 2.23s1.22 1.22 2 1.25v-2M12 11c.67.37 1.5 1 1.5 2.25s-1.22 1.22-2 1.25v-2"),
    ("sass", "mocha", 0xf5c2e7, 1.0, "M6.75 6.38c1.85 1.07 3.35.74 4.83-.2 1.5-.95 2.7-2.78 1.3-4.15-.7-.68-3.25-.8-5.62.19-2.36.99-4.59 3.02-4.74 4.11-.31 2.19 3.15 2.88 3.64 4.23s.28 1.98-.2 2.83c-.5.85-1.96 1.62-2.8.68-.83-.95 1.67-2.75 2.98-3.25 1.3-.5 3.1-.4 3.69.25.58.64-.07 1.79-.03 1.79"),
    ("terraform", "mocha", 0xcba6f7, 1.0, "m1.5 6 8 4.25 4-2.25m-12-2V1.5l8 4.25 4-2.25V8m-4-2.25v8.75M5.53 3.82 5.5 12.5l4 2"),
    ("toml", "mocha", 0xeba0ac, 1.0, "M3.5 1.5h-2v13h2m9-13h2v13h-2m-8-11h7v3h-2v6h-3v-6h-2z"),
    ("typescript", "mocha", 0x89b4fa, 1.0, "M4 1.5h8A2.5 2.5 0 0114.5 4v8a2.5 2.5 0 01-2.5 2.5H4A2.5 2.5 0 011.5 12V4A2.5 2.5 0 014 1.5"),
    ("typescript", "mocha", 0x89b4fa, 1.0, "M12.5 8.75c0-.69-.54-1.25-1.2-1.25h-.6c-.66 0-1.2.56-1.2 1.25S10.04 10 10.7 10h.6c.66 0 1.2.56 1.2 1.25s-.54 1.25-1.2 1.25h-.6c-.66 0-1.2-.56-1.2-1.25m-3-3.75v5M5 7.5h3"),
    ("typescript-react", "mocha", 0x89b4fa, 1.0, "M8 11.3c4.14 0 7.5-1.28 7.5-2.86S12.14 5.58 8 5.58.5 6.86.5 8.44s3.36 2.87 7.5 2.87Z"),
    ("typescript-react", "mocha", 0x89b4fa, 1.0, "M5.52 9.87c2.07 3.6 4.86 5.86 6.23 5.07 1.37-.8.8-4.34-1.27-7.93S5.62 1.16 4.25 1.95s-.8 4.34 1.27 7.92"),
    ("typescript-react", "mocha", 0x89b4fa, 1.0, "M5.52 7.01c-2.07 3.59-2.64 7.14-1.27 7.93s4.16-1.48 6.23-5.07c2.07-3.58 2.64-7.13 1.27-7.92-1.37-.8-4.16 1.47-6.23 5.06"),
    ("typescript-react", "mocha", 0x89b4fa, 1.0, "M8.5 8.44a.5.5 0 01-.5.5.5.5 0 01-.5-.5.5.5 0 01.5-.5.5.5 0 01.5.5"),
    ("yaml", "mocha", 0xf38ba8, 1.0, "M2.5 1.5h3l3 4 3-4h3l-9 13h-3L7 8z"),
    ("go", "mocha", 0x74c7ec, 1.0, "m15.48 8.06-4.85.48m4.85-.48a4.98 4.98 0 01-4.54 5.42 5 5 0 112.95-8.66l-1.7 1.84a2.5 2.5 0 00-4.18 2.06c.05.57.3 1.1.69 1.51.25.27 1 .83 1.78.82.8-.02 1.58-.25 2.07-.81 0 0 .8-.96.68-1.88M2.5 8.5l-2 .01m1.5 2h1.5m-2-3.99 2-.02"),
    ("_file", "latte", 0x4c4f69, 1.0, "M13.5 6.5v6a2 2 0 01-2 2h-7a2 2 0 01-2-2v-9c0-1.1.9-2 2-2h4.01m-.01 0 5 5h-4a1 1 0 01-1-1z"),
    ("_folder", "latte", 0x4c4f69, 1.0, "M4.5 4.5H12c.83 0 1.5.67 1.5 1.5v6c0 .83-.67 1.5-1.5 1.5H2A1.5 1.5 0 01.5 12V3.5a1 1 0 011-1h5a1 1 0 011 1v1"),
    ("_folder_open", "latte", 0x4c4f69, 1.0, "m1.87 8 .7-2.74a1 1 0 01.96-.76h10.94a1 1 0 01.97 1.24l-1.75 7a1 1 0 01-.97.76H2A1.5 1.5 0 01.5 12V3.5a1 1 0 011-1h5a1 1 0 011 1v1"),
    ("bash", "latte", 0x40a02b, 1.0, "M2 15.5c-.7 0-1.5-.8-1.5-1.5V5c0-.7.8-1.5 1.5-1.5h9c.7 0 1.5.8 1.5 1.5v9c0 .7-.8 1.5-1.5 1.5z"),
    ("bash", "latte", 0x40a02b, 1.0, "m1.2 3.8 3.04-2.5S5.17.5 5.7.5h8.4c.66 0 1.4.73 1.4 1.4v7.73a2.7 2.7 0 01-.7 1.75l-2.68 3.51"),
    ("bash", "latte", 0x40a02b, 1.0, "M6 8.75c0-.69-.54-1.25-1.2-1.25h-.6c-.66 0-1.2.56-1.2 1.25S3.54 10 4.2 10h.6c.66 0 1.2.56 1.2 1.25s-.54 1.25-1.2 1.25h-.6c-.66 0-1.2-.56-1.2-1.25M4.5 6.5v1m0 5v1"),
    ("config", "latte", 0x8c8fa1, 1.711, "m7.997 9.694a1.726 1.695 0 1 0 0-3.39 1.726 1.695 0 0 0 0 3.39m3.021-6.78 3.021 5.085-3.021 5.085h-6.042l-3.021-5.085 3.021-5.085z"),
    ("css", "latte", 0x8839ef, 1.0, "m4 1.5h8c1.38 0 2.5 1.12 2.5 2.5v8c0 1.38-1.12 2.5-2.5 2.5h-8c-1.38 0-2.5-1.12-2.5-2.5v-8c0-1.38 1.12-2.5 2.5-2.5z"),
    ("css", "latte", 0x8839ef, 0.814, "m 10.240861,11.529149 c 0,0.58011 0.437448,1.039154 0.96002,1.035371 l 0.451635,-0.0032 c 0.522572,-0.0036 0.949379,-0.451477 0.949379,-1.032848 0,-0.581372 -0.426807,-1.065638 -0.949379,-1.065638 l -0.451635,3.4e-5 c -0.522572,3.9e-5 -0.949379,-0.4855273 -0.949379,-1.0656374 0,-0.5801104 0.426807,-1.0378931 0.949379,-1.0378931 l 0.451635,2.825e-4 c 0.522572,3.267e-4 0.951743,0.4577827 0.951743,1.0378931 M 6.8003972,11.529149 c 0,0.58011 0.4374474,1.039154 0.9600196,1.035371 l 0.46464,-0.0032 c 0.5225722,-0.0035 0.9363738,-0.451477 0.9363738,-1.031587 0,-0.580111 -0.4090724,-1.065638 -0.9316446,-1.065638 l -0.4693692,3.4e-5 c -0.5225722,3.8e-5 -0.949379,-0.4855272 -0.949379,-1.0656373 0,-0.5801104 0.4268068,-1.0378931 0.949379,-1.0378931 h 0.4516348 c 0.5225722,0 0.9635665,0.4577827 0.9635665,1.0378931 M 3.4072246,11.529149 c 0,0.58011 0.4374474,1.051765 0.9600196,1.051765 H 4.818879 c 0.5225722,0 0.949379,-0.456521 0.949379,-1.037893 m 0.01129,-2.1312747 c 0,-0.5801103 -0.4374474,-1.037893 -0.9600196,-1.037893 L 4.3678939,8.3741358 C 3.8453217,8.3744624 3.4078743,8.8420074 3.4078743,9.4233788 v 2.1186642"),
    ("database", "latte", 0xdf8e1d, 1.0, "M8 6.5c3.59 0 6.5-1.4 6.5-2.68S11.59 1.5 8 1.5 1.5 2.54 1.5 3.82 4.41 6.5 8 6.5M14.5 8c0 .83-1.24 1.79-3.25 2.2s-4.49.41-6.5 0S1.5 8.83 1.5 8m13 4.18c0 .83-1.24 1.6-3.25 2-2.01.42-4.49.42-6.5 0-2.01-.4-3.25-1.17-3.25-2m0-8.3v8.3m13-8.3v8.3"),
    ("docker", "latte", 0x1e66f5, 1.0, "M.5 8.5H11l.75-.5a5.35 5.35 0 010-3.5c1 .6 1 1.88 1.74 2 .77-.09 1.23.01 2 .52 0 0-.97 1.77-2.5 1.98-1.93 3.65-4.5 5.5-6.98 5.5C0 14.5.5 8.5.5 8.5m1 0v-2m0 0h8m-6 2v-4m0 0h4m-2-2h2m-2 6v-6m2 6v-6m2 6v-2"),
    ("env", "latte", 0xdf8e1d, 1.0, "M5.5 8.5V12m0-6.5V4m0 4.5a1.5 1.5 0 100-3 1.5 1.5 0 000 3m5 3.5v-1.5m0-3V4m0 6.5a1.5 1.5 0 100-3 1.5 1.5 0 000 3M4 1.5h8A2.5 2.5 0 0114.5 4v8a2.5 2.5 0 01-2.5 2.5H4A2.5 2.5 0 011.5 12V4A2.5 2.5 0 014 1.5"),
    ("git", "latte", 0x4c4f69, 1.0, "M8.5 10.5a1 1 0 01-1 1 1 1 0 01-1-1 1 1 0 011-1 1 1 0 011 1m0-6a1 1 0 01-1 1 1 1 0 01-1-1 1 1 0 011-1 1 1 0 011 1m3 3a1 1 0 01-1 1 1 1 0 01-1-1 1 1 0 011-1 1 1 0 011 1m-4-2v4m-1-6-1-1m4 4-1-1"),
    ("git", "latte", 0xfe640b, 1.0, "m9.06 1.06 5.88 5.88a1.5 1.5 0 010 2.12l-5.88 5.88a1.5 1.5 0 01-2.12 0L1.06 9.06a1.5 1.5 0 010-2.12l5.88-5.88a1.5 1.5 0 012.12 0"),
    ("graphql", "latte", 0xea76cb, 1.0, "M9 1.5a1 1 0 01-1 1 1 1 0 01-1-1 1 1 0 011-1 1 1 0 011 1m-5.5 3a1 1 0 01-1 1 1 1 0 01-1-1 1 1 0 011-1 1 1 0 011 1m0 7a1 1 0 01-1 1 1 1 0 01-1-1 1 1 0 011-1 1 1 0 011 1m11 0a1 1 0 01-1 1 1 1 0 01-1-1 1 1 0 011-1 1 1 0 011 1m-5.5 3a1 1 0 01-1 1 1 1 0 01-1-1 1 1 0 011-1 1 1 0 011 1m5.5-10a1 1 0 01-1 1 1 1 0 01-1-1 1 1 0 011-1 1 1 0 011 1m-12 1v5m11-5v5m-10 1h9m-6 2.5-3-1.5m6 1.5 3-1.5m-9-2 4-8m5 8-4-8m-5 1 3-1.5m3 0 3 1.5"),
    ("html", "latte", 0xfe640b, 1.0, "M1.5 1.5h13L13 13l-5 2-5-2z"),
    ("html", "latte", 0x4c4f69, 1.0, "M11 4.5H5l.25 3h5.5l-.25 3-2.5 1-2.5-1-.08-1"),
    ("javascript", "latte", 0xdf8e1d, 1.0, "M4.5 11c0 .828427.6715729 1.5 1.5 1.5.8284271 0 1.5-.671573 1.5-1.5V7.5M12.5 8.75C12.5 8.05964406 11.9627417 7.5 11.3 7.5L10.7 7.5C10.0372583 7.5 9.5 8.05964406 9.5 8.75 9.5 9.44035594 10.0372583 10 10.7 10L11.3 10C11.9627417 10 12.5 10.5596441 12.5 11.25 12.5 11.9403559 11.9627417 12.5 11.3 12.5L10.7 12.5C10.0372583 12.5 9.5 11.9403559 9.5 11.25"),
    ("javascript", "latte", 0xdf8e1d, 1.0, "m 4,1.5 h 8 c 1.385,0 2.5,1.115 2.5,2.5 v 8 c 0,1.385 -1.115,2.5 -2.5,2.5 H 4 C 2.615,14.5 1.5,13.385 1.5,12 V 4 C 1.5,2.615 2.615,1.5 4,1.5 Z"),
    ("javascript-react", "latte", 0x04a5e5, 1.0, "M8 10.8c4.14 0 7.5-1.25 7.5-2.8S12.14 5.2 8 5.2.5 6.45.5 8s3.36 2.8 7.5 2.8"),
    ("javascript-react", "latte", 0x04a5e5, 1.0, "M5.52 9.4c2.07 3.5 4.86 5.72 6.23 4.95 1.37-.78.8-4.24-1.27-7.75C8.41 3.1 5.62.88 4.25 1.65c-1.37.78-.8 4.24 1.27 7.75"),
    ("javascript-react", "latte", 0x04a5e5, 1.0, "M5.52 6.6c-2.07 3.5-2.64 6.97-1.27 7.75 1.37.77 4.16-1.45 6.23-4.95s2.64-6.97 1.27-7.75C10.38.88 7.59 3.1 5.52 6.6"),
    ("javascript-react", "latte", 0x04a5e5, 1.0, "M8.5 8a.5.5 0 01-.5.5.5.5 0 01-.5-.5.5.5 0 01.5-.5.5.5 0 01.5.5"),
    ("json", "latte", 0xdf8e1d, 1.0, "M4.5 2.5H4c-.75 0-1.5.75-1.5 1.5v2c0 1.1-1 2-1.83 2 .83 0 1.83.9 1.83 2v2c0 .75.75 1.5 1.5 1.5h.5m7-11h.5c.75 0 1.5.75 1.5 1.5v2c0 1.1 1 2 1.83 2-.83 0-1.83.9-1.83 2v2c0 .74-.75 1.5-1.5 1.5h-.5m-6.5-3a.5.5 0 100-1 .5.5 0 000 1m3 0a.5.5 0 100-1 .5.5 0 000 1m3 0a.5.5 0 100-1 .5.5 0 000 1"),
    ("lock", "latte", 0x8c8fa1, 1.744, "m12.36 7.104c0.4817 0 0.8722 0.3903 0.8722 0.8717v5.23c0 0.4814-0.3905 0.8717-0.8722 0.8717h-8.721c-0.4817 0-0.8722-0.3903-0.8722-0.8717v-5.23c0-0.4814 0.3905-0.8717 0.8722-0.8717zm-6.977 0v-2.616c0-1.445 1.172-2.616 2.617-2.616 1.445 0 2.617 1.171 2.617 2.616v2.616"),
    ("npm-lock", "latte", 0x8c8fa1, 1.0, "M15 11.5c.27 0 .5.22.5.5v3a.5.5 0 01-.5.5h-5a.5.5 0 01-.5-.5v-3c0-.28.22-.5.5-.5zm-4 0V10a1.5 1.5 0 013 0v1.5"),
    ("npm-lock", "latte", 0x4c4f69, 1.0, "M9.5 9V5.5h-2v6h-4v-8h8v3"),
    ("npm-lock", "latte", 0xd20f39, 1.0, "M7.54 13.5H3A1.5 1.5 0 011.5 12V3c0-.83.67-1.5 1.5-1.5h9c.83 0 1.5.67 1.5 1.5v3.5"),
    ("bun-lock", "latte", 0x8c8fa1, 1.0, "M15 11.51c.28 0 .5.23.5.5v3a.5.5 0 01-.5.5h-5a.5.5 0 01-.5-.5v-3c0-.27.22-.5.5-.5zm-4 0v-1.5a1.5 1.5 0 113 0v1.5"),
    ("bun-lock", "latte", 0xdc8a78, 1.0, "M14.5 7.01c0-3.69-4.2-5.57-7-6.5-2.8.93-7 2.81-7 6.5 0 4.85 5.13 5.5 7 5.5"),
    ("bun-lock", "latte", 0xe64553, 1.0, "M5.5 8.51h4c-.67.67-1.33 1-2 1s-1.33-.33-2-1"),
    ("bun-lock", "latte", 0x4c4f69, 1.0, "M5 6.51a.5.5 0 100-1 .5.5 0 000 1m5 0a.5.5 0 100-1 .5.5 0 000 1"),
    ("next", "latte", 0x4c4f69, 1.0, "M12.33 12.85a6.5 6.5 0 111.55-2.08"),
    ("next", "latte", 0x4c4f69, 1.0, "M12.33 12.85 5.5 4.5v7m5-7v3"),
    ("eslint", "latte", 0x8839ef, 1.0, "M11.71 1.5 15.42 8l-3.71 6.5H4.29L.58 8l3.71-6.5z"),
    ("eslint", "latte", 0x7287fd, 1.0, "m8 4.07 3.5 1.97v3.92L8 11.93 4.5 9.96V6.04z"),
    ("markdown", "latte", 0x209fb5, 1.0, "m9.25 8.25 2.25 2.25 2.25-2.25M3.5 11V5.5l2.04 3 1.96-3V11m4-.5V5M1.65 2.5h12.7c.59 0 1.15.49 1.15 1v9c0 .51-.56 1-1.15 1H1.65c-.59 0-1.15-.49-1.15-1V3.58c0-.5.56-1.08 1.15-1.08"),
    ("ms-word", "latte", 0x1e66f5, 1.0, "M2.5 3.13c0-.77.86-1.63 1.62-1.63h9.76c.76 0 1.62.86 1.62 1.63v9.75c0 .76-.86 1.62-1.62 1.62H4.13c-.77 0-1.63-.86-1.63-1.62"),
    ("ms-word", "latte", 0x1e66f5, 1.0, "m.5 5.5 1 5 1-5 1 5 .97-5m3.03 1h4m-4 3h4"),
    ("pdf", "latte", 0xd20f39, 1.0, "M2.8 14.34c1.81-1.25 3.02-3.16 3.91-5.5.9-2.33 1.86-4.33 1.44-6.63-.06-.36-.57-.73-.83-.7-1.02.06-.95 1.21-.85 1.9.24 1.71 1.56 3.7 2.84 5.56 1.27 1.87 2.32 2.16 3.78 2.26.5.03 1.25-.14 1.37-.58.77-2.8-9.02-.54-12.28 2.08-.4.33-.86 1-.6 1.46.2.36.87.4 1.23.15h0Z"),
    ("python", "latte", 0x1e66f5, 1.0, "M8.5 5.5h-3m6 0V3c0-.8-.7-1.5-1.5-1.5H7c-.8 0-1.5.7-1.5 1.5v2.5H3c-.8 0-1.5.7-1.5 1.5v2c0 .8.7 1.5 1.48 1.5"),
    ("python", "latte", 0xdf8e1d, 1.0, "M10.5 10.5h-3m-3 0V13c0 .8.7 1.5 1.5 1.5h3c.8 0 1.5-.7 1.5-1.5v-2.5H13c.8 0 1.5-.7 1.5-1.5V7c0-.8-.7-1.5-1.48-1.5H11.5c0 1.5 0 2-1 2h-2"),
    ("python", "latte", 0x1e66f5, 1.0, "M2.98 10.5H4.5c0-1.5 0-2 1-2h2M7.5 3.5v0"),
    ("python", "latte", 0xdf8e1d, 1.0, "m 8.5,12.5 v 0"),
    ("rust", "latte", 0xfe640b, 1.0, "M15.5 9.5Q8 13.505.5 9.5l1-1-1-2 2-.5V4.5h2l.5-2 1.5 1 1.5-2 1.5 2 1.5-1 .5 2h2V6l2 .5-1 2z"),
    ("rust", "latte", 0xfe640b, 1.0, "M6.5 7.5a1 1 0 01-1 1 1 1 0 01-1-1 1 1 0 011-1 1 1 0 011 1m5 0a1 1 0 01-1 1 1 1 0 01-1-1 1 1 0 011-1 1 1 0 011 1M4 11.02c-.67.37-1.5.98-1.5 2.23s1.22 1.22 2 1.25v-2M12 11c.67.37 1.5 1 1.5 2.25s-1.22 1.22-2 1.25v-2"),
    ("sass", "latte", 0xea76cb, 1.0, "M6.75 6.38c1.85 1.07 3.35.74 4.83-.2 1.5-.95 2.7-2.78 1.3-4.15-.7-.68-3.25-.8-5.62.19-2.36.99-4.59 3.02-4.74 4.11-.31 2.19 3.15 2.88 3.64 4.23s.28 1.98-.2 2.83c-.5.85-1.96 1.62-2.8.68-.83-.95 1.67-2.75 2.98-3.25 1.3-.5 3.1-.4 3.69.25.58.64-.07 1.79-.03 1.79"),
    ("terraform", "latte", 0x8839ef, 1.0, "m1.5 6 8 4.25 4-2.25m-12-2V1.5l8 4.25 4-2.25V8m-4-2.25v8.75M5.53 3.82 5.5 12.5l4 2"),
    ("toml", "latte", 0xe64553, 1.0, "M3.5 1.5h-2v13h2m9-13h2v13h-2m-8-11h7v3h-2v6h-3v-6h-2z"),
    ("typescript", "latte", 0x1e66f5, 1.0, "M4 1.5h8A2.5 2.5 0 0114.5 4v8a2.5 2.5 0 01-2.5 2.5H4A2.5 2.5 0 011.5 12V4A2.5 2.5 0 014 1.5"),
    ("typescript", "latte", 0x1e66f5, 1.0, "M12.5 8.75c0-.69-.54-1.25-1.2-1.25h-.6c-.66 0-1.2.56-1.2 1.25S10.04 10 10.7 10h.6c.66 0 1.2.56 1.2 1.25s-.54 1.25-1.2 1.25h-.6c-.66 0-1.2-.56-1.2-1.25m-3-3.75v5M5 7.5h3"),
    ("typescript-react", "latte", 0x1e66f5, 1.0, "M8 11.3c4.14 0 7.5-1.28 7.5-2.86S12.14 5.58 8 5.58.5 6.86.5 8.44s3.36 2.87 7.5 2.87Z"),
    ("typescript-react", "latte", 0x1e66f5, 1.0, "M5.52 9.87c2.07 3.6 4.86 5.86 6.23 5.07 1.37-.8.8-4.34-1.27-7.93S5.62 1.16 4.25 1.95s-.8 4.34 1.27 7.92"),
    ("typescript-react", "latte", 0x1e66f5, 1.0, "M5.52 7.01c-2.07 3.59-2.64 7.14-1.27 7.93s4.16-1.48 6.23-5.07c2.07-3.58 2.64-7.13 1.27-7.92-1.37-.8-4.16 1.47-6.23 5.06"),
    ("typescript-react", "latte", 0x1e66f5, 1.0, "M8.5 8.44a.5.5 0 01-.5.5.5.5 0 01-.5-.5.5.5 0 01.5-.5.5.5 0 01.5.5"),
    ("yaml", "latte", 0xd20f39, 1.0, "M2.5 1.5h3l3 4 3-4h3l-9 13h-3L7 8z"),
    ("go", "latte", 0x209fb5, 1.0, "m15.48 8.06-4.85.48m4.85-.48a4.98 4.98 0 01-4.54 5.42 5 5 0 112.95-8.66l-1.7 1.84a2.5 2.5 0 00-4.18 2.06c.05.57.3 1.1.69 1.51.25.27 1 .83 1.78.82.8-.02 1.58-.25 2.07-.81 0 0 .8-.96.68-1.88M2.5 8.5l-2 .01m1.5 2h1.5m-2-3.99 2-.02"),
];


fn parse_path(d: &str, k: f32) -> Path {
    let bytes = d.as_bytes();
    let mut i = 0usize;
    let mut path = Path::new();
    let (mut cx, mut cy) = (0.0f32, 0.0f32);
    let (mut sx, mut sy) = (0.0f32, 0.0f32);
    let mut cmd = b'M';
    let mut prev_ctrl: Option<(f32, f32)> = None;
    let num = |i: &mut usize| -> f32 {
        while *i < bytes.len() && (bytes[*i] == b' ' || bytes[*i] == b',') { *i += 1; }
        let start = *i;
        if *i < bytes.len() && (bytes[*i] == b'-' || bytes[*i] == b'+') { *i += 1; }
        let mut dot = false;
        while *i < bytes.len() && (bytes[*i].is_ascii_digit() || (bytes[*i] == b'.' && !dot)) {
            if bytes[*i] == b'.' { dot = true; }
            *i += 1;
        }
        d[start..*i].parse().unwrap_or(0.0)
    };
    while i < bytes.len() {
        while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b',') { i += 1; }
        if i >= bytes.len() { break; }
        if bytes[i].is_ascii_alphabetic() { cmd = bytes[i]; i += 1; }
        let rel = cmd.is_ascii_lowercase();
        let (ox, oy) = if rel { (cx, cy) } else { (0.0, 0.0) };
        match cmd.to_ascii_uppercase() {
            b'M' => {
                cx = num(&mut i) + ox; cy = num(&mut i) + oy;
                sx = cx; sy = cy;
                path.move_to(cx * k, cy * k);
                cmd = if rel { b'l' } else { b'L' };
                prev_ctrl = None;
            }
            b'L' => { cx = num(&mut i) + ox; cy = num(&mut i) + oy; path.line_to(cx * k, cy * k); prev_ctrl = None; }
            b'H' => { cx = num(&mut i) + ox; path.line_to(cx * k, cy * k); prev_ctrl = None; }
            b'V' => { cy = num(&mut i) + oy; path.line_to(cx * k, cy * k); prev_ctrl = None; }
            b'Q' => {
                let (qx, qy) = (num(&mut i) + ox, num(&mut i) + oy);
                cx = num(&mut i) + ox; cy = num(&mut i) + oy;
                path.quad_to(qx * k, qy * k, cx * k, cy * k);
                prev_ctrl = Some((qx, qy));
            }
            b'T' => {
                let (qx, qy) = prev_ctrl.map(|(px, py)| (2.0 * cx - px, 2.0 * cy - py)).unwrap_or((cx, cy));
                cx = num(&mut i) + ox; cy = num(&mut i) + oy;
                path.quad_to(qx * k, qy * k, cx * k, cy * k);
                prev_ctrl = Some((qx, qy));
            }
            b'C' => {
                let (x1, y1) = (num(&mut i) + ox, num(&mut i) + oy);
                let (x2, y2) = (num(&mut i) + ox, num(&mut i) + oy);
                cx = num(&mut i) + ox; cy = num(&mut i) + oy;
                path.cubic_to(x1 * k, y1 * k, x2 * k, y2 * k, cx * k, cy * k);
                prev_ctrl = Some((x2, y2));
            }
            b'S' => {
                let (x1, y1) = prev_ctrl.map(|(px, py)| (2.0 * cx - px, 2.0 * cy - py)).unwrap_or((cx, cy));
                let (x2, y2) = (num(&mut i) + ox, num(&mut i) + oy);
                cx = num(&mut i) + ox; cy = num(&mut i) + oy;
                path.cubic_to(x1 * k, y1 * k, x2 * k, y2 * k, cx * k, cy * k);
                prev_ctrl = Some((x2, y2));
            }
            b'A' => {
                let (rx, ry) = (num(&mut i), num(&mut i));
                let _rot = num(&mut i);
                // Arc flags are single digits and may be packed
                // against the endpoint (0 01.5 12): read one digit.
                let flag = |i: &mut usize| -> bool {
                    while *i < bytes.len() && (bytes[*i] == b' ' || bytes[*i] == b',') { *i += 1; }
                    let v = *i < bytes.len() && bytes[*i] == b'1';
                    if *i < bytes.len() && bytes[*i].is_ascii_digit() { *i += 1; }
                    v
                };
                let large = flag(&mut i);
                let sweep = flag(&mut i);
                let (ex, ey) = (num(&mut i) + ox, num(&mut i) + oy);
                // Endpoint-to-center arc, sampled as line segments.
                let (dx, dy) = ((cx - ex) / 2.0, (cy - ey) / 2.0);
                let (mut rx, mut ry) = (rx.max(0.01), ry.max(0.01));
                let lam = dx * dx / (rx * rx) + dy * dy / (ry * ry);
                if lam > 1.0 { let s = lam.sqrt(); rx *= s; ry *= s; }
                let numv = (rx * rx * ry * ry - rx * rx * dy * dy - ry * ry * dx * dx).max(0.0);
                let denv = rx * rx * dy * dy + ry * ry * dx * dx;
                let co = if denv > 0.0 { (numv / denv).sqrt() } else { 0.0 };
                let sign = if large != sweep { 1.0 } else { -1.0 };
                let ccx = sign * co * rx * dy / ry + (cx + ex) / 2.0;
                let ccy = -sign * co * ry * dx / rx + (cy + ey) / 2.0;
                let a0 = ((cy - ccy) / ry).atan2((cx - ccx) / rx);
                let a1 = ((ey - ccy) / ry).atan2((ex - ccx) / rx);
                let mut da = a1 - a0;
                if sweep && da < 0.0 { da += std::f32::consts::TAU; }
                if !sweep && da > 0.0 { da -= std::f32::consts::TAU; }
                let steps = ((da.abs() / 0.35).ceil() as usize).max(2);
                for s in 1..=steps {
                    let a = a0 + da * s as f32 / steps as f32;
                    path.line_to((ccx + rx * a.cos()) * k, (ccy + ry * a.sin()) * k);
                }
                cx = ex; cy = ey;
                prev_ctrl = None;
            }
            b'Z' => { path.close(); cx = sx; cy = sy; prev_ctrl = None; }
            _ => { i += 1; }
        }
    }
    path
}

/// getFileIcon(name, size) / FolderIcon.
pub fn draw_file_icon(ui: &mut Ui<'_>, name: &str, size: f32) {
    draw_named(ui, file_icon_name(name), size);
}

pub fn draw_folder_icon(ui: &mut Ui<'_>, open: bool, size: f32) {
    draw_named(ui, if open { "_folder_open" } else { "_folder" }, size);
}

fn draw_named(ui: &mut Ui<'_>, icon: &'static str, size: f32) {
    let theme = if crate::theme::is_dark() { "mocha" } else { "latte" };
    let k = size / 16.0;
    ui.canvas(size, size).pointer_events_none().paint(move |p| {
        // Parsed paths are cached: re-parsing SVG path data every frame
        // showed up in samply profiles (2026-12-30).
        thread_local! {
            static CACHE: std::cell::RefCell<Vec<(&'static str, &'static str, u32, Vec<(Path, u32, f32)>)>> =
                const { std::cell::RefCell::new(Vec::new()) };
        }
        CACHE.with(|c| {
            let mut c = c.borrow_mut();
            let key = k.to_bits();
            if !c.iter().any(|(n, t, kk, _)| *n == icon && *t == theme && *kk == key) {
                let paths: Vec<(Path, u32, f32)> = ICONS
                    .iter()
                    .filter(|(n, t, ..)| *n == icon && *t == theme)
                    .map(|(_, _, hex, width, d)| (parse_path(d, k), *hex, *width))
                    .collect();
                if c.len() > 256 { c.clear(); }
                c.push((icon, theme, key, paths));
            }
            if let Some((_, _, _, paths)) = c.iter().find(|(n, t, kk, _)| *n == icon && *t == theme && *kk == key) {
                for (path, hex, width) in paths {
                    let style = StrokeStyle::new(width * k).cap(LineCap::Round).join(LineJoin::Round);
                    p.stroke_path(path, style, Color::hex(*hex));
                }
            }
        });
    });
}

#[cfg(test)]
mod draw_tests {
    use super::*;
    #[test]
    fn icon_names() {
        assert_eq!(file_icon_name("main.rs"), "rust");
        assert_eq!(file_icon_name("Cargo.lock"), "lock");
        assert_eq!(file_icon_name("Dockerfile"), "docker");
        assert_eq!(file_icon_name("x.unknownext"), "_file");
        assert_eq!(file_icon_name("app.config.ts"), "config");
    }
    #[test]
    fn all_icons_have_both_themes() {
        for name in ["_file", "_folder", "rust", "typescript", "go"] {
            for theme in ["mocha", "latte"] {
                assert!(ICONS.iter().any(|(n, t, ..)| *n == name && *t == theme), "{name} {theme}");
            }
        }
    }
}

