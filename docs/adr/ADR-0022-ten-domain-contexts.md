# ADR-0022: Ten bounded contexts and explicit map
Status: Accepted

Context: Workflow authoring, identity, execution, evidence and evaluation use different language and invariants.

Alternatives: A single “workflow” domain; documentation-only labels; ten explicit aggregates mapped to crates and events.

Decision: Design, Compilation, Principal Directory, Scheduling, Fault Laboratory, Effect Leasing, Join Coherence, Repair Promotion, Evidence/Replay and Workspace/Evaluation are separate contexts.

Tradeoffs and consequences: Some types cross anti-corruption boundaries through `gw-types`; ownership remains documented.

Validation: `evidence/inventory.json` maps each context to aggregate, invariant, event, ports, crates and tests.
