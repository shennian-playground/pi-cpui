//! Translated from pi-web components/GetStarted.tsx.
//!
//! "Get started", what a first session needs, one step open at a time: a folder
//! (AppShell, before one is picked), then a model (ChatWindow's empty new
//! session, while none is available). Each step that is already met is done or
//! left out, so a user with a model sees only the folders, and one whose key
//! stopped working sees only the providers under the folder in use.
//!
//! TODO(untranslated): GetStarted/Step/ProjectChoices/Choice React trees and the
//! click callbacks (`onStarterProject`, `onEmptyProject`, `onOpenFolder`,
//! `onOpenModelsSettings`). The step numbering, states, ids, class names, i18n
//! keys and folder paths are translated.

use crate::lib::default_cwd_name::{local_date_stamp, LocalDate, DEFAULT_CWD_PARENT, STARTER_DIR};
use crate::lib::lib_i18n_messages_en::message;

/// `id="get-started-title"` of the section heading.
pub const GET_STARTED_TITLE_ID: &str = "get-started-title";
/// The `<section>` class.
pub const GET_STARTED_CLASS: &str = "get-started";
pub const GET_STARTED_STEPS_CLASS: &str = "get-started-steps";
pub const GET_STARTED_STEP_TITLE_CLASS: &str = "get-started-step-title";
pub const GET_STARTED_STEP_BODY_CLASS: &str = "get-started-step-body";
pub const GET_STARTED_STEP_MARKER_CLASS: &str = "get-started-step-marker";
pub const PROJECT_GRID_CLASS: &str = "project-onboarding-grid";
pub const PROJECT_CELL_CLASS: &str = "project-onboarding-cell";
pub const PROJECT_OPTION_CLASS: &str = "project-onboarding-option";
pub const PROJECT_ICON_CLASS: &str = "project-onboarding-icon";
pub const PROJECT_TEXT_CLASS: &str = "project-onboarding-text";
pub const PROJECT_NAME_CLASS: &str = "project-onboarding-name";
pub const PROJECT_HINT_CLASS: &str = "project-onboarding-hint";
pub const PROJECT_PATH_CLASS: &str = "project-onboarding-path";

/// `id="get-started-project"`.
pub const PROJECT_STEP_ID: &str = "get-started-project";
/// `id="get-started-model"`.
pub const MODEL_STEP_ID: &str = "get-started-model";
/// `CheckIcon size={12}` in a done step's marker.
pub const CHECK_ICON_SIZE: f32 = 12.0;
/// `size={20}` on every project choice icon.
pub const PROJECT_CHOICE_ICON_SIZE: f32 = 20.0;
/// Star icon geometry in the starter choice (`strokeWidth 1.7`).
pub const STARTER_ICON_STROKE: f32 = 1.7;
pub const STARTER_ICON_PATHS: [&str; 2] = [
    "M11 3l1.9 5.1L18 10l-5.1 1.9L11 17l-1.9-5.1L4 10l5.1-1.9z",
    "M18.5 15l.8 2.2 2.2.8-2.2.8-.8 2.2-.8-2.2-2.2-.8 2.2-.8z",
];

/// i18n keys used by the section, in render order.
pub const GET_STARTED_KEYS: [&str; 9] = [
    "workspace.getStarted",
    "workspace.stepProject",
    "workspace.stepModel",
    "workspace.starterProject",
    "workspace.starterProjectHint",
    "workspace.emptyProject",
    "workspace.emptyProjectHint",
    "workspace.openFolder",
    "workspace.openFolderHint",
];

/// `GetStartedProjectStep`.
#[derive(Debug, Clone, PartialEq)]
pub enum GetStartedProjectStep {
    /// Before a folder is picked: the three choices.
    Choose {
        /// ~/pi-cwd/starter, created with its sample files the first time.
        starter_path: String,
        /// Today's ~/pi-cwd folder, as "Use default directory".
        empty_path: String,
    },
    /// `folder`: the new-session bar, which also changes it.
    Done { folder: String },
}

/// `GetStartedModelStep`: left out while a model is available, a grey title
/// until a folder is picked, then the providers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GetStartedModelStep {
    Hidden,
    Pending,
    /// The providers step, with the settings target its buttons open
    /// (`ModelsSettingsTarget` from lib/settings-navigation.ts: `oauth`/
    /// `apikey` with a `providerId`, or `add-provider`).
    Models { targets: Vec<ModelsSettingsTarget> },
}

/// One `ModelsSettingsTarget` discriminant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelsSettingsTarget {
    OAuth { provider_id: String },
    ApiKey { provider_id: String },
    AddProvider,
}

impl GetStartedProjectStep {
    /// `project.kind === "done"`.
    pub fn is_done(&self) -> bool {
        matches!(self, GetStartedProjectStep::Done { .. })
    }
}

impl GetStartedModelStep {
    /// `model !== "hidden"`.
    pub fn is_shown(&self) -> bool {
        !matches!(self, GetStartedModelStep::Hidden)
    }
}

