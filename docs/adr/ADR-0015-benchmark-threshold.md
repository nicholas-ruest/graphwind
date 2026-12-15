# ADR-0015: Material held-out threshold
Status: Accepted

Context: A mechanism must improve user-visible outcomes, not merely add architecture.

Alternatives: Qualitative demo; any positive gain; a preregistered multi-invariant gate.

Decision: Require zero candidate duplicates, wrong-principal effects, false-safe joins and replay mismatches; at least 90% feasible completion, 30-point correct-outcome gain and at most 20% event overhead.

Tradeoffs and consequences: One failed criterion rejects the mechanism even if averages improve.

Validation: `gw-benchmark::evaluate` computes and tests every threshold over 36 held-out cases.
