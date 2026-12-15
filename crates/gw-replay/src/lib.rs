#![forbid(unsafe_code)]
use gw_types::SimulationSummary;
use thiserror::Error;
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ReplayError {
    #[error("trace ordinals are not contiguous")]
    Ordinal,
    #[error("receipt mismatch")]
    Receipt,
}
pub fn verify(summary: &SimulationSummary) -> Result<(), ReplayError> {
    if !gw_evidence::ordinal_chain(&summary.trace) {
        return Err(ReplayError::Ordinal);
    }
    if gw_evidence::receipt(&summary.trace) != summary.receipt {
        return Err(ReplayError::Receipt);
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_trace_can_be_replayed() {
        let summary = SimulationSummary {
            receipt: gw_evidence::receipt(&[]),
            ..Default::default()
        };
        assert_eq!(verify(&summary), Ok(()))
    }

    #[test]
    fn tampered_receipt_and_ordinal_fail_closed() {
        let event = gw_types::TraceEvent {
            ordinal: 2,
            node: "refund".into(),
            phase: "completed".into(),
            principal: "did:ans:billing".into(),
            lease: None,
            detail: "tampered".into(),
        };
        let ordinal = SimulationSummary {
            trace: vec![event.clone()],
            receipt: gw_evidence::receipt(&[event.clone()]),
            ..Default::default()
        };
        assert_eq!(verify(&ordinal), Err(ReplayError::Ordinal));
        let receipt = SimulationSummary {
            trace: vec![gw_types::TraceEvent {
                ordinal: 1,
                ..event
            }],
            receipt: "wrong".into(),
            ..Default::default()
        };
        assert_eq!(verify(&receipt), Err(ReplayError::Receipt));
    }
}
