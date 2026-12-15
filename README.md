# 🌬️ Graphwind

**Feel the failure before it lands.** Graphwind is a local-first agent-workflow rehearsal studio for teams that need to know whether a retry, reconnect, principal change, or incoherent join would duplicate or misroute a real-world effect *before* deploying the graph.

Choose one bounded fault, run matched baseline and candidate executions, scrub to the first causal divergence, then apply or exactly revert one typed repair. Graphwind is an interactive product—not an operations console, policy panel, scanner, or generic boxes-and-arrows editor.

![Graphwind desktop rehearsal](assets/screenshots/desktop.png)

## Enterprise-company integrations

| Official project | Maintainer | License | Pinned release and revision | Concrete role and execution location | Tested success / rejection | Capability lost if removed |
|---|---|---|---|---|---|---|
| [ADK Java](https://github.com/google/adk-java) | Google | Apache-2.0 | 2.0.0 · `0539ae537803160efd2b5d77e1433f79b5e0a346` | ADK-shaped route/join graph import for the executable benchmark in `crates/gw-integration-adk/src/lib.rs` | 48 authored calibration/evaluation imports / unsupported join and cycle | The corpus loses its compatibility boundary and becomes bespoke Rust data |
| [Unitxt](https://github.com/IBM/unitxt) | IBM | Apache-2.0 | 1.27.0 · `3c5172e34806e382ac4b329cab3c59221ee89e6a` | Bounded scenario-card ingestion and declared metric recipes in `crates/gw-integration-unitxt/src/lib.rs` | 48 bounded cards / traversal and unsupported metric | Held-out packs cannot be catalogued or reproduced |
| [OpenTelemetry Rust](https://github.com/open-telemetry/opentelemetry-rust) | OpenTelemetry / CNCF | Apache-2.0 | 0.33.1 · `4f2733a73a0bc308b466ccef1a3b0818143823d7` | Causal span projection in every simulator run and benchmark arm in `crates/gw-integration-otel/src/lib.rs` | Parent-linked traces / duplicate or orphan causal identity | Baseline and candidate lose independently validated causal projection |

## Official Ruvnet integrations

| Official project | Maintainer | License | Pinned revision | Concrete role and execution location | Tested success / rejection | Capability lost if removed |
|---|---|---|---|---|---|---|
| [Agent Name Service](https://github.com/ruvnet/Agent-Name-Service) | Ruvnet | MIT | `0565783df31da2d98729c27f02551f49478b8393` | ANS names, advertised capabilities and effect-principal scope resolution in `crates/gw-integration-ans/src/lib.rs` | One unambiguous capability / ambiguous or escalating resolution | Principal-swap faults become cosmetic labels |
| [LatentMesh](https://github.com/ruvnet/LatentMesh) | Ruvnet | Apache-2.0 | `60e2080213fef6ad4fe084eb69c8de15996f6828` | Bounded orthogonal branch-state alignment at typed joins in `crates/gw-integration-latentmesh/src/lib.rs` | Finite equal-dimension vectors / mismatch and non-finite values | Joins check completion only and cannot expose semantic divergence |
| [Autogenous](https://github.com/ruvnet/autogenous) | Ruvnet | MIT | `3155111ae78039c3993a544044a9cac041090ea6` | Typed graph mutation, acceptance predicate and exact inverse in `crates/gw-integration-autogenous/src/lib.rs` | Scoped repair and rollback / undeclared node or effect mutation | Graphwind can diagnose but cannot safely rehearse a repair |

## The interaction

![Matched graph execution](assets/explainer-graph-flow.svg)

The hero workspace is a graph wind tunnel. Paired pulses follow the same graph and fault. Baseline events are coral; the guarded candidate is mint. Effect commits become anchored rings, a principal change recolors the execution halo, and a join splits when branch state is incompatible. The causal scrubber jumps directly to the first divergence.

![Identity-scoped effect lease](assets/explainer-effect-lease.svg)

![Typed join coherence](assets/explainer-join-coherence.svg)

![Reversible typed repair](assets/explainer-repair.svg)

The mobile product preserves the paired evidence as vertically stacked arms and keeps the wide tunnel horizontally inspectable without page overflow.

![Graphwind mobile rehearsal](assets/screenshots/mobile.png)

## Why this matters now

Google's ADK Java 2.0 release on 2026-12-14 made routes, joins, loops, retry/timeout and suspension first-class graph primitives. Cloudflare Agents 0.36.1 the same day fixed an offline resend that could duplicate execution. Active Ruflo and Dream Machine work makes the painful moment concrete: structural validity is not effect safety.

Graphwind scored 93/100 on the fixed relevance rubric. The full three-concept challenge and dated signals are in [selection.md](docs/research/selection.md). The bounded novelty search and closest prior art are in [novelty.md](docs/research/novelty.md).

## Frontier mechanism and falsification

Graphwind implements a deterministic Rust/WASM compatibility model of the ADK Java 2.0 graph boundary and composes it with identity-scoped effect leases and typed/coherence-checked joins.

Objective: complete every reachable permitted node once while never committing the same declared external effect twice or under a different principal.

Invariants:

- the same seed produces the same causal event order;
- one commit is admitted per `(graph, run, node, effect key, principal scope)`;
- joins admit only declared predecessor types whose bounded state vectors are coherent;
- rejected input preserves the last accepted graph;
- every applied repair has an exact inverse.

Complexity is `O(V + E + A log A + J*d³)` for bounded graph execution and join alignment with `d <= 8`. Failure modes include compatibility drift from the upstream runtime, undeclared effects, conservative lease rejection, alignment false alarms, and loop/retry state explosion.

The preregistration uses 12 calibration graphs to freeze the fault mix and thresholds, then evaluates 36 disjoint held-out graphs. The candidate must produce zero duplicate commits, zero wrong-principal effects, zero false-safe joins, at least 90% feasible completion, at least 30 percentage-point correct-outcome gain, 100% replay identity, and no more than 20% event-count overhead. At least six genuinely infeasible cases must abstain. Authored fixtures test the mechanism; they are not production reliability evidence.

The frozen run passed: the baseline was correct on 12/36 held-out graphs and the candidate on 36/36, a 66.67 percentage-point gain. The candidate recorded zero duplicate effects, zero wrong-principal effects, zero false-safe joins, 12 required infeasible-case abstentions, 100% replay identity, 100% feasible completion, zero telemetry-projection failures, and -16.22% event-count overhead. The executable corpus contains 12 distinct calibration and 36 disjoint held-out ADK-shaped graphs, each paired with a validated Unitxt-style card and content digest. The machine-readable [preregistration](evidence/frontier-preregistration.json) and [result](evidence/frontier-result.json) include the corpus digest and every threshold.

## Architecture

```text
strict TypeScript presentation
          │ generated contract only
          ▼
       gw-wasm
          │
  executable Rust plan ── dual-arm executor ── causal receipt
   │       │       │            │                   │
  ADK     ANS   LatentMesh    Autogenous        OpenTelemetry
   │               │                              │
Unitxt held-out cards ───── benchmark + replay ───┘
```

Rust owns graph models, compilation, routing, scheduling, loops, retries, effects, leases, fault injection, alignment, repairs, mutation rollback, storage, evidence, replay, benchmarking, adapters, and the WASM facade. Strict TypeScript owns presentation, accessibility, interaction, and thin contract transport. There is no handwritten runtime JavaScript.

The [context map](docs/contexts.md) defines ten substantive bounded contexts; [`contexts.json`](docs/inventories/contexts.json) is the machine-checkable inventory. Crate, ADR and traceability inventories are validated by the fixed gate.

## Setup and fixed verification

Prerequisites: Rust 1.88.0, `wasm32-unknown-unknown`, Node 22+, npm 10+, `wasm-pack` 0.15.1, `cargo-audit`, Playwright Chromium, `xmllint`, `jq`, and `rg`.

```bash
./scripts/validate.sh
```

The single command runs Rust formatting, warning-denied all-target/all-feature Clippy, all-feature tests, release build, warning-free docs, workspace packaging, forbidden-unsafe and RustSec checks; generates the WASM contract from a clean state; runs frozen frontend install, strict typecheck, lint, unit/component tests, production build and production dependency audit; checks contract drift, XML animation/accessibility, minimum crate/ADR/context substance, benchmark thresholds, language inventory, and desktop/mobile Playwright journeys.

For presentation development only:

```bash
cd frontend
npm ci
npm run dev
```

Accepted snapshots remain browser-local. The built-in and held-out packs are authored synthetic evidence. Rejected runs preserve the last accepted workspace. The current UI rehearses its built-in graph; external graph import is not yet exposed.

## Security and privacy

- ADK JSON and Unitxt cards are byte-bounded; workflow node counts, retry attempts and alignment vector dimensions are bounded before execution. External graph import is not exposed in the current UI.
- External effects are simulated; Graphwind does not call production tools or providers.
- HTML presentation escapes untrusted event text and does not use `innerHTML` with raw graph fields.
- Local browser storage is convenient persistence, not encryption or a secret store.
- Observed upstream identities, authored fixtures, inferred divergences and predicted repairs remain separately labeled.
- No telemetry, account, API key, remote model, or paid infrastructure is required.

## Limits and non-claims

Graphwind is not formal verification, model checking, a production workflow engine, or a proof of exactly-once effects. It cannot see undeclared target-side effects or guarantee equivalence with Google ADK, Unitxt, ANS, LatentMesh, Autogenous, or any deployed runtime. Alignment is a bounded heuristic and may abstain conservatively. Fixture results do not establish real-world reliability, safety, authorization correctness, or model quality.

## License

Graphwind first-party source, documentation, assets, metadata, and UI are released under the [MIT License](LICENSE). Third-party projects retain their own listed licenses.
