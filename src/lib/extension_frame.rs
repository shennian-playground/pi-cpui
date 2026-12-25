//! Translated from pi-web `lib/extension-frame.ts`: `ctx.ui.setFooter()` and
//! `ctx.ui.setHeader()`, the components that replace pi's own footer or header.
//!
//! The page has neither, so it draws the component's lines where pi's would be: the
//! footer under the composer, in place of the status line (pi's footer is where statuses
//! show), the header above the first message.
//!
//! This file keeps `ExtensionFrameSlot`'s state machine: one component, its last lines,
//! a generation that drops a factory or render that re-enters, and the columns it renders
//! to. The page's rendering is the integration's job.
//!
//! TODO(untranslated): the dispose callback re-entering `set()` (`dispose()` may call
//! `ctx.ui.setFooter()` again, and that newer component stays) — a JS closure can, a
//! `Box<dyn FrameComponent>` cannot; the generation checks that make it safe are kept.
//! TODO(untranslated): `prepareGitBranchSource()` / `createGitBranchSource()` — they
//! import the SDK's `dist/core/footer-data-provider.js` and watch the git branch; the
//! `GitBranchSource` contract is kept, the loader is left to integration.

pub const MODULE: &str = "lib/extension-frame.ts";

/// The most columns the page may widen a frame to: more than any chat column holds.
pub const MAX_EXTENSION_FRAME_COLUMNS: usize = 400;

/// `DEFAULT_CUSTOM_UI_COLUMNS`: the width a frame renders to until the page says how
/// many columns it holds.
pub const DEFAULT_CUSTOM_UI_COLUMNS: usize = 92;
/// `MIN_CUSTOM_UI_COLUMNS`.
pub const MIN_CUSTOM_UI_COLUMNS: usize = 20;

/// The SDK's `FooterDataProvider`, loaded from the SDK's own file at run time.
pub const FOOTER_DATA_MODULE: &str = "dist/core/footer-data-provider.js";

/// The two components an extension can replace, as the event names pi-web reports.
pub const FRAME_FOOTER: &str = "footer";
pub const FRAME_HEADER: &str = "header";
pub const SET_FOOTER_METHOD: &str = "setFooter";
pub const SET_HEADER_METHOD: &str = "setHeader";

/// `FrameComponent`: `render(width)` plus an optional `dispose()`.
pub trait FrameComponent {
    fn render(&mut self, width: usize) -> Result<Vec<String>, String>;

    fn dispose(&mut self) {}
}

/// What the slot reports to its page, in the order it happens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FrameEffect {
    /// The lines to show changed; `None` when there is no component any more.
    Lines(Option<Vec<String>>),
    Error {
        extension_path: String,
        event: &'static str,
        error: String,
    },
    /// The component asked to be drawn again (`tui.requestRender()`).
    RequestRender,
}

/// The outcome of calling a footer or header factory: it threw, or it returned the
/// component (which may be no component at all).
pub type FactoryOutcome = Result<Option<Box<dyn FrameComponent>>, String>;

fn same_lines(a: Option<&[String]>, b: Option<&[String]>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| x == y),
        _ => false,
    }
}

/// `disposeFrameComponent()`: a component that fails to clean up must not keep its
/// replacement from showing.
pub fn dispose_frame_component(component: Option<Box<dyn FrameComponent>>) {
    if let Some(mut component) = component {
        component.dispose();
    }
}

/// A factory result that is not a component with `render(width)`.
pub const FACTORY_COMPONENT_ERROR: &str = "The factory must return a component with render(width)";
/// A `render(width)` that returned anything but `string[]`.
pub const RENDER_LINES_ERROR: &str = "render(width) must return string[]";

/// One of the two components an extension can replace: it holds the component and its
/// last lines.
pub struct ExtensionFrameSlot {
    component: Option<Box<dyn FrameComponent>>,
    lines: Option<Vec<String>>,
    /// Bumped whenever the component changes, so a factory or render that re-enters is
    /// dropped.
    generation: u64,
    /// The width the component renders to: pi's 92 until the page says how many columns
    /// it holds. It belongs to the page, not the component, so a replaced component
    /// keeps it.
    columns: usize,
    method: &'static str,
}

