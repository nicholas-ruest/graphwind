#![forbid(unsafe_code)]
use gw_types::{EdgeSpec, EffectKind, JoinMode, NodeSpec, WorkflowSpec};
use std::collections::HashSet;
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum WorkflowError {
    #[error("workflow must contain 2..24 nodes")]
    NodeCount,
    #[error("duplicate node id: {0}")]
    Duplicate(String),
    #[error("edge references an unknown node")]
    UnknownEdge,
}

pub fn validate(spec: &WorkflowSpec) -> Result<(), WorkflowError> {
    if !(2..=24).contains(&spec.nodes.len()) {
        return Err(WorkflowError::NodeCount);
    }
    let mut ids = HashSet::new();
    for node in &spec.nodes {
        if !ids.insert(node.id.as_str()) {
            return Err(WorkflowError::Duplicate(node.id.clone()));
        }
    }
    if spec
        .edges
        .iter()
        .any(|edge| !ids.contains(edge.from.as_str()) || !ids.contains(edge.to.as_str()))
    {
        return Err(WorkflowError::UnknownEdge);
    }
    Ok(())
}

pub fn demo() -> WorkflowSpec {
    let node = |id: &str, label: &str, principal: &str, effect| NodeSpec {
        id: id.into(),
        label: label.into(),
        principal: principal.into(),
        input_schema: "task.v1".into(),
        output_schema: "task.v1".into(),
        effect,
        max_attempts: 2,
    };
    WorkflowSpec {
        id: "support-refund".into(),
        title: "Support refund with independent verification".into(),
        nodes: vec![
            node(
                "classify",
                "Classify request",
                "did:ans:support",
                EffectKind::Read,
            ),
            node("policy", "Check policy", "did:ans:policy", EffectKind::Read),
            node(
                "refund",
                "Issue refund",
                "did:ans:billing",
                EffectKind::IrreversibleWrite,
            ),
            node(
                "notify",
                "Notify customer",
                "did:ans:support",
                EffectKind::ReversibleWrite,
            ),
        ],
        edges: vec![
            EdgeSpec {
                from: "classify".into(),
                to: "policy".into(),
                route: "eligible".into(),
            },
            EdgeSpec {
                from: "policy".into(),
                to: "refund".into(),
                route: "approved".into(),
            },
            EdgeSpec {
                from: "refund".into(),
                to: "notify".into(),
                route: "receipt".into(),
            },
        ],
        join: JoinMode::All,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn demo_is_valid() {
        assert_eq!(validate(&demo()), Ok(()));
    }
}
