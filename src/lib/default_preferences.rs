//! Translated from pi-web lib/default-preferences.ts.
//!
//! What the model and reasoning selectors' "save as default" action writes.
//!
//! TODO(untranslated): writeDefaultPreferences — `SettingsManager`
//! (`drainErrors`, `setDefaultModelAndProvider`, `setDefaultThinkingLevel`,
//! `flush`) is the pi SDK host dependency. The shadowing checks and the write
//! ordering are translated as pure decisions.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DefaultModel {
    pub provider: String,
    pub model_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DefaultPreferencesEdit {
    pub model: Option<DefaultModel>,
    pub thinking_level: Option<String>,
}

/// The project settings keys this module reads; only their presence matters.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProjectSettings {
    pub default_provider: Option<String>,
    pub default_model: Option<String>,
    pub default_thinking_level: Option<String>,
}

/// `shadowingProjectKeys`: a project value wins over the global write, so the
/// route refuses and names these keys instead.
pub fn shadowing_project_keys(project: &ProjectSettings, edit: &DefaultPreferencesEdit) -> Vec<&'static str> {
    let mut keys = Vec::new();
    if edit.model.is_some() {
        if project.default_provider.is_some() {
            keys.push("defaultProvider");
        }
        if project.default_model.is_some() {
            keys.push("defaultModel");
        }
    }
    if edit.thinking_level.is_some() && project.default_thinking_level.is_some() {
        keys.push("defaultThinkingLevel");
    }
    keys
}

/// `projectSettingsPath(cwd)`: the display form of `.pi/settings.json`.
pub fn project_settings_path(cwd: &str) -> String {
    let joined = format!("{}/.pi/settings.json", cwd.trim_end_matches('/'));
    crate::lib::display_path::shorten_path(&joined)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettingsLoadError {
    pub scope: String,
    pub error: String,
}

/// The pre-write check: a global settings load error must be thrown, never
/// silently followed by a write `SettingsManager` would skip.
pub fn global_load_error(errors: &[SettingsLoadError]) -> Option<&SettingsLoadError> {
    errors.iter().find(|entry| entry.scope == "global")
}

/// The post-flush check: any drained error is thrown (the first one).
pub fn first_drained_error(errors: &[SettingsLoadError]) -> Option<&SettingsLoadError> {
    errors.first()
}

/// The write order `writeDefaultPreferences` uses once loading succeeded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PreferenceWrite {
    Model { provider: String, model_id: String },
    ThinkingLevel { level: String },
}