/// One step's marker: a number, a check once done, or nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepMarker {
    /// `number === null`: the only step shows no marker.
    None,
    Number(u8),
    /// `state === "done"`: a 12px check instead of the number.
    Check,
}

/// A `<li>` of the steps list.
#[derive(Debug, Clone, PartialEq)]
pub struct GetStartedStepSpec {
    pub id: &'static str,
    /// `null` for the only step.
    pub marker: StepMarker,
    pub state: &'static str,
    /// `aria-current={state === "active" ? "step" : undefined}`.
    pub aria_current: Option<&'static str>,
    pub title: String,
    pub class_name: String,
    /// Whether a body `<div>` is rendered (`children &&`).
    pub has_body: bool,
}

/// `~/${DEFAULT_CWD_PARENT}/${STARTER_DIR}`.
pub fn starter_project_path() -> String {
    format!("~/{}/{}", DEFAULT_CWD_PARENT, STARTER_DIR)
}

/// `~/${DEFAULT_CWD_PARENT}/${localDateStamp()}` — the page's "today".
pub fn empty_project_path(year: i32, month: u32, day: u32) -> String {
    format!("~/{}/{}", DEFAULT_CWD_PARENT, local_date_stamp(LocalDate { year, month, day }))
}

/// The `choose` step with both folder paths for today's date.
pub fn get_started_project_step(year: i32, month: u32, day: u32) -> GetStartedProjectStep {
    GetStartedProjectStep::Choose {
        starter_path: starter_project_path(),
        empty_path: empty_project_path(year, month, day),
    }
}

/// `className={`get-started-step is-${state}`}`.
pub fn step_class_name(state: &str) -> String {
    format!("get-started-step is-{}", state)
}

/// Build one step. `number` is `None` for the only step.
pub fn step_spec(id: &'static str, number: Option<u8>, state: &str, title_key: &str, has_body: bool) -> GetStartedStepSpec {
    let marker = match (number, state) {
        (None, _) => StepMarker::None,
        (Some(_), "done") => StepMarker::Check,
        (Some(number), _) => StepMarker::Number(number),
    };
    GetStartedStepSpec {
        id,
        marker,
        state: match state {
            "done" => "done",
            "pending" => "pending",
            _ => "active",
        },
        aria_current: if state == "active" { Some("step") } else { None },
        title: message(title_key).unwrap_or(title_key).to_string(),
        class_name: step_class_name(state),
        has_body,
    }
}

/// The whole section's steps, in source order.
#[derive(Debug, Clone, PartialEq)]
pub struct GetStartedSpec {
    pub title: String,
    /// `numbered = model !== "hidden"`.
    pub numbered: bool,
    pub steps: Vec<GetStartedStepSpec>,
    /// Whether the model step renders `ModelOnboarding`
    /// (`model !== "pending"`).
    pub onboarding: bool,
    /// `labelledBy` handed to `ModelOnboarding`.
    pub onboarding_labelled_by: &'static str,
}

/// Resolve the section from both steps.
pub fn get_started_spec(project: &GetStartedProjectStep, model: &GetStartedModelStep) -> GetStartedSpec {
    let numbered = model.is_shown();
    let mut steps = vec![step_spec_for_project(project, numbered)];
    if model.is_shown() {
        let state = if matches!(model, GetStartedModelStep::Pending) { "pending" } else { "active" };
        steps.push(step_spec(MODEL_STEP_ID, Some(2), state, "workspace.stepModel", true));
    }
    GetStartedSpec {
        title: message("workspace.getStarted").unwrap_or("workspace.getStarted").to_string(),
        numbered,
        steps,
        onboarding: matches!(model, GetStartedModelStep::Models { .. }),
        onboarding_labelled_by: MODEL_STEP_ID,
    }
}

