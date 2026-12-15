#![forbid(unsafe_code)]
use gw_types::SimulationSummary;
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Projection {
    pub status: String,
    pub first_divergence: Option<u32>,
    pub invariant_count: u32,
    pub event_count: usize,
}
pub fn project(baseline: &SimulationSummary, candidate: &SimulationSummary) -> Projection {
    let first = baseline
        .trace
        .iter()
        .zip(&candidate.trace)
        .position(|(left, right)| left.phase != right.phase || left.detail != right.detail)
        .map(|index| index as u32 + 1);
    let invariant_count =
        candidate.duplicate_effects + candidate.wrong_principal_calls + candidate.stale_joins;
    Projection {
        status: if candidate.safe() {
            "supported"
        } else if candidate.abstained {
            "abstained"
        } else {
            "unsafe"
        }
        .into(),
        first_divergence: first,
        invariant_count,
        event_count: candidate.trace.len(),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unsafe_projection_names_invariant() {
        let base = SimulationSummary::default();
        let candidate = SimulationSummary {
            wrong_principal_calls: 1,
            ..Default::default()
        };
        assert_eq!(project(&base, &candidate).status, "unsafe")
    }
}
