#![forbid(unsafe_code)]
use gw_types::SimulationSummary;
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Repair {
    pub id: String,
    pub target: String,
    pub before: String,
    pub after: String,
}
pub fn propose(summary: &SimulationSummary) -> Option<Repair> {
    if summary.duplicate_effects > 0 {
        Some(Repair {
            id: "add-effect-lease".into(),
            target: "refund".into(),
            before: "retry=blind".into(),
            after: "retry=receipt-bound".into(),
        })
    } else if summary.wrong_principal_calls > 0 {
        Some(Repair {
            id: "pin-principal".into(),
            target: "refund".into(),
            before: "scope=ambient".into(),
            after: "scope=did:ans:billing".into(),
        })
    } else if summary.stale_joins > 0 {
        Some(Repair {
            id: "guard-join".into(),
            target: "policy".into(),
            before: "join=completion".into(),
            after: "join=typed-coherent".into(),
        })
    } else {
        None
    }
}
pub fn revert(repair: &Repair) -> Repair {
    Repair {
        id: format!("revert:{}", repair.id),
        target: repair.target.clone(),
        before: repair.after.clone(),
        after: repair.before.clone(),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repair_is_exactly_reversible() {
        let summary = SimulationSummary {
            duplicate_effects: 1,
            ..Default::default()
        };
        let repair = propose(&summary).unwrap();
        let reverted = revert(&repair);
        assert_eq!(
            (reverted.before, reverted.after),
            (repair.after, repair.before)
        )
    }
}
