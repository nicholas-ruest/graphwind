# Domain context map

Graphwind uses ten bounded contexts. The browser presentation is outside the domain map; Rust owns every invariant and state transition.

| Context | Aggregate / consistency boundary | Ubiquitous language and invariant | Event and port boundary |
|---|---|---|---|
| Workflow Design | `WorkflowDraft` | node, edge, route, declared effect; identifiers are unique and bounded | `WorkflowAccepted`; draft repository |
| Graph Compilation | `ExecutablePlan` | ready set, predecessor, join, loop bound; no undeclared route enters execution | `PlanCompiled`; ADK compatibility port |
| Principal Directory | `PrincipalScope` | ANS name, capability, scope; an effect executes only under its declared unambiguous capability | `PrincipalResolved`/`PrincipalRejected`; ANS port |
| Execution Scheduling | `RunArm` | ordinal, ready queue, attempt; a seed produces one deterministic order | `NodeScheduled`; clock/queue ports |
| Fault Laboratory | `FaultCampaign` | fault, target, phase; one declared fault is injected at its named boundary | `FaultInjected`; scenario catalog port |
| Effect Leasing | `EffectLedger` | effect key, lease, commit receipt; one committed effect per identity-scoped key | `EffectCommitted`/`DuplicateRejected`; effect target port |
| Join Coherence | `JoinWindow` | schema identity, predecessor state, alignment distance; completion alone cannot admit a stale join | `JoinAdmitted`/`JoinAbstained`; LatentMesh port |
| Repair Promotion | `MutationTransaction` | proposal, predicate, inverse; every applied mutation owns an exact revert | `RepairApplied`/`RepairReverted`; Autogenous port |
| Evidence and Replay | `TraceReceipt` | span, causal parent, artifact hash; replay recreates every ordinal and digest | `ReceiptMinted`; OpenTelemetry/provenance ports |
| Workspace and Evaluation | `AcceptedWorkspace` | accepted snapshot, calibration set, held-out set; rejected input preserves accepted state | `WorkspaceRestored`/`BenchmarkClosed`; storage/Unitxt ports |

Anti-corruption boundaries isolate ADK, Unitxt, OpenTelemetry, ANS, LatentMesh, and Autogenous representations from Graphwind's domain types. Each adapter must prove one success and one rejection path.