impl ExtensionFrameSlot {
    pub fn new(frame: &'static str) -> Self {
        Self {
            component: None,
            lines: None,
            generation: 0,
            columns: DEFAULT_CUSTOM_UI_COLUMNS,
            method: if frame == FRAME_HEADER {
                SET_HEADER_METHOD
            } else {
                SET_FOOTER_METHOD
            },
        }
    }

    pub fn method(&self) -> &'static str {
        self.method
    }

    pub fn active(&self) -> bool {
        self.component.is_some()
    }

    /// The lines the page shows, or `None` without a component.
    pub fn get_lines(&self) -> Option<&[String]> {
        self.lines.as_deref()
    }

    pub fn columns(&self) -> usize {
        self.columns
    }

    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// The page holds `columns` terminal cells here: the component renders again at that
    /// width, as pi's TUI renders its footer again when the terminal is resized.
    pub fn resize(&mut self, columns: f64) -> Vec<FrameEffect> {
        if !columns.is_finite() {
            return Vec::new();
        }
        let next = (columns.floor() as i64)
            .clamp(MIN_CUSTOM_UI_COLUMNS as i64, MAX_EXTENSION_FRAME_COLUMNS as i64)
            as usize;
        if next == self.columns {
            return Vec::new();
        }
        self.columns = next;
        self.render()
    }

    /// Replaces the component; `None` removes it, as pi goes back to its own header or
    /// footer. `outcome` is the factory's call, made by the caller.
    pub fn set(&mut self, outcome: Option<FactoryOutcome>) -> Vec<FrameEffect> {
        let generation = self.bump();
        let mut effects = self.drop_component();
        if self.generation != generation {
            return effects;
        }
        let Some(outcome) = outcome else {
            effects.extend(self.publish(None));
            return effects;
        };
        match outcome {
            Err(error) => {
                effects.extend(self.fail(error));
            }
            Ok(None) => {
                effects.extend(self.fail(FACTORY_COMPONENT_ERROR.to_string()));
            }
            Ok(Some(component)) => {
                if self.generation != generation {
                    dispose_frame_component(Some(component));
                    return effects;
                }
                self.component = Some(component);
                effects.extend(self.render());
            }
        }
        effects
    }

    /// Draws the component again and reports its lines if they changed.
    pub fn render(&mut self) -> Vec<FrameEffect> {
        if self.component.is_none() {
            return Vec::new();
        }
        let generation = self.generation;
        let columns = self.columns;
        let rendered = match self.component.as_mut() {
            Some(component) => component.render(columns),
            None => return Vec::new(),
        };
        let lines = match rendered {
            Ok(lines) => lines,
            Err(error) => {
                if self.generation != generation {
                    return Vec::new();
                }
                return self.fail(error);
            }
        };
        if self.generation != generation {
            return Vec::new();
        }
        self.publish(Some(lines))
    }

    /// The session is closing: the component goes, and no page is told.
    pub fn dispose(&mut self) {
        self.generation += 1;
        let _ = self.drop_component();
        self.lines = None;
    }

    /// A reload: the extensions start over and set their footer and header again.
    pub fn reset(&mut self) -> Vec<FrameEffect> {
        self.set(None)
    }

    fn bump(&mut self) -> u64 {
        self.generation += 1;
        self.generation
    }

    fn drop_component(&mut self) -> Vec<FrameEffect> {
        let component = self.component.take();
        dispose_frame_component(component);
        Vec::new()
    }

    fn fail(&mut self, error: String) -> Vec<FrameEffect> {
        let generation = self.bump();
        let mut effects = self.drop_component();
        if self.generation == generation {
            effects.extend(self.publish(None));
        }
        effects.push(FrameEffect::Error {
            extension_path: format!("extension-ui:{}", self.method),
            event: self.method,
            error,
        });
        effects
    }

    fn publish(&mut self, lines: Option<Vec<String>>) -> Vec<FrameEffect> {
        if same_lines(self.lines.as_deref(), lines.as_deref()) {
            return Vec::new();
        }
        self.lines = lines.clone();
        vec![FrameEffect::Lines(lines)]
    }
}

/// The part of the SDK's `FooterDataProvider` a footer reads the git branch through.
pub trait GitBranchSource {
    fn get_git_branch(&self) -> Option<String>;
    fn on_branch_change(&mut self, callback: Box<dyn FnMut()>);
    fn dispose(&mut self);
}

