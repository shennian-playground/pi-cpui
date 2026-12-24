//! Translated from pi-web lib/chat-phase-label.ts.
//!
//! The phase a state read (`GET /api/sessions/[id]/state`, `GET /api/agent/[id]`)
//! implies, and the status line shown while the agent works. Text comes from
//! the i18n translate callback, as in the source.

#[derive(Clone, Debug, PartialEq)]
pub enum AgentPhase {
    WaitingModel,
    RunningCommand,
    RunningTools(Vec<RunningTool>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct RunningTool {
    pub name: String,
    pub progress: Option<String>,
}

/// The `Translate` shape this module needs: key plus interpolation params.
pub type Translate<'a> = dyn Fn(&str, &[(&str, String)]) -> String + 'a;

fn params(pairs: &[(&'static str, String)]) -> Vec<(&'static str, String)> {
    pairs.to_vec()
}

/// `runStatePhase(prev, isStreaming)`: a stream-reported running tool outranks
/// the state read; otherwise streaming waits for the model, else runs a command.
pub fn run_state_phase(prev: Option<&AgentPhase>, is_streaming: bool) -> AgentPhase {
    if let Some(AgentPhase::RunningTools(tools)) = prev {
        if !tools.is_empty() {
            return AgentPhase::RunningTools(tools.clone());
        }
    }
    if is_streaming {
        AgentPhase::WaitingModel
    } else {
        AgentPhase::RunningCommand
    }
}

/// `phaseLabel(phase, t, isCompacting = false, queuedCount = 0)`.
///
/// Compaction takes precedence over the phase; while compacting, messages
/// queued for after it count beside it. Returns null (None) for no phase.
pub fn phase_label(
    phase: Option<&AgentPhase>,
    t: &Translate<'_>,
    is_compacting: bool,
    queued_count: usize,
) -> Option<String> {
    if is_compacting {
        return Some(if queued_count > 0 {
            t("chat.compactingQueued", &params(&[("count", queued_count.to_string())]))
        } else {
            t("chat.compacting", &[])
        });
    }
    match phase? {
        AgentPhase::RunningTools(tools) => {
            if let Some(latest) = tools.last() {
                if let Some(progress) = latest.progress.as_deref().filter(|progress| !progress.is_empty()) {
                    return Some(format!(
                        "{} {}",
                        t("chat.runningNamedTool", &params(&[("name", latest.name.clone())])),
                        progress
                    ));
                }
            }
            let names: Vec<&str> = tools.iter().map(|tool| tool.name.as_str()).collect();
            match names.len() {
                0 => Some(t("chat.runningTool", &[])),
                1 => Some(t("chat.runningNamedTool", &params(&[("name", names[0].to_string())]))),
                count if count <= 3 => Some(t(
                    "chat.runningTools",
                    &params(&[("names", names.join(", "))]),
                )),
                count => Some(t(
                    "chat.runningToolsMore",
                    &params(&[
                        ("names", names[..2].join(", ")),
                        ("count", (count - 2).to_string()),
                    ]),
                )),
            }
        }
        AgentPhase::WaitingModel => Some(t("chat.waitingModel", &[])),
        AgentPhase::RunningCommand => Some(t("chat.runningCommand", &[])),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn translator(key: &str, values: &[(&str, String)]) -> String {
        if values.is_empty() {
            return key.to_string();
        }
        let rendered: Vec<String> = values.iter().map(|(name, value)| format!("{name}={value}")).collect();
        format!("{key}({})", rendered.join(","))
    }

    fn tool(name: &str, progress: Option<&str>) -> RunningTool {
        RunningTool { name: name.into(), progress: progress.map(str::to_string) }
    }

    #[test]
    fn state_phase_prefers_non_empty_running_tools() {
        let prev = AgentPhase::RunningTools(vec![tool("bash", None)]);
        assert_eq!(run_state_phase(Some(&prev), false), prev);
        assert_eq!(
            run_state_phase(Some(&AgentPhase::RunningTools(vec![])), true),
            AgentPhase::WaitingModel
        );
        assert_eq!(run_state_phase(None, true), AgentPhase::WaitingModel);
        assert_eq!(run_state_phase(None, false), AgentPhase::RunningCommand);
    }

    #[test]
    fn compaction_takes_precedence_and_counts_queued() {
        let phase = AgentPhase::WaitingModel;
        assert_eq!(phase_label(Some(&phase), &translator, true, 0).as_deref(), Some("chat.compacting"));
        assert_eq!(
            phase_label(Some(&phase), &translator, true, 2).as_deref(),
            Some("chat.compactingQueued(count=2)")
        );
    }

    #[test]
    fn running_tool_progress_wins() {
        let phase = AgentPhase::RunningTools(vec![tool("read", None), tool("bash", Some("ls -la"))]);
        assert_eq!(
            phase_label(Some(&phase), &translator, false, 0).as_deref(),
            Some("chat.runningNamedTool(name=bash) ls -la")
        );
        let empty_progress = AgentPhase::RunningTools(vec![tool("bash", Some(""))]);
        assert_eq!(
            phase_label(Some(&empty_progress), &translator, false, 0).as_deref(),
            Some("chat.runningNamedTool(name=bash)")
        );
    }

    #[test]
    fn tool_name_lists_match_length_rules() {
        let one = AgentPhase::RunningTools(vec![tool("read", None)]);
        assert_eq!(
            phase_label(Some(&one), &translator, false, 0).as_deref(),
            Some("chat.runningNamedTool(name=read)")
        );
        let two = AgentPhase::RunningTools(vec![tool("read", None), tool("bash", None)]);
        assert_eq!(
            phase_label(Some(&two), &translator, false, 0).as_deref(),
            Some("chat.runningTools(names=read, bash)")
        );
        let three = AgentPhase::RunningTools(vec![tool("a", None), tool("b", None), tool("c", None)]);
        assert_eq!(
            phase_label(Some(&three), &translator, false, 0).as_deref(),
            Some("chat.runningTools(names=a, b, c)")
        );
        let four = AgentPhase::RunningTools(vec![
            tool("a", None), tool("b", None), tool("c", None), tool("d", None), tool("e", None),
        ]);
        assert_eq!(
            phase_label(Some(&four), &translator, false, 0).as_deref(),
            Some("chat.runningToolsMore(names=a, b,count=3)")
        );
    }

    #[test]
    fn zero_tools_uses_the_generic_label() {
        let phase = AgentPhase::RunningTools(vec![]);
        assert_eq!(
            phase_label(Some(&phase), &translator, false, 0).as_deref(),
            Some("chat.runningTool")
        );
    }

    #[test]
    fn waiting_and_command_have_fixed_keys() {
        assert_eq!(
            phase_label(Some(&AgentPhase::WaitingModel), &translator, false, 0).as_deref(),
            Some("chat.waitingModel")
        );
        assert_eq!(
            phase_label(Some(&AgentPhase::RunningCommand), &translator, false, 0).as_deref(),
            Some("chat.runningCommand")
        );
        assert_eq!(phase_label(None, &translator, false, 0), None);
    }
}
