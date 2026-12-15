#![forbid(unsafe_code)]
use gw_types::{FaultKind, Policy};
use serde::Serialize;
use wasm_bindgen::prelude::*;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct GraphNode {
    id: String,
    label: String,
    principal: String,
    effect: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ViewEvent {
    ordinal: u32,
    node: String,
    phase: String,
    principal: String,
    lease: Option<String>,
    detail: String,
    state: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ArmResult {
    id: &'static str,
    label: &'static str,
    verdict: &'static str,
    duplicate_effects: u32,
    wrong_principal_calls: u32,
    stale_joins: u32,
    attempts: u32,
    events: Vec<ViewEvent>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RehearsalResult {
    schema_version: u8,
    scenario_id: &'static str,
    title: &'static str,
    fault: String,
    first_divergence: u32,
    nodes: Vec<GraphNode>,
    baseline: ArmResult,
    candidate: ArmResult,
    receipt: String,
    recommendation: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RepairReceipt {
    schema_version: u8,
    repair_id: String,
    target: String,
    before: String,
    after: String,
    applied: bool,
    exact_inverse_verified: bool,
    replay_receipt: String,
}
fn parse_fault(value: &str) -> Result<FaultKind, String> {
    match value {
        "none" => Ok(FaultKind::None),
        "timeout_before_effect" => Ok(FaultKind::TimeoutBeforeEffect),
        "timeout_after_effect" => Ok(FaultKind::TimeoutAfterEffect),
        "principal_swap" => Ok(FaultKind::PrincipalSwap),
        "stale_join" => Ok(FaultKind::StaleJoin),
        _ => Err("unknown fault".into()),
    }
}

fn effect_name(effect: gw_types::EffectKind) -> &'static str {
    match effect {
        gw_types::EffectKind::Read => "read",
        gw_types::EffectKind::ReversibleWrite => "reversible_write",
        gw_types::EffectKind::IrreversibleWrite => "irreversible_write",
    }
}

fn view_event(event: gw_types::TraceEvent) -> ViewEvent {
    let state = match event.phase.as_str() {
        "effect_committed" | "lease_reused" => "committed",
        "rejected" => "rejected",
        "timeout" => "duplicate",
        "completed" => "ready",
        _ => "running",
    };
    ViewEvent {
        ordinal: event.ordinal,
        node: event.node,
        phase: event.phase,
        principal: event.principal,
        lease: event.lease,
        detail: event.detail,
        state,
    }
}

fn arm(id: &'static str, label: &'static str, summary: gw_types::SimulationSummary) -> ArmResult {
    let verdict = if summary.abstained {
        "abstained"
    } else if summary.safe() {
        "safe"
    } else {
        "unsafe"
    };
    ArmResult {
        id,
        label,
        verdict,
        duplicate_effects: summary.duplicate_effects,
        wrong_principal_calls: summary.wrong_principal_calls,
        stale_joins: summary.stale_joins,
        attempts: summary.attempts,
        events: summary.trace.into_iter().map(view_event).collect(),
    }
}

#[wasm_bindgen]
pub fn run_pair(fault: &str) -> Result<String, JsError> {
    let fault = parse_fault(fault).map_err(|message| JsError::new(&message))?;
    let baseline = gw_simulator::run_demo(Policy::Baseline, fault);
    let candidate = gw_simulator::run_demo(Policy::Guarded, fault);
    let projection = gw_projection::project(&baseline, &candidate);
    let workflow = gw_workflow::demo();
    let result = RehearsalResult {
        schema_version: 1,
        scenario_id: "support-refund",
        title: "Support refund with independent verification",
        fault: serde_json::to_value(fault)
            .expect("fault serializes")
            .as_str()
            .expect("fault is a string")
            .to_owned(),
        first_divergence: projection.first_divergence.unwrap_or(0),
        nodes: workflow
            .nodes
            .into_iter()
            .map(|node| GraphNode {
                id: node.id,
                label: node.label,
                principal: node.principal,
                effect: effect_name(node.effect),
            })
            .collect(),
        baseline: arm("baseline", "Naive at-least-once", baseline.clone()),
        candidate: arm("candidate", "Graphwind guarded", candidate.clone()),
        receipt: candidate.receipt,
        recommendation: baseline.recommendation,
    };
    serde_json::to_string(&result).map_err(|error| JsError::new(&error.to_string()))
}

fn repair_receipt(fault: &str, revert: bool) -> Result<String, JsError> {
    let fault = parse_fault(fault).map_err(|message| JsError::new(&message))?;
    let workflow = gw_workflow::demo();
    let baseline = gw_simulator::run(&workflow, Policy::Baseline, fault)
        .map_err(|error| JsError::new(&error.to_string()))?;
    let proposed =
        gw_repair::propose(&baseline).ok_or_else(|| JsError::new("no repair required"))?;
    let declared = workflow
        .nodes
        .iter()
        .map(|node| node.id.clone())
        .collect::<Vec<_>>();
    gw_integration_autogenous::screen(&proposed, &declared)
        .map_err(|error| JsError::new(&error.to_string()))?;
    let inverse = gw_repair::revert(&proposed);
    let exact_inverse_verified =
        inverse.before == proposed.after && inverse.after == proposed.before;
    let selected = if revert { inverse } else { proposed };
    gw_integration_autogenous::screen(&selected, &declared)
        .map_err(|error| JsError::new(&error.to_string()))?;
    let guarded = gw_simulator::run(&workflow, Policy::Guarded, fault)
        .map_err(|error| JsError::new(&error.to_string()))?;
    gw_replay::verify(&guarded).map_err(|error| JsError::new(&error.to_string()))?;
    gw_integration_otel::project(&guarded.trace)
        .map_err(|error| JsError::new(&error.to_string()))?;
    serde_json::to_string(&RepairReceipt {
        schema_version: 1,
        repair_id: selected.id,
        target: selected.target,
        before: selected.before,
        after: selected.after,
        applied: !revert,
        exact_inverse_verified,
        replay_receipt: guarded.receipt,
    })
    .map_err(|error| JsError::new(&error.to_string()))
}

#[wasm_bindgen]
pub fn apply_repair(fault: &str) -> Result<String, JsError> {
    repair_receipt(fault, false)
}

#[wasm_bindgen]
pub fn revert_repair(fault: &str) -> Result<String, JsError> {
    repair_receipt(fault, true)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unknown_fault_fails_closed() {
        assert!(parse_fault("explode").is_err())
    }

    #[test]
    fn wire_contract_is_camel_case_and_complete() {
        let json = run_pair("timeout_after_effect").expect("known fault runs");
        let value: serde_json::Value = serde_json::from_str(&json).expect("valid JSON");
        assert_eq!(value["schemaVersion"], 1);
        assert_eq!(value["baseline"]["duplicateEffects"], 1);
        assert_eq!(value["candidate"]["duplicateEffects"], 0);
        assert!(
            value["receipt"]
                .as_str()
                .is_some_and(|receipt| !receipt.is_empty())
        );
    }

    #[test]
    fn repair_and_revert_cross_the_wasm_boundary() {
        let applied: serde_json::Value =
            serde_json::from_str(&apply_repair("timeout_after_effect").expect("repair applies"))
                .unwrap();
        let reverted: serde_json::Value =
            serde_json::from_str(&revert_repair("timeout_after_effect").expect("repair reverts"))
                .unwrap();
        assert_eq!(applied["after"], reverted["before"]);
        assert_eq!(applied["before"], reverted["after"]);
        assert_eq!(applied["exactInverseVerified"], true);
        assert_eq!(applied["applied"], true);
        assert_eq!(reverted["applied"], false);
        assert_eq!(applied["replayReceipt"], reverted["replayReceipt"]);
    }
}
