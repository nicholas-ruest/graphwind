# ADR-0013: Unsupported runs abstain
Status: Accepted

Context: Treating a blocked principal or incoherent join as a failed task can invite unsafe retries.

Alternatives: Continue best-effort; mark failure only; expose a distinct abstained state.

Decision: Guarded execution abstains before an unsafe effect when identity or join evidence is unsupported.

Tradeoffs and consequences: Completion falls for infeasible cases, but false-safe outcomes are not hidden.

Validation: Six held-out principal/join families count abstention as correct while feasible completion is reported separately.
