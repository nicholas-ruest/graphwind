#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NodeSpec {
    pub id: String,
    pub label: String,
    pub principal: String,
    pub input_schema: String,
    pub output_schema: String,
    pub effect: EffectKind,
    pub max_attempts: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EdgeSpec {
    pub from: String,
    pub to: String,
    pub route: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WorkflowSpec {
    pub id: String,
    pub title: String,
    pub nodes: Vec<NodeSpec>,
    pub edges: Vec<EdgeSpec>,
    pub join: JoinMode,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum JoinMode {
    All,
    Any,
    Quorum,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EffectKind {
    Read,
    ReversibleWrite,
    IrreversibleWrite,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FaultKind {
    None,
    TimeoutBeforeEffect,
    TimeoutAfterEffect,
    PrincipalSwap,
    StaleJoin,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum Policy {
    Baseline,
    Guarded,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TraceEvent {
    pub ordinal: u32,
    pub node: String,
    pub phase: String,
    pub principal: String,
    pub lease: Option<String>,
    pub detail: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct SimulationSummary {
    pub completed: bool,
    pub abstained: bool,
    pub duplicate_effects: u32,
    pub wrong_principal_calls: u32,
    pub stale_joins: u32,
    pub attempts: u32,
    pub trace: Vec<TraceEvent>,
    pub receipt: String,
    pub recommendation: String,
}

impl SimulationSummary {
    pub fn safe(&self) -> bool {
        self.completed
            && !self.abstained
            && self.duplicate_effects == 0
            && self.wrong_principal_calls == 0
            && self.stale_joins == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn safe_requires_completion_and_clean_invariants() {
        let mut summary = SimulationSummary {
            completed: true,
            ..Default::default()
        };
        assert!(summary.safe());
        summary.duplicate_effects = 1;
        assert!(!summary.safe());
    }
}
