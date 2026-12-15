#![forbid(unsafe_code)]
use gw_effects::{EffectLedger, EffectReceipt};
use gw_types::{EffectKind, FaultKind, Policy, SimulationSummary, TraceEvent, WorkflowSpec};
use std::collections::HashSet;
use thiserror::Error;
#[derive(Debug, Error)]
pub enum SimulationError {
    #[error("invalid workflow: {0}")]
    Workflow(String),
}
fn push(
    summary: &mut SimulationSummary,
    node: &str,
    phase: &str,
    principal: &str,
    lease: Option<String>,
    detail: &str,
) {
    summary.trace.push(TraceEvent {
        ordinal: summary.trace.len() as u32 + 1,
        node: node.into(),
        phase: phase.into(),
        principal: principal.into(),
        lease,
        detail: detail.into(),
    })
}
pub fn run(
    spec: &WorkflowSpec,
    policy: Policy,
    fault: FaultKind,
) -> Result<SimulationSummary, SimulationError> {
    gw_workflow::validate(spec).map_err(|error| SimulationError::Workflow(error.to_string()))?;
    gw_schema::check_edges(spec).map_err(|error| SimulationError::Workflow(error.to_string()))?;
    let order = gw_routing::topological(spec)
        .map_err(|error| SimulationError::Workflow(error.to_string()))?;
    let plan = gw_faults::selected(fault);
    let mut summary = SimulationSummary::default();
    let mut effect_ledger = EffectLedger::default();
    let mut logical_effects = HashSet::new();
    for node_id in order {
        let node = spec
            .nodes
            .iter()
            .find(|item| item.id == node_id)
            .expect("validated node");
        let mut attempt = 1u8;
        loop {
            summary.attempts += 1;
            let observed = if plan.fires(&node.id, attempt) && fault == FaultKind::PrincipalSwap {
                "did:ans:intruder"
            } else {
                &node.principal
            };
            let required_scope = if node.effect == EffectKind::Read {
                "read"
            } else {
                "write"
            };
            let advertised = if node.effect == EffectKind::Read {
                ["read"]
            } else {
                ["write"]
            };
            let ans_scope = gw_integration_ans::resolve(observed, &advertised, required_scope);
            push(
                &mut summary,
                &node.id,
                "started",
                observed,
                None,
                &format!("attempt {attempt}"),
            );
            if gw_principals::authorize(node, observed).is_err() || ans_scope.is_err() {
                summary.wrong_principal_calls += 1;
                if policy == Policy::Guarded {
                    summary.abstained = true;
                    push(
                        &mut summary,
                        &node.id,
                        "rejected",
                        observed,
                        None,
                        "ANS principal scope mismatch",
                    );
                    break;
                }
            }
            if plan.fires(&node.id, attempt) && fault == FaultKind::StaleJoin {
                let gap =
                    gw_integration_latentmesh::cosine_gap(&[1.0, 0.0], &[0.0, 1.0]).unwrap_or(1.0);
                if policy == Policy::Guarded && gap > 0.35 {
                    summary.abstained = true;
                    push(
                        &mut summary,
                        &node.id,
                        "rejected",
                        observed,
                        None,
                        "LatentMesh join state diverged",
                    );
                    break;
                } else {
                    summary.stale_joins += 1
                }
            }
            if plan.fires(&node.id, attempt) && fault == FaultKind::TimeoutBeforeEffect {
                push(
                    &mut summary,
                    &node.id,
                    "timeout",
                    observed,
                    None,
                    "before effect",
                );
                if let Ok(next) = gw_retries::next(attempt, node.max_attempts) {
                    attempt = next.attempt;
                    continue;
                } else {
                    summary.abstained = true;
                    break;
                }
            }
            if node.effect != EffectKind::Read {
                let logical = format!("{}:{}", spec.id, node.id);
                let lease = gw_leases::effect_key(&spec.id, "seed-77", &node.id, &node.principal);
                if policy == Policy::Guarded && logical_effects.contains(&logical) {
                    push(
                        &mut summary,
                        &node.id,
                        "lease_reused",
                        observed,
                        Some(lease),
                        "prior receipt returned",
                    );
                } else {
                    if !logical_effects.insert(logical) {
                        summary.duplicate_effects += 1
                    }
                    let receipt = EffectReceipt {
                        key: if policy == Policy::Guarded {
                            lease.clone()
                        } else {
                            format!("{lease}:{attempt}")
                        },
                        node: node.id.clone(),
                        principal: observed.into(),
                        kind: node.effect,
                    };
                    let _ = effect_ledger.commit(receipt);
                    push(
                        &mut summary,
                        &node.id,
                        "effect_committed",
                        observed,
                        Some(lease),
                        "receipt anchored",
                    );
                }
            }
            if plan.fires(&node.id, attempt) && fault == FaultKind::TimeoutAfterEffect {
                push(
                    &mut summary,
                    &node.id,
                    "timeout",
                    observed,
                    None,
                    "response lost after effect",
                );
                if let Ok(next) = gw_retries::next(attempt, node.max_attempts) {
                    attempt = next.attempt;
                    continue;
                } else {
                    summary.abstained = true;
                    break;
                }
            }
            push(
                &mut summary,
                &node.id,
                "completed",
                observed,
                None,
                "node settled",
            );
            break;
        }
        if summary.abstained {
            break;
        }
    }
    summary.completed = !summary.abstained;
    summary.receipt = gw_evidence::receipt(&summary.trace);
    gw_replay::verify(&summary).expect("newly produced receipt must replay");
    let declared = spec
        .nodes
        .iter()
        .map(|node| node.id.clone())
        .collect::<Vec<_>>();
    summary.recommendation = gw_repair::propose(&summary)
        .filter(|repair| gw_integration_autogenous::screen(repair, &declared).is_ok())
        .map(|repair| repair.id)
        .unwrap_or_else(|| "no repair required".into());
    gw_integration_otel::project(&summary.trace).expect("new trace must form a causal span chain");
    Ok(summary)
}
pub fn run_demo(policy: Policy, fault: FaultKind) -> SimulationSummary {
    run(&gw_workflow::demo(), policy, fault).expect("built-in workflow is valid")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn effect_lease_prevents_duplicate_after_lost_reply() {
        let baseline = run_demo(Policy::Baseline, FaultKind::TimeoutAfterEffect);
        let guarded = run_demo(Policy::Guarded, FaultKind::TimeoutAfterEffect);
        assert_eq!(baseline.duplicate_effects, 1);
        assert_eq!(guarded.duplicate_effects, 0);
        assert!(guarded.safe())
    }
    #[test]
    fn principal_swap_abstains_before_effect() {
        let guarded = run_demo(Policy::Guarded, FaultKind::PrincipalSwap);
        assert!(guarded.abstained);
        assert_eq!(guarded.wrong_principal_calls, 1)
    }
}
