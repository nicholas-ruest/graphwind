#![forbid(unsafe_code)]
use serde::{Deserialize, Serialize};
use thiserror::Error;
pub const UPSTREAM_REVISION: &str = "3c5172e34806e382ac4b329cab3c59221ee89e6a";
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ScenarioCard {
    pub id: String,
    pub graph_family: String,
    pub fault: String,
    pub expected: String,
    pub metrics: Vec<String>,
}
#[derive(Debug, Error, PartialEq, Eq)]
pub enum UnitxtError {
    #[error("invalid Unitxt card")]
    Json,
    #[error("unsafe catalog identifier")]
    Path,
    #[error("unsupported metric")]
    Metric,
}
pub fn load(input: &str) -> Result<ScenarioCard, UnitxtError> {
    if input.len() > 32_768 {
        return Err(UnitxtError::Json);
    }
    let card: ScenarioCard = serde_json::from_str(input).map_err(|_| UnitxtError::Json)?;
    if card.id.contains("..") || card.id.contains('/') || card.id.contains('\\') {
        return Err(UnitxtError::Path);
    }
    let allowed = [
        "duplicate_effects",
        "wrong_principal",
        "false_safe_join",
        "completion",
        "event_overhead",
    ];
    if card.metrics.is_empty()
        || card
            .metrics
            .iter()
            .any(|metric| !allowed.contains(&metric.as_str()))
    {
        return Err(UnitxtError::Metric);
    }
    Ok(card)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_catalog_traversal() {
        let input = r#"{"id":"../secret","graph_family":"chain","fault":"timeout","expected":"safe","metrics":["completion"]}"#;
        assert_eq!(load(input), Err(UnitxtError::Path))
    }

    #[test]
    fn rejects_empty_and_unknown_metric_recipes() {
        let empty =
            r#"{"id":"safe","graph_family":"chain","fault":"none","expected":"safe","metrics":[]}"#;
        let unknown = empty.replace("[]", "[\"model_quality\"]");
        assert_eq!(load(empty), Err(UnitxtError::Metric));
        assert_eq!(load(&unknown), Err(UnitxtError::Metric));
    }
}