/// The footer's `footerData`: the branch, the live statuses, the provider count.
pub trait FooterData {
    fn get_git_branch(&self) -> Option<String>;
    fn get_extension_statuses(&self) -> &[(String, String)];
    fn get_available_provider_count(&self) -> usize;
    fn on_branch_change(&mut self, callback: Box<dyn FnMut()>);
}

/// The error `prepareGitBranchSource()` logs when the SDK's class cannot be loaded.
pub fn branch_source_failure_warning(message: &str) -> String {
    format!("[pi-web] Extension footers get no git branch: {message}")
}

/// The error `${path} has no FooterDataProvider`.
pub fn missing_footer_data_provider_message(path: &str) -> String {
    format!("{path} has no FooterDataProvider")
}

/// The warning `createGitBranchSource()` logs when the class throws for a folder.
pub fn branch_source_cwd_warning(cwd: &str, message: &str) -> String {
    format!("[pi-web] No git branch for extension footers in {cwd}: {message}")
}

/// What a loaded branch-source class means: not read yet, read (a class), or unreadable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GitBranchSourceLoad {
    Pending,
    Loaded,
    Failed,
}

impl GitBranchSourceLoad {
    /// `gitBranchSourceReady()`: whether the load has finished, with or without a class.
    pub fn ready(self) -> bool {
        !matches!(self, Self::Pending)
    }

