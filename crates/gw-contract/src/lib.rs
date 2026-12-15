#![forbid(unsafe_code)]
pub const TYPESCRIPT: &str = r#"export type FaultId = 'none' | 'timeout_after_effect' | 'principal_swap' | 'stale_join';
export type ArmId = 'baseline' | 'candidate';
export type EventState = 'ready' | 'running' | 'committed' | 'rejected' | 'duplicate' | 'abstained';

export interface GraphNode {
  readonly id: string;
  readonly label: string;
  readonly principal: string;
  readonly effect: 'read' | 'reversible_write' | 'irreversible_write';
}

export interface TraceEvent {
  readonly ordinal: number;
  readonly node: string;
  readonly phase: string;
  readonly principal: string;
  readonly lease: string | null;
  readonly detail: string;
  readonly state: EventState;
}

export interface ArmResult {
  readonly id: ArmId;
  readonly label: string;
  readonly verdict: 'safe' | 'unsafe' | 'abstained';
  readonly duplicateEffects: number;
  readonly wrongPrincipalCalls: number;
  readonly staleJoins: number;
  readonly attempts: number;
  readonly events: readonly TraceEvent[];
}

export interface RehearsalResult {
  readonly schemaVersion: 1;
  readonly scenarioId: string;
  readonly title: string;
  readonly fault: FaultId;
  readonly firstDivergence: number;
  readonly nodes: readonly GraphNode[];
  readonly baseline: ArmResult;
  readonly candidate: ArmResult;
  readonly receipt: string;
  readonly recommendation: string;
}

export interface RehearsalTransport {
  run(fault: FaultId): Promise<RehearsalResult>;
  applyRepair(fault: FaultId): Promise<RepairReceipt>;
  revertRepair(fault: FaultId): Promise<RepairReceipt>;
}

export interface RepairReceipt {
  readonly schemaVersion: 1;
  readonly repairId: string;
  readonly target: string;
  readonly before: string;
  readonly after: string;
  readonly applied: boolean;
  readonly exactInverseVerified: boolean;
  readonly replayReceipt: string;
}
"#;
pub fn schema_version() -> &'static str {
    "graphwind.contract.v1"
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn contract_has_no_any_type() {
        assert!(!TYPESCRIPT.contains(": any"));
        assert!(TYPESCRIPT.contains("RehearsalResult"))
    }
}
