#![forbid(unsafe_code)]
use gw_types::FaultKind;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FaultPlan {
    pub kind: FaultKind,
    pub node: String,
    pub attempt: u8,
}
impl FaultPlan {
    pub fn fires(&self, node: &str, attempt: u8) -> bool {
        self.kind != FaultKind::None && self.node == node && self.attempt == attempt
    }
}
pub fn selected(kind: FaultKind) -> FaultPlan {
    let node = match kind {
        FaultKind::PrincipalSwap => "refund",
        FaultKind::StaleJoin => "policy",
        FaultKind::TimeoutBeforeEffect | FaultKind::TimeoutAfterEffect => "refund",
        FaultKind::None => "",
    };
    FaultPlan {
        kind,
        node: node.into(),
        attempt: 1,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn post_effect_targets_refund_once() {
        let plan = selected(FaultKind::TimeoutAfterEffect);
        assert!(plan.fires("refund", 1));
        assert!(!plan.fires("refund", 2))
    }
}
