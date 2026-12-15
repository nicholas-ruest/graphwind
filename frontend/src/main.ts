import './style.css';
import type { FaultId, RehearsalResult } from './contract';
import { WasmTransport } from './transport';
import { armCard, graphMarkup } from './view';

const app = document.querySelector<HTMLDivElement>('#app');
if (!app) throw new Error('Missing #app');

const transport = new WasmTransport();
const storageKey = 'graphwind:accepted:v1';
let accepted: RehearsalResult | null = null;
let repaired = false;
let scrubberOrdinal = 0;

app.innerHTML = `<header class="site-header"><a class="wordmark" href="./" aria-label="Graphwind home"><span>GW</span> Graphwind</a><div class="header-note">local-first · MIT · no telemetry</div></header>
<main id="main">
  <section class="hero"><div><p class="eyebrow">pre-deployment graph rehearsal</p><h1>Feel the failure<br><em>before it lands.</em></h1><p class="lede">Inject one bounded fault into both arms. Watch the baseline bend. See whether identity-scoped leases and typed joins keep the candidate on course.</p></div>
    <div class="integration-ribbon" aria-label="Product and evidence integrations"><span>Google ADK 2.0</span><span>IBM Unitxt</span><span>OpenTelemetry</span><span>ANS</span><span>LatentMesh</span><span>Autogenous</span></div>
  </section>
  <section class="studio" aria-labelledby="studio-title">
    <div class="studio-toolbar"><div><p class="eyebrow">matched experiment</p><h2 id="studio-title">Graph wind tunnel</h2></div>
      <label>Fault gust<select id="fault"><option value="timeout_after_effect">Timeout after effect</option><option value="principal_swap">Principal swap</option><option value="stale_join">Stale join</option><option value="none">Clean run</option></select></label>
      <button id="run" class="primary">Run rehearsal <span>→</span></button><button id="clear" class="quiet">Clear</button>
    </div>
    <div id="status" class="status" role="status" aria-live="polite">Choose a fault and run both arms.</div>
    <div id="tunnel" class="tunnel empty"><div class="empty-state"><span class="wind-glyph">≈</span><h3>No trace in the tunnel</h3><p>Your accepted graph stays here when a later import or run is rejected.</p></div></div>
    <div id="scrub-wrap" class="scrub-wrap" hidden><label for="scrubber">Causal scrubber <output id="ordinal">0</output></label><input id="scrubber" type="range" min="0" max="1" value="0" step="1" /><button id="divergence" class="quiet">Jump to first divergence</button></div>
    <div id="arms" class="arms" aria-live="polite"></div>
    <div id="repair" class="repair" hidden><div><p class="eyebrow">bounded repair</p><h3 id="recommendation"></h3><p>Autogenous-compatible mutation; exact rollback remains available.</p></div><button id="apply-repair" class="primary">Apply repair</button><button id="revert-repair" class="quiet" hidden>Revert</button></div>
  </section>
  <section class="boundary"><p class="eyebrow">what this proves</p><h2>A declared model can expose a declared failure.</h2><p>Graphwind is not formal verification and does not promise exactly-once behavior outside its receipt model. It rehearses bounded ADK-compatible graph semantics before production.</p></section>
</main><footer><p>Built in Rust + strict TypeScript. MIT licensed.</p><p>Observed · authored · inferred states remain distinct.</p></footer>`;

function required<T extends Element>(selector: string): T {
  const element = document.querySelector<T>(selector);
  if (!element) throw new Error(`Studio control is missing: ${selector}`);
  return element;
}
const faultSelect = required<HTMLSelectElement>('#fault');
const tunnel = required<HTMLDivElement>('#tunnel');
const status = required<HTMLDivElement>('#status');
const arms = required<HTMLDivElement>('#arms');
const scrubWrap = required<HTMLDivElement>('#scrub-wrap');
const scrubber = required<HTMLInputElement>('#scrubber');
const ordinal = required<HTMLOutputElement>('#ordinal');
const repair = required<HTMLDivElement>('#repair');
const recommendation = required<HTMLHeadingElement>('#recommendation');

