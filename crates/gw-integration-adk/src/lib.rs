#![forbid(unsafe_code)]
use gw_types::{EdgeSpec, EffectKind, JoinMode, NodeSpec, WorkflowSpec};
use serde::Deserialize;
use thiserror::Error;
pub const UPSTREAM_REVISION: &str = "0539ae537803160efd2b5d77e1433f79b5e0a346";
#[derive(Debug, Deserialize)]
struct AdkGraph {
    workflow_id: String,
    nodes: Vec<AdkNode>,
    edges: Vec<AdkEdge>,
    join: String,
}
#[derive(Debug, Deserialize)]
struct AdkNode {
    id: String,
    principal: String,
    input_schema: String,
    output_schema: String,
    effect: String,
}
#[derive(Debug, Deserialize)]
struct AdkEdge {
    from: String,
    to: String,
    route: String,
}
#[derive(Debug, Error, PartialEq, Eq)]
pub enum AdkError {
    #[error("invalid ADK graph JSON")]
    Json,
    #[error("unsupported ADK graph value")]
    Unsupported,
    #[error("ADK graph contains a cycle")]
    Cycle,
}
pub fn import(input: &str) -> Result<WorkflowSpec, AdkError> {
    if input.len() > 131_072 {
        return Err(AdkError::Json);
    }
    let graph: AdkGraph = serde_json::from_str(input).map_err(|_| AdkError::Json)?;
    let join = match graph.join.as_str() {
        "all" => JoinMode::All,
        "any" => JoinMode::Any,
        "quorum" => JoinMode::Quorum,
        _ => return Err(AdkError::Unsupported),
    };
    let nodes = graph
        .nodes
        .into_iter()
        .map(|node| {
            let effect = match node.effect.as_str() {
                "read" => EffectKind::Read,
                "reversible_write" => EffectKind::ReversibleWrite,
                "irreversible_write" => EffectKind::IrreversibleWrite,
                _ => return Err(AdkError::Unsupported),
            };
            Ok(NodeSpec {
                id: node.id.clone(),
                label: node.id,
                principal: node.principal,
                input_schema: node.input_schema,
                output_schema: node.output_schema,
                effect,
                max_attempts: 2,
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let spec = WorkflowSpec {
        id: graph.workflow_id.clone(),
        title: graph.workflow_id,
        nodes,
        edges: graph
            .edges
            .into_iter()
            .map(|edge| EdgeSpec {
                from: edge.from,
                to: edge.to,
                route: edge.route,
            })
            .collect(),
        join,
    };
    gw_routing::topological(&spec).map_err(|_| AdkError::Cycle)?;
    Ok(spec)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn imports_official_shape_and_rejects_unknown_join() {
        let valid = r#"{"workflow_id":"w","join":"all","nodes":[{"id":"a","principal":"did:ans:a","input_schema":"x.v1","output_schema":"x.v1","effect":"read"},{"id":"b","principal":"did:ans:b","input_schema":"x.v1","output_schema":"x.v1","effect":"irreversible_write"}],"edges":[{"from":"a","to":"b","route":"ok"}]}"#;
        assert_eq!(import(valid).unwrap().nodes.len(), 2);
        assert_eq!(
            import(&valid.replace("\"all\"", "\"mystery\"")),
            Err(AdkError::Unsupported)
        )
    }

    #[test]
    fn rejects_cycle_and_unsupported_effect() {
        let cycle = r#"{"workflow_id":"w","join":"all","nodes":[{"id":"a","principal":"did:ans:a","input_schema":"x.v1","output_schema":"x.v1","effect":"read"},{"id":"b","principal":"did:ans:b","input_schema":"x.v1","output_schema":"x.v1","effect":"read"}],"edges":[{"from":"a","to":"b","route":"ok"},{"from":"b","to":"a","route":"back"}]}"#;
        assert_eq!(import(cycle), Err(AdkError::Cycle));
        assert_eq!(
            import(&cycle.replace("\"read\"}],", "\"network_write\"}],")),
            Err(AdkError::Unsupported)
        );
    }
}
