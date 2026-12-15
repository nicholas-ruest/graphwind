#![forbid(unsafe_code)]
use gw_types::WorkflowSpec;
use serde::{Deserialize, Serialize};
use thiserror::Error;
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Snapshot {
    pub version: u16,
    pub workflow: WorkflowSpec,
    pub accepted_receipt: Option<String>,
}
#[derive(Debug, Error, PartialEq, Eq)]
pub enum StoreError {
    #[error("snapshot exceeds 128 KiB")]
    Oversize,
    #[error("unsupported snapshot version")]
    Version,
    #[error("invalid snapshot JSON")]
    Json,
}
pub fn decode(input: &str) -> Result<Snapshot, StoreError> {
    if input.len() > 131_072 {
        return Err(StoreError::Oversize);
    }
    let snapshot: Snapshot = serde_json::from_str(input).map_err(|_| StoreError::Json)?;
    if snapshot.version != 1 {
        return Err(StoreError::Version);
    }
    Ok(snapshot)
}
pub fn encode(snapshot: &Snapshot) -> String {
    serde_json::to_string(snapshot).expect("snapshot serializes")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip_is_versioned() {
        let snapshot = Snapshot {
            version: 1,
            workflow: gw_workflow::demo(),
            accepted_receipt: None,
        };
        assert_eq!(decode(&encode(&snapshot)).unwrap(), snapshot)
    }
}