function render(): void {
  if (!accepted) return;
  tunnel.classList.remove('empty');
  tunnel.innerHTML = `<div class="tunnel-grid"><div class="lane-label baseline-label">baseline</div><div class="lane-label candidate-label">candidate</div>${graphMarkup(accepted, scrubberOrdinal)}</div>`;
  arms.innerHTML = armCard(accepted.baseline, scrubberOrdinal) + armCard(accepted.candidate, scrubberOrdinal);
  ordinal.value = `${scrubberOrdinal} / ${scrubber.max}`;
  recommendation.textContent = repaired ? 'Identity-scoped effect lease applied' : accepted.recommendation;
  repair.hidden = accepted.recommendation === 'no repair required';
}

function accept(result: RehearsalResult): void {
  accepted = result;
  repaired = false;
  const last = Math.max(result.baseline.events.at(-1)?.ordinal ?? 0, result.candidate.events.at(-1)?.ordinal ?? 0);
  scrubber.max = String(last);
  scrubber.value = String(last);
  scrubberOrdinal = last;
  scrubWrap.hidden = false;
  status.textContent = `Accepted ${result.title}. Receipt ${result.receipt.slice(0, 12)}.`;
  localStorage.setItem(storageKey, JSON.stringify(result));
  render();
}

document.querySelector<HTMLButtonElement>('#run')?.addEventListener('click', async () => {
  status.textContent = 'Running matched Rust/WASM rehearsal…';
  try { accept(await transport.run(faultSelect.value as FaultId)); }
  catch (error) { status.textContent = `${error instanceof Error ? error.message : 'Run rejected'}. Last accepted graph preserved.`; }
});
document.querySelector<HTMLButtonElement>('#clear')?.addEventListener('click', () => {
  accepted = null; repaired = false; localStorage.removeItem(storageKey); arms.innerHTML = ''; scrubWrap.hidden = true; repair.hidden = true;
  tunnel.className = 'tunnel empty'; tunnel.innerHTML = '<div class="empty-state"><span class="wind-glyph">≈</span><h3>No trace in the tunnel</h3><p>Your accepted graph stays here when a later import or run is rejected.</p></div>'; status.textContent = 'Tunnel cleared.';
});
scrubber.addEventListener('input', () => { scrubberOrdinal = Number(scrubber.value); render(); });
document.querySelector<HTMLButtonElement>('#divergence')?.addEventListener('click', () => { if (!accepted) return; scrubberOrdinal = accepted.firstDivergence; scrubber.value = String(scrubberOrdinal); render(); });
const applyButton = document.querySelector<HTMLButtonElement>('#apply-repair');
const revertButton = document.querySelector<HTMLButtonElement>('#revert-repair');
applyButton?.addEventListener('click', async () => {
  if (!accepted) return;
  try {
    const receipt = await transport.applyRepair(accepted.fault);
    repaired = receipt.applied;
    applyButton.hidden = true;
    if (revertButton) revertButton.hidden = false;
    status.textContent = `${receipt.repairId} applied in Rust; inverse verified. Receipt ${receipt.replayReceipt.slice(0, 12)}.`;
    render();
  } catch (error) { status.textContent = error instanceof Error ? error.message : 'Repair rejected'; }
});
revertButton?.addEventListener('click', async () => {
  if (!accepted) return;
  try {
    const receipt = await transport.revertRepair(accepted.fault);
    repaired = receipt.applied;
    if (applyButton) applyButton.hidden = false;
    revertButton.hidden = true;
    status.textContent = `${receipt.repairId} executed in Rust; exact inverse verified.`;
    render();
  } catch (error) { status.textContent = error instanceof Error ? error.message : 'Revert rejected'; }
});

const restored = localStorage.getItem(storageKey);
if (restored) {
  try { const parsed: unknown = JSON.parse(restored); if (typeof parsed === 'object' && parsed !== null && 'schemaVersion' in parsed) accept(parsed as RehearsalResult); }
  catch { localStorage.removeItem(storageKey); }
}