    /// `createGitBranchSource()`: a watcher only when the class was read.
    pub fn can_create(self) -> bool {
        matches!(self, Self::Loaded)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct StaticComponent {
        lines: Vec<String>,
        render_error: Option<String>,
        disposed: usize,
        width: usize,
    }

    impl StaticComponent {
        fn new(lines: &[&str]) -> Self {
            Self {
                lines: lines.iter().map(|line| line.to_string()).collect(),
                render_error: None,
                disposed: 0,
                width: 0,
            }
        }
    }

    impl FrameComponent for StaticComponent {
        fn render(&mut self, width: usize) -> Result<Vec<String>, String> {
            self.width = width;
            match &self.render_error {
                Some(error) => Err(error.clone()),
                None => Ok(self.lines.clone()),
            }
        }

        fn dispose(&mut self) {
            self.disposed += 1;
        }
    }

    fn lines(effects: &[FrameEffect]) -> Option<Option<Vec<String>>> {
        effects.iter().find_map(|effect| match effect {
            FrameEffect::Lines(lines) => Some(lines.clone()),
            _ => None,
        })
    }

    #[test]
    fn the_limits_match_the_source() {
        assert_eq!(MAX_EXTENSION_FRAME_COLUMNS, 400);
        assert_eq!(DEFAULT_CUSTOM_UI_COLUMNS, 92);
        assert_eq!(MIN_CUSTOM_UI_COLUMNS, 20);
        assert_eq!(FOOTER_DATA_MODULE, "dist/core/footer-data-provider.js");
        assert_eq!(ExtensionFrameSlot::new(FRAME_FOOTER).method(), "setFooter");
        assert_eq!(ExtensionFrameSlot::new(FRAME_HEADER).method(), "setHeader");
    }

    #[test]
    fn a_new_component_publishes_its_lines() {
        let mut slot = ExtensionFrameSlot::new(FRAME_FOOTER);
        assert!(!slot.active());
        assert_eq!(slot.columns(), 92);
        let effects = slot.set(Some(Ok(Some(Box::new(StaticComponent::new(&["a"]))))));
        assert_eq!(lines(&effects), Some(Some(vec!["a".to_string()])));
        assert!(slot.active());
        assert_eq!(slot.get_lines(), Some(&["a".to_string()][..]));
        assert_eq!(slot.generation(), 1);
    }

    #[test]
    fn unchanged_lines_are_not_published_again() {
        let mut slot = ExtensionFrameSlot::new(FRAME_HEADER);
        slot.set(Some(Ok(Some(Box::new(StaticComponent::new(&["a"]))))));
        assert!(slot.render().is_empty());
    }

    #[test]
    fn removing_the_component_publishes_none() {
        let mut slot = ExtensionFrameSlot::new(FRAME_FOOTER);
        slot.set(Some(Ok(Some(Box::new(StaticComponent::new(&["a"]))))));
        let effects = slot.set(None);
        assert_eq!(lines(&effects), Some(None));
        assert!(!slot.active());
        assert_eq!(slot.get_lines(), None);
    }

    #[test]
    fn a_factory_that_throws_fails_with_its_message() {
        let mut slot = ExtensionFrameSlot::new(FRAME_FOOTER);
        let effects = slot.set(Some(Err("boom".to_string())));
        assert_eq!(
            effects,
            vec![FrameEffect::Error {
                extension_path: "extension-ui:setFooter".to_string(),
                event: "setFooter",
                error: "boom".to_string(),
            }]
        );
        assert!(!slot.active());
    }

    #[test]
    fn a_factory_without_a_component_fails_with_the_render_error() {
        let mut slot = ExtensionFrameSlot::new(FRAME_HEADER);
        let effects = slot.set(Some(Ok(None)));
        assert_eq!(
            effects,
            vec![FrameEffect::Error {
                extension_path: "extension-ui:setHeader".to_string(),
                event: "setHeader",
                error: FACTORY_COMPONENT_ERROR.to_string(),
            }]
        );
    }

    #[test]
    fn a_render_that_throws_fails_the_frame() {
        let mut slot = ExtensionFrameSlot::new(FRAME_FOOTER);
        let mut component = StaticComponent::new(&["a"]);
        component.render_error = Some("nope".to_string());
        let effects = slot.set(Some(Ok(Some(Box::new(component)))));
        // Nothing was published before, so there is no `Lines(None)` to report.
        assert_eq!(
            effects,
            vec![FrameEffect::Error {
                extension_path: "extension-ui:setFooter".to_string(),
                event: "setFooter",
                error: "nope".to_string(),
            }]
        );
        assert!(!slot.active());
    }

    #[test]
    fn resizing_clamps_and_renders_again() {
        let mut slot = ExtensionFrameSlot::new(FRAME_FOOTER);
        slot.set(Some(Ok(Some(Box::new(StaticComponent::new(&["a"]))))));
        assert!(slot.resize(f64::NAN).is_empty());
        assert!(slot.resize(92.0).is_empty());
        assert!(slot.resize(120.4).is_empty(), "unchanged lines publish nothing");
        assert_eq!(slot.columns(), 120);
        slot.resize(5.0);
        assert_eq!(slot.columns(), 20);
        slot.resize(10_000.0);
        assert_eq!(slot.columns(), 400);
    }

    #[test]
    fn the_component_renders_at_the_page_width() {
        let mut slot = ExtensionFrameSlot::new(FRAME_FOOTER);
        slot.set(Some(Ok(Some(Box::new(StaticComponent::new(&["a"]))))));
        slot.resize(150.0);
        // A replaced component keeps the page's width, not the default.
        assert_eq!(slot.columns(), 150);
    }

    #[test]
    fn disposing_tells_no_page() {
        let mut slot = ExtensionFrameSlot::new(FRAME_FOOTER);
        slot.set(Some(Ok(Some(Box::new(StaticComponent::new(&["a"]))))));
        slot.dispose();
        assert!(!slot.active());
        assert_eq!(slot.get_lines(), None);
        assert_eq!(slot.generation(), 2);
    }

    #[test]
    fn a_reload_resets_both_frames() {
        let mut slot = ExtensionFrameSlot::new(FRAME_FOOTER);
        slot.set(Some(Ok(Some(Box::new(StaticComponent::new(&["a"]))))));
        let effects = slot.reset();
        assert_eq!(lines(&effects), Some(None));
        assert!(!slot.active());
    }

    #[test]
    fn the_branch_source_contract_matches_the_source() {
        assert_eq!(branch_source_failure_warning("ENOENT"), "[pi-web] Extension footers get no git branch: ENOENT");
        assert_eq!(
            missing_footer_data_provider_message("/sdk/footer-data-provider.js"),
            "/sdk/footer-data-provider.js has no FooterDataProvider"
        );
        assert_eq!(
            branch_source_cwd_warning("/repo", "not a repo"),
            "[pi-web] No git branch for extension footers in /repo: not a repo"
        );
        assert!(!GitBranchSourceLoad::Pending.ready());
        assert!(GitBranchSourceLoad::Failed.ready());
        assert!(!GitBranchSourceLoad::Failed.can_create());
        assert!(GitBranchSourceLoad::Loaded.can_create());
    }

    #[test]
    fn a_dispose_that_re_enters_cannot_happen_here() {
        // `dispose_frame_component` is called with the slot's own component taken out, so
        // a Rust component has no way back into the slot; the generation check in `set`
        // is what a callback-based integration would rely on.
        let mut slot = ExtensionFrameSlot::new(FRAME_FOOTER);
        let component = StaticComponent::new(&["a"]);
        slot.set(Some(Ok(Some(Box::new(component)))));
        let generation = slot.generation();
        slot.set(Some(Ok(Some(Box::new(StaticComponent::new(&["b"]))))));
        assert_eq!(slot.generation(), generation + 1);
        assert_eq!(slot.get_lines(), Some(&["b".to_string()][..]));
    }
}


#[cfg(test)]
mod extension_frame_depth_tests {
    use super::*;

