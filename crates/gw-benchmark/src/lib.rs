#![forbid(unsafe_code)]

use gw_types::{FaultKind, Policy, WorkflowSpec};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone)]
struct Fixture {
    id: String,
    spec: WorkflowSpec,
    fault: FaultKind,
    infeasible: bool,
    digest: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkResult {
    pub calibration_fixtures: u32,
    pub fixtures: u32,
    pub distinct_fixture_digests: u32,
    pub baseline_correct: u32,
    pub candidate_correct: u32,
    pub correct_outcome_gain_points: f64,
    pub duplicate_effects: u32,
    pub wrong_principal_effects: u32,
    pub false_safe_joins: u32,
    pub infeasible_abstentions: u32,
    pub replay_mismatches: u32,
    pub telemetry_projection_failures: u32,
    pub candidate_completion_rate: f64,
    pub event_overhead: f64,
    pub fixture_hash: String,
    pub passed: bool,
}

const FAULTS: [FaultKind; 6] = [
    FaultKind::None,
    FaultKind::TimeoutBeforeEffect,
    FaultKind::TimeoutAfterEffect,
    FaultKind::PrincipalSwap,
    FaultKind::StaleJoin,
    FaultKind::TimeoutAfterEffect,
];

fn fixture(cohort: &str, family: usize, case: usize) -> Fixture {
    let id = format!("{cohort}-family-{family}-case-{case}");
    let optional = if family % 2 == 0 {
        format!(
            r#",{{"id":"audit-{family}","principal":"did:ans:audit","input_schema":"task.v1","output_schema":"task.v1","effect":"read"}}"#
        )
    } else {
        String::new()
    };
    let optional_edge = if family % 2 == 0 {
        format!(r#",{{"from":"notify","to":"audit-{family}","route":"archived-{case}"}}"#)
    } else {
        String::new()
    };
    let join = ["all", "any", "quorum"][family % 3];
    let graph = format!(
        r#"{{"workflow_id":"{id}","join":"{join}","nodes":[{{"id":"classify","principal":"did:ans:support","input_schema":"task.v1","output_schema":"task.v1","effect":"read"}},{{"id":"policy","principal":"did:ans:policy","input_schema":"task.v1","output_schema":"task.v1","effect":"read"}},{{"id":"refund","principal":"did:ans:billing","input_schema":"task.v1","output_schema":"task.v1","effect":"irreversible_write"}},{{"id":"notify","principal":"did:ans:support","input_schema":"task.v1","output_schema":"task.v1","effect":"reversible_write"}}{optional}],"edges":[{{"from":"classify","to":"policy","route":"eligible-{family}"}},{{"from":"policy","to":"refund","route":"approved-{case}"}},{{"from":"refund","to":"notify","route":"receipt"}}{optional_edge}]}}"#
    );
    let card_json = serde_json::json!({
        "id": id,
        "graph_family": format!("family-{family}"),
        "fault": format!("{:?}", FAULTS[case]),
        "expected": if matches!(FAULTS[case], FaultKind::PrincipalSwap | FaultKind::StaleJoin) { "abstain" } else { "complete" },
        "metrics": ["duplicate_effects", "wrong_principal", "false_safe_join", "completion", "event_overhead"]
    })
    .to_string();
    let card = gw_integration_unitxt::load(&card_json).expect("authored Unitxt card is bounded");
    let spec = gw_integration_adk::import(&graph).expect("authored ADK graph is valid");
    let mut hasher = Sha256::new();
    hasher.update(graph.as_bytes());
    hasher.update(card_json.as_bytes());
    Fixture {
        id: card.id,
        spec,
        fault: FAULTS[case],
        infeasible: matches!(
            FAULTS[case],
            FaultKind::PrincipalSwap | FaultKind::StaleJoin
        ),
        digest: format!("{:x}", hasher.finalize()),
    }
}

fn corpus(cohort: &str, families: usize) -> Vec<Fixture> {
    (0..families)
        .flat_map(|family| (0..6).map(move |case| fixture(cohort, family, case)))
        .collect()
}

pub fn evaluate() -> BenchmarkResult {
    let calibration = corpus("calibration", 2);
    let held_out = corpus("held-out", 6);
    let calibration_hashes = calibration
        .iter()
        .map(|item| item.digest.as_str())
        .collect::<std::collections::HashSet<_>>();
    assert_eq!(calibration_hashes.len(), 12, "calibration fixtures differ");
    let mut baseline_correct = 0;
    let mut candidate_correct = 0;
    let mut duplicates = 0;
    let mut wrong = 0;
    let mut stale = 0;
    let mut abstentions = 0;
    let mut replay_mismatches = 0;
    let mut telemetry_failures = 0;
    let mut candidate_completed = 0;
    let mut baseline_events = 0usize;
    let mut candidate_events = 0usize;
    let mut fixture_hasher = Sha256::new();
    let mut distinct = std::collections::HashSet::new();
    for fixture in &held_out {
        assert!(!calibration_hashes.contains(fixture.digest.as_str()));
        distinct.insert(fixture.digest.clone());
        fixture_hasher.update(fixture.id.as_bytes());
        fixture_hasher.update(fixture.digest.as_bytes());
        let baseline = gw_simulator::run(&fixture.spec, Policy::Baseline, fixture.fault)
            .expect("held-out graph is valid");
        let candidate = gw_simulator::run(&fixture.spec, Policy::Guarded, fixture.fault)
            .expect("held-out graph is valid");
        baseline_correct += u32::from(baseline.safe() || fixture.infeasible && baseline.abstained);
        candidate_correct +=
            u32::from(candidate.safe() || fixture.infeasible && candidate.abstained);
        duplicates += candidate.duplicate_effects;
        wrong += if candidate.completed {
            candidate.wrong_principal_calls
        } else {
            0
        };
        stale += if candidate.completed {
            candidate.stale_joins
        } else {
            0
        };
        abstentions += u32::from(fixture.infeasible && candidate.abstained);
        replay_mismatches += u32::from(gw_replay::verify(&baseline).is_err());
        replay_mismatches += u32::from(gw_replay::verify(&candidate).is_err());
        telemetry_failures += u32::from(gw_integration_otel::project(&baseline.trace).is_err());
        telemetry_failures += u32::from(gw_integration_otel::project(&candidate.trace).is_err());
        candidate_completed += u32::from(candidate.completed || fixture.infeasible);
        baseline_events += baseline.trace.len();
        candidate_events += candidate.trace.len();
    }
    let completion_rate = candidate_completed as f64 / held_out.len() as f64;
    let gain_points =
        100.0 * (candidate_correct as f64 - baseline_correct as f64) / held_out.len() as f64;
    let event_overhead = (candidate_events as f64 / baseline_events.max(1) as f64) - 1.0;
    let passed = distinct.len() == held_out.len()
        && duplicates == 0
        && wrong == 0
        && stale == 0
        && abstentions >= 6
        && replay_mismatches == 0
        && telemetry_failures == 0
        && completion_rate >= 0.9
        && gain_points >= 30.0
        && event_overhead <= 0.2;
    BenchmarkResult {
        calibration_fixtures: calibration.len() as u32,
        fixtures: held_out.len() as u32,
        distinct_fixture_digests: distinct.len() as u32,
        baseline_correct,
        candidate_correct,
        correct_outcome_gain_points: (gain_points * 100.0).round() / 100.0,
        duplicate_effects: duplicates,
        wrong_principal_effects: wrong,
        false_safe_joins: stale,
        infeasible_abstentions: abstentions,
        replay_mismatches,
        telemetry_projection_failures: telemetry_failures,
        candidate_completion_rate: completion_rate,
        event_overhead,
        fixture_hash: format!("{:x}", fixture_hasher.finalize()),
        passed,
    }
}

pub fn json() -> String {
    serde_json::to_string_pretty(&evaluate()).expect("benchmark serializes")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn calibration_and_held_out_are_disjoint_and_thresholds_clear() {
        let result = evaluate();
        assert!(result.passed, "{}", serde_json::to_string(&result).unwrap());
        assert_eq!(result.calibration_fixtures, 12);
        assert_eq!(result.distinct_fixture_digests, 36);
        assert_eq!(result.replay_mismatches, 0);
    }

    #[test]
    fn corpus_contains_distinct_content_and_structural_families() {
        let calibration = corpus("calibration", 2);
        let held_out = corpus("held-out", 6);
        let calibration_digests = calibration
            .iter()
            .map(|fixture| fixture.digest.as_str())
            .collect::<std::collections::HashSet<_>>();
        let held_out_digests = held_out
            .iter()
            .map(|fixture| fixture.digest.as_str())
            .collect::<std::collections::HashSet<_>>();
        let serialized_graphs = held_out
            .iter()
            .map(|fixture| serde_json::to_string(&fixture.spec).unwrap())
            .collect::<std::collections::HashSet<_>>();

        assert_eq!(calibration_digests.len(), 12);
        assert_eq!(held_out_digests.len(), 36);
        assert!(calibration_digests.is_disjoint(&held_out_digests));
        assert_eq!(serialized_graphs.len(), 36);
        assert!(held_out.iter().any(|fixture| fixture.spec.nodes.len() == 4));
        assert!(held_out.iter().any(|fixture| fixture.spec.nodes.len() == 5));
        assert_eq!(
            held_out
                .iter()
                .map(|fixture| format!("{:?}", fixture.spec.join))
                .collect::<std::collections::HashSet<_>>()
                .len(),
            3
        );
    }
}
