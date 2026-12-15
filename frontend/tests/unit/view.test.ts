import { describe, expect, it } from 'vitest';
import type { ArmResult } from '../../src/contract';
import { armCard, traceAt } from '../../src/view';

const arm: ArmResult = {
  id: 'candidate', label: 'Guarded', verdict: 'safe', duplicateEffects: 0,
  wrongPrincipalCalls: 0, staleJoins: 0, attempts: 2,
  events: [
    { ordinal: 1, node: 'a', phase: 'run', principal: 'did:ans:a', lease: null, detail: '<start>', state: 'running' },
    { ordinal: 2, node: 'b', phase: 'run', principal: 'did:ans:b', lease: 'l', detail: 'done', state: 'committed' },
  ],
};

describe('trace presentation', () => {
  it('selects only the event visible at the causal ordinal', () => {
    expect(traceAt(arm, 1)?.node).toBe('a');
    expect(traceAt(arm, 2)?.node).toBe('b');
  });
  it('escapes untrusted event details before rendering', () => {
    expect(armCard(arm, 1)).toContain('&lt;start&gt;');
    expect(armCard(arm, 1)).not.toContain('<start>');
  });
});