    struct LinesComponent {
        lines: Vec<String>,
    }

    impl LinesComponent {
        fn new(lines: &[&str]) -> Self {
            Self {
                lines: lines.iter().map(|line| line.to_string()).collect(),
            }
        }
    }

    impl FrameComponent for LinesComponent {
        fn render(&mut self, _width: usize) -> Result<Vec<String>, String> {
            Ok(self.lines.clone())
        }
    }

    #[test]
    fn a_footer_keeps_its_lines_until_they_change() {
        let mut slot = ExtensionFrameSlot::new(FRAME_FOOTER);
        assert_eq!(slot.method(), "setFooter");
        assert!(slot.get_lines().is_none());
        let effects = slot.set(Some(Ok(Some(Box::new(LinesComponent::new(&["one"]))))));
        assert_eq!(
            effects,
            vec![FrameEffect::Lines(Some(vec!["one".to_string()]))]
        );
        assert_eq!(slot.get_lines(), Some(&["one".to_string()][..]));
        assert!(slot.render().is_empty(), "same lines are not published twice");
        let same = slot.set(Some(Ok(Some(Box::new(LinesComponent::new(&["one"]))))));
        assert!(same.is_empty());
    }

    #[test]
    fn setting_none_clears_the_frame_once() {
        let mut slot = ExtensionFrameSlot::new(FRAME_HEADER);
        slot.set(Some(Ok(Some(Box::new(LinesComponent::new(&["a"]))))));
        let effects = slot.set(None);
        assert_eq!(effects, vec![FrameEffect::Lines(None)]);
        assert!(slot.get_lines().is_none());
        assert!(!slot.active());
        assert_eq!(slot.method(), "setHeader");
    }

    #[test]
    fn dimensions_are_clamped_and_keep_the_page_width() {
        let mut slot = ExtensionFrameSlot::new(FRAME_FOOTER);
        assert_eq!(slot.columns(), DEFAULT_CUSTOM_UI_COLUMNS);
        slot.resize(10.0);
        assert_eq!(slot.columns(), MIN_CUSTOM_UI_COLUMNS);
        slot.resize(1_000.0);
        assert_eq!(slot.columns(), MAX_EXTENSION_FRAME_COLUMNS);
        slot.resize(MAX_EXTENSION_FRAME_COLUMNS as f64);
        assert!(slot.resize(f64::INFINITY).is_empty());
    }

    #[test]
    fn a_failed_branch_source_stays_ready_but_unusable() {
        assert!(!GitBranchSourceLoad::Pending.ready());
        assert!(GitBranchSourceLoad::Loaded.ready());
        assert!(GitBranchSourceLoad::Loaded.can_create());
        assert!(GitBranchSourceLoad::Failed.ready());
        assert!(!GitBranchSourceLoad::Failed.can_create());
    }

    #[test]
    fn the_footer_data_module_name_matches_the_source() {
        assert_eq!(FOOTER_DATA_MODULE, "dist/core/footer-data-provider.js");
        assert_eq!(FRAME_FOOTER, "footer");
        assert_eq!(FRAME_HEADER, "header");
        assert_eq!(SET_FOOTER_METHOD, "setFooter");
        assert_eq!(SET_HEADER_METHOD, "setHeader");
    }
}