pub fn preference_writes(edit: &DefaultPreferencesEdit) -> Vec<PreferenceWrite> {
    let mut writes = Vec::new();
    if let Some(model) = &edit.model {
        writes.push(PreferenceWrite::Model {
            provider: model.provider.clone(),
            model_id: model.model_id.clone(),
        });
    }
    if let Some(level) = &edit.thinking_level {
        writes.push(PreferenceWrite::ThinkingLevel { level: level.clone() });
    }
    writes
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model_edit() -> DefaultPreferencesEdit {
        DefaultPreferencesEdit {
            model: Some(DefaultModel { provider: "anthropic".into(), model_id: "claude".into() }),
            thinking_level: None,
        }
    }

    #[test]
    fn model_edit_is_shadowed_by_either_project_model_key() {
        let mut project = ProjectSettings::default();
        assert!(shadowing_project_keys(&project, &model_edit()).is_empty());
        project.default_provider = Some("x".into());
        assert_eq!(shadowing_project_keys(&project, &model_edit()), vec!["defaultProvider"]);
        project.default_model = Some("y".into());
        assert_eq!(
            shadowing_project_keys(&project, &model_edit()),
            vec!["defaultProvider", "defaultModel"]
        );
    }

    #[test]
    fn thinking_edit_is_shadowed_only_by_its_project_key() {
        let edit = DefaultPreferencesEdit { model: None, thinking_level: Some("high".into()) };
        let mut project = ProjectSettings::default();
        assert!(shadowing_project_keys(&project, &edit).is_empty());
        project.default_provider = Some("x".into());
        project.default_model = Some("y".into());
        assert!(shadowing_project_keys(&project, &edit).is_empty());
        project.default_thinking_level = Some("low".into());
        assert_eq!(shadowing_project_keys(&project, &edit), vec!["defaultThinkingLevel"]);
    }

    #[test]
    fn project_settings_path_is_display_shortened() {
        assert_eq!(project_settings_path("/home/me/work"), "~/work/.pi/settings.json");
        assert_eq!(project_settings_path("/repo"), "/repo/.pi/settings.json");
    }

    #[test]
    fn load_errors_only_throw_for_the_global_scope() {
        let errors = vec![SettingsLoadError { scope: "project".into(), error: "p".into() }];
        assert!(global_load_error(&errors).is_none());
        let errors = vec![
            SettingsLoadError { scope: "project".into(), error: "p".into() },
            SettingsLoadError { scope: "global".into(), error: "g".into() },
        ];
        assert_eq!(global_load_error(&errors).unwrap().error, "g");
    }

    #[test]
    fn post_flush_throws_the_first_error() {
        assert!(first_drained_error(&[]).is_none());
        let errors = vec![
            SettingsLoadError { scope: "global".into(), error: "a".into() },
            SettingsLoadError { scope: "global".into(), error: "b".into() },
        ];
        assert_eq!(first_drained_error(&errors).unwrap().error, "a");
    }

    #[test]
    fn writes_follow_model_then_thinking_order() {
        let edit = DefaultPreferencesEdit {
            model: Some(DefaultModel { provider: "p".into(), model_id: "m".into() }),
            thinking_level: Some("high".into()),
        };
        assert_eq!(preference_writes(&edit), vec![
            PreferenceWrite::Model { provider: "p".into(), model_id: "m".into() },
            PreferenceWrite::ThinkingLevel { level: "high".into() },
        ]);
        assert!(preference_writes(&DefaultPreferencesEdit { model: None, thinking_level: None }).is_empty());
    }
}

#[cfg(test)]
mod default_preferences_depth_tests {
    use super::*;

    #[test]
    fn the_write_order_is_model_then_thinking() {
        let edit = DefaultPreferencesEdit {
            model: Some(DefaultModel {
                provider: "anthropic".into(),
                model_id: "claude".into(),
            }),
            thinking_level: Some("high".into()),
        };
        assert_eq!(
            preference_writes(&edit),
            vec![
                PreferenceWrite::Model {
                    provider: "anthropic".into(),
                    model_id: "claude".into()
                },
                PreferenceWrite::ThinkingLevel { level: "high".into() }
            ]
        );
    }

    #[test]
    fn an_empty_edit_writes_nothing() {
        assert!(preference_writes(&DefaultPreferencesEdit {
            model: None,
            thinking_level: None
        })
        .is_empty());
    }

    #[test]
    fn the_global_load_error_wins_over_the_write() {
        // `writeDefaultPreferences` throws the global
        // load error before it sets anything.
        let errors = vec![
            SettingsLoadError {
                scope: "project".into(),
                error: "p".into(),
            },
            SettingsLoadError {
                scope: "global".into(),
                error: "g".into(),
            },
        ];
        assert_eq!(global_load_error(&errors).unwrap().scope, "global");
        // Only the global scope is checked.
        assert!(global_load_error(&[SettingsLoadError {
            scope: "project".into(),
            error: "p".into()
        }])
        .is_none());
    }

    #[test]
    fn the_first_drained_error_is_thrown() {
        let errors = vec![
            SettingsLoadError {
                scope: "global".into(),
                error: "first".into(),
            },
            SettingsLoadError {
                scope: "global".into(),
                error: "second".into(),
            },
        ];
        assert_eq!(first_drained_error(&errors).unwrap().error, "first");
    }

    #[test]
    fn the_project_path_is_the_display_shortcut() {
        // `displaySettingsPath(join(cwd, ".pi", "settings.json"))`.
        assert_eq!(
            project_settings_path("/home/me/work"),
            "~/work/.pi/settings.json"
        );
        assert_eq!(project_settings_path("/repo"), "/repo/.pi/settings.json");
    }
}
