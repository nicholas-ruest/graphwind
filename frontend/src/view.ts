import type { ArmResult, RehearsalResult, TraceEvent } from './contract';

const escapeHtml = (value: string): string => value.replace(/[&<>'"]/g, (character) => ({
  '&': '&amp;', '<': '&lt;', '>': '&gt;', "'": '&#39;', '"': '&quot;',
}[character] ?? character));

export function traceAt(arm: ArmResult, ordinal: number): TraceEvent | undefined {
  return arm.events.filter((event) => event.ordinal <= ordinal).at(-1);
}

export function armCard(arm: ArmResult, ordinal: number): string {
  const event = traceAt(arm, ordinal);
  const status = event?.state ?? 'ready';
  const armClass = arm.id === 'baseline' ? 'baseline' : 'candidate';
  return `<article class="arm-card arm-${armClass}" data-verdict="${escapeHtml(arm.verdict)}">
    <div class="arm-heading"><span class="arm-dot"></span><div><p>${escapeHtml(arm.label)}</p><h3>${arm.verdict}</h3></div></div>
    <dl><div><dt>duplicate effects</dt><dd>${arm.duplicateEffects}</dd></div><div><dt>principal violations</dt><dd>${arm.wrongPrincipalCalls}</dd></div><div><dt>stale joins</dt><dd>${arm.staleJoins}</dd></div></dl>
    <p class="event-line"><span>${escapeHtml(status)}</span>${event ? escapeHtml(event.detail) : 'Ready to enter the tunnel'}</p>
  </article>`;
}

export function graphMarkup(result: RehearsalResult, ordinal: number): string {
  const baseline = traceAt(result.baseline, ordinal);
  const candidate = traceAt(result.candidate, ordinal);
  const nodes = result.nodes.map((node, index) => {
    const baselineActive = baseline?.node === node.id;
    const candidateActive = candidate?.node === node.id;
    return `<li class="graph-node${baselineActive ? ' baseline-active' : ''}${candidateActive ? ' candidate-active' : ''}" style="--node-index:${index}">
      <span class="node-index">0${index + 1}</span><strong>${escapeHtml(node.label)}</strong><small>${escapeHtml(node.principal.replace('did:ans:', ''))}</small><i class="baseline-pulse" aria-hidden="true"></i><i class="candidate-pulse" aria-hidden="true"></i>
    </li>`;
  }).join('');
  return `<ol class="graph-track" aria-label="Workflow nodes">${nodes}</ol>`;
}
