import init, { apply_repair, revert_repair, run_pair } from './generated/gw_wasm';
import type { FaultId, RehearsalResult, RehearsalTransport, RepairReceipt } from './contract';

function isRehearsalResult(value: unknown): value is RehearsalResult {
  if (typeof value !== 'object' || value === null) return false;
  const record = value as Record<string, unknown>;
  return record.schemaVersion === 1 && typeof record.scenarioId === 'string'
    && typeof record.receipt === 'string' && Array.isArray(record.nodes)
    && typeof record.baseline === 'object' && typeof record.candidate === 'object';
}

export class WasmTransport implements RehearsalTransport {
  private readonly ready = init();

  async run(fault: FaultId): Promise<RehearsalResult> {
    await this.ready;
    const value: unknown = JSON.parse(run_pair(fault));
    if (!isRehearsalResult(value)) throw new Error('Rust/WASM contract result is invalid');
    return value;
  }

  async applyRepair(fault: FaultId): Promise<RepairReceipt> {
    await this.ready;
    return JSON.parse(apply_repair(fault)) as RepairReceipt;
  }

  async revertRepair(fault: FaultId): Promise<RepairReceipt> {
    await this.ready;
    return JSON.parse(revert_repair(fault)) as RepairReceipt;
  }
}