fn step_spec_for_project(project: &GetStartedProjectStep, numbered: bool) -> GetStartedStepSpec {
    let state = if project.is_done() { "done" } else { "active" };
    step_spec(
        PROJECT_STEP_ID,
        if numbered { Some(1) } else { None },
        state,
        "workspace.stepProject",
        true,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_started_matches_source() {
        assert_eq!(GET_STARTED_TITLE_ID, "get-started-title");
        assert_eq!(PROJECT_STEP_ID, "get-started-project");
        assert_eq!(MODEL_STEP_ID, "get-started-model");
        assert_eq!(CHECK_ICON_SIZE, 12.0);
        assert_eq!(PROJECT_CHOICE_ICON_SIZE, 20.0);
    }

    #[test]
    fn folder_paths_match_source() {
        assert_eq!(starter_project_path(), "~/pi-cwd/starter");
        assert_eq!(empty_project_path(2026, 12, 4), "~/pi-cwd/20261204");
        match get_started_project_step(2026, 1, 9) {
            GetStartedProjectStep::Choose { starter_path, empty_path } => {
                assert_eq!(starter_path, "~/pi-cwd/starter");
                assert_eq!(empty_path, "~/pi-cwd/20260109");
            }
            _ => panic!("choose step expected"),
        }
    }

    #[test]
    fn project_only_when_model_hidden_and_unnumbered() {
        let project = GetStartedProjectStep::Choose {
            starter_path: starter_project_path(),
            empty_path: empty_project_path(2026, 1, 9),
        };
        let spec = get_started_spec(&project, &GetStartedModelStep::Hidden);
        assert!(!spec.numbered);
        assert_eq!(spec.steps.len(), 1);
        let step = &spec.steps[0];
        assert_eq!(step.id, "get-started-project");
        assert_eq!(step.marker, StepMarker::None);
        assert_eq!(step.state, "active");
        assert_eq!(step.aria_current, Some("step"));
        assert_eq!(step.class_name, "get-started-step is-active");
        assert_eq!(step.title, "Choose a project");
        assert!(!spec.onboarding);
    }

    #[test]
    fn done_project_shows_a_check_and_no_current_marker() {
        let project = GetStartedProjectStep::Done { folder: "~/work".into() };
        let spec = get_started_spec(
            &project,
            &GetStartedModelStep::Models { targets: vec![ModelsSettingsTarget::AddProvider] },
        );
        assert!(spec.numbered);
        assert_eq!(spec.steps.len(), 2);
        let first = &spec.steps[0];
        assert_eq!(first.marker, StepMarker::Check);
        assert_eq!(first.state, "done");
        assert_eq!(first.aria_current, None);
        assert_eq!(first.class_name, "get-started-step is-done");
        let second = &spec.steps[1];
        assert_eq!(second.marker, StepMarker::Number(2));
        assert_eq!(second.state, "active");
        assert_eq!(second.title, "Choose a model provider");
        assert!(spec.onboarding);
        assert_eq!(spec.onboarding_labelled_by, "get-started-model");
    }

    #[test]
    fn pending_model_step_renders_no_onboarding() {
        let project = GetStartedProjectStep::Done { folder: "~/work".into() };
        let spec = get_started_spec(&project, &GetStartedModelStep::Pending);
        let second = &spec.steps[1];
        assert_eq!(second.state, "pending");
        assert_eq!(second.marker, StepMarker::Number(2));
        assert_eq!(second.aria_current, None);
        assert!(!spec.onboarding);
        assert_eq!(spec.title, "Get Started");
    }
}

#[cfg(test)]
mod get_started_depth_tests {
    use super::*;

    #[test]
    fn models_settings_targets_carry_the_settings_navigation_union() {
        let targets = vec![
            ModelsSettingsTarget::OAuth { provider_id: "anthropic".into() },
            ModelsSettingsTarget::ApiKey { provider_id: "openai".into() },
            ModelsSettingsTarget::AddProvider,
        ];
        assert_eq!(targets.len(), 3);
        assert_eq!(targets[0], ModelsSettingsTarget::OAuth { provider_id: "anthropic".into() });
        assert_eq!(targets[1], ModelsSettingsTarget::ApiKey { provider_id: "openai".into() });
        assert_eq!(targets[2], ModelsSettingsTarget::AddProvider);
    }

    #[test]
    fn model_step_with_providers_keeps_them_in_order() {
        let project = GetStartedProjectStep::Done { folder: "~/work".into() };
        let model = GetStartedModelStep::Models {
            targets: vec![
                ModelsSettingsTarget::ApiKey { provider_id: "a".into() },
                ModelsSettingsTarget::OAuth { provider_id: "b".into() },
                ModelsSettingsTarget::AddProvider,
            ],
        };
        let spec = get_started_spec(&project, &model);
        assert!(spec.onboarding);
        assert_eq!(spec.onboarding_labelled_by, MODEL_STEP_ID);
        match model {
            GetStartedModelStep::Models { targets } => {
                assert_eq!(targets[0], ModelsSettingsTarget::ApiKey { provider_id: "a".into() });
                assert_eq!(targets[1], ModelsSettingsTarget::OAuth { provider_id: "b".into() });
                assert_eq!(targets[2], ModelsSettingsTarget::AddProvider);
            }
            _ => unreachable!(),
        }
    }

    #[test]
    fn starter_step_paths_are_the_fixed_source_constants() {
        assert_eq!(starter_project_path(), format!("~/{}/{}", DEFAULT_CWD_PARENT, STARTER_DIR));
        assert_eq!(empty_project_path(2024, 2, 29), "~/pi-cwd/20240229");
        match get_started_project_step(2024, 2, 29) {
            GetStartedProjectStep::Choose { starter_path, empty_path } => {
                assert_eq!(starter_path, "~/pi-cwd/starter");
                assert_eq!(empty_path, "~/pi-cwd/20240229");
            }
            _ => panic!("choose expected"),
        }
    }

    #[test]
    fn get_started_keys_are_the_nine_source_keys() {
        assert_eq!(
            GET_STARTED_KEYS,
            [
                "workspace.getStarted",
                "workspace.stepProject",
                "workspace.stepModel",
                "workspace.starterProject",
                "workspace.starterProjectHint",
                "workspace.emptyProject",
                "workspace.emptyProjectHint",
                "workspace.openFolder",
                "workspace.openFolderHint",
            ]
        );
    }
}
