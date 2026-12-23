//! Translated from pi-web lib/chat-phase-label.ts.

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

/// A tool call the stream already reported running outranks the
/// state read.
pub fn run_state_phase(prev: Option<AgentPhase>, is_streaming: bool) -> AgentPhase {
    if let Some(AgentPhase::RunningTools(tools)) = &prev {
        if !tools.is_empty() {
            return prev.unwrap();
        }
    }
    if is_streaming {
        AgentPhase::WaitingModel
    } else {
        AgentPhase::RunningCommand
    }
}

/// The status line shown while the agent is working. Compaction
/// takes precedence over the phase.
pub fn phase_label(
    phase: Option<&AgentPhase>,
    is_compacting: bool,
    queued_count: usize,
) -> Option<String> {
    if is_compacting {
        return Some(if queued_count > 0 {
            format!("正在压缩上下文…（{queued_count} 条排队）")
        } else {
            "正在压缩上下文…".to_string()
        });
    }
    match phase {
        Some(AgentPhase::RunningTools(tools)) => {
            if let Some(latest) = tools.last() {
                if let Some(progress) = &latest.progress {
                    return Some(format!("正在运行 {}… {progress}", latest.name));
                }
            }
            let names: Vec<&str> = tools.iter().map(|t| t.name.as_str()).collect();
            Some(match names.len() {
                0 => "正在运行工具…".to_string(),
                1 => format!("正在运行 {}…", names[0]),
                2..=3 => format!("正在运行 {}…", names.join(", ")),
                n => format!("正在运行 {}, {} 等 {} 个工具…", names[0], names[1], n - 2),
            })
        }
        Some(AgentPhase::WaitingModel) => Some("正在等待模型…".to_string()),
        Some(AgentPhase::RunningCommand) => Some("正在运行命令…".to_string()),
        None => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn label_matches_source() {
        assert_eq!(phase_label(Some(&AgentPhase::WaitingModel), false, 0).as_deref(), Some("正在等待模型…"));
        assert!(phase_label(None, true, 2).unwrap().contains('2'));
        let tools = AgentPhase::RunningTools(vec![
            RunningTool { name: "bash".into(), progress: None },
            RunningTool { name: "read".into(), progress: None },
            RunningTool { name: "edit".into(), progress: None },
            RunningTool { name: "write".into(), progress: None },
        ]);
        assert!(phase_label(Some(&tools), false, 0).unwrap().contains("等 2 个"));
        assert_eq!(run_state_phase(Some(tools.clone()), true), tools);
    }
}
