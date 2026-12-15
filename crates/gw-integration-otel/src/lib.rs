#![forbid(unsafe_code)]
use gw_types::TraceEvent;
use opentelemetry::KeyValue;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use thiserror::Error;
pub const UPSTREAM_REVISION: &str = "4f2733a73a0bc308b466ccef1a3b0818143823d7";
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SpanProjection {
    pub span_id: String,
    pub parent_span_id: Option<String>,
    pub name: String,
    pub attributes: Vec<(String, String)>,
}
#[derive(Debug, Error, PartialEq, Eq)]
pub enum OtelError {
    #[error("duplicate span id")]
    Duplicate,
    #[error("orphan parent span")]
    Orphan,
}
pub fn project(events: &[TraceEvent]) -> Result<Vec<SpanProjection>, OtelError> {
    let mut seen = HashSet::new();
    let mut spans = Vec::new();
    for event in events {
        let span_id = format!("{:016x}", event.ordinal);
        if !seen.insert(span_id.clone()) {
            return Err(OtelError::Duplicate);
        }
        let parent = if event.ordinal > 1 {
            Some(format!("{:016x}", event.ordinal - 1))
        } else {
            None
        };
        if let Some(parent_id) = &parent {
            if !seen.contains(parent_id) {
                return Err(OtelError::Orphan);
            }
        }
        let attributes = [
            KeyValue::new("gw.node", event.node.clone()),
            KeyValue::new("gw.principal", event.principal.clone()),
        ];
        spans.push(SpanProjection {
            span_id,
            parent_span_id: parent,
            name: event.phase.clone(),
            attributes: attributes
                .into_iter()
                .map(|item| {
                    (
                        item.key.as_str().to_string(),
                        item.value.as_str().to_string(),
                    )
                })
                .collect(),
        })
    }
    Ok(spans)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn event_becomes_correlated_span() {
        let event = TraceEvent {
            ordinal: 1,
            node: "a".into(),
            phase: "start".into(),
            principal: "p".into(),
            lease: None,
            detail: "".into(),
        };
        let spans = project(&[event]).unwrap();
        assert_eq!(spans[0].attributes[0].0, "gw.node")
    }

    #[test]
    fn duplicate_ordinal_is_rejected() {
        let event = TraceEvent {
            ordinal: 1,
            node: "a".into(),
            phase: "start".into(),
            principal: "p".into(),
            lease: None,
            detail: "".into(),
        };
        assert_eq!(project(&[event.clone(), event]), Err(OtelError::Duplicate));
    }
}
