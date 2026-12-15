# Novelty boundary and prior art

The claim is narrow: in a bounded search on 2026-12-14, we did not find an existing product combining all four of these in one browser-local pre-deployment workflow: matched baseline/candidate graph execution; ANS-scoped effect leases; typed/coherence-checked join divergence; and an exactly reversible typed repair.

Closest prior art includes LangGraph Studio, Google ADK graph visualization, Temporal's workflow test environment, AWS Step Functions Local, Agent Reliability Lab, Agent Fault Lab, AgentRigor, and multiple deterministic tool-failure simulators. These establish that graph visualization, replay, fault injection, and effect accounting are not individually novel. No universal first, never-done, safety, equivalence, or formal-verification claim is made. Patent and non-English product coverage remain unresolved.

## Fresh mechanism

The indispensable fresh mechanism is Google ADK Java 2.0.0 graph execution, released 2026-12-14 at `0539ae537803160efd2b5d77e1433f79b5e0a346`. Graphwind implements a bounded Rust/WASM compatibility model for classifier routes, parallel joins, loops, retry/timeout and suspension fields. It composes that mechanism with identity-scoped effect leases and typed join coherence. The implementation is not Google ADK itself and does not claim complete runtime equivalence.

## Falsification

Twelve calibration graphs freeze the fault mix, lease TTL, and join threshold. Thirty-six disjoint held-out graphs cover six graph families by six faults. The candidate passes only with zero duplicate committed effects, zero wrong-principal effects, zero false-safe joins, at least 90% completion on feasible cases, at least 30 percentage-point correct-outcome gain, 100% replay identity, and no more than 20% event-count overhead. At least six infeasible cases must abstain.
