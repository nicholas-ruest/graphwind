#![forbid(unsafe_code)]
use gw_types::WorkflowSpec;
use std::collections::HashMap;
use thiserror::Error;
#[derive(Debug, Error, PartialEq, Eq)]
pub enum SchemaError {
    #[error("schema mismatch on {0}->{1}")]
    Mismatch(String, String),
    #[error("invalid schema name")]
    Invalid,
}
pub fn check_edges(spec: &WorkflowSpec) -> Result<(), SchemaError> {
    let map: HashMap<_, _> = spec.nodes.iter().map(|n| (n.id.as_str(), n)).collect();
    for edge in &spec.edges {
        let Some(from) = map.get(edge.from.as_str()) else {
            continue;
        };
        let Some(to) = map.get(edge.to.as_str()) else {
            continue;
        };
        if from.output_schema.len() > 64 || !from.output_schema.contains('.') {
            return Err(SchemaError::Invalid);
        }
        if from.output_schema != to.input_schema {
            return Err(SchemaError::Mismatch(edge.from.clone(), edge.to.clone()));
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn demo_schemas_match() {
        assert!(check_edges(&gw_workflow::demo()).is_ok())
    }
}
