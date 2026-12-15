# ADR-0009: Effect leases bind graph, run, node and principal
Status: Accepted

Context: A timeout after commitment makes a blind retry indistinguishable from a new action.

Alternatives: Random idempotency keys; node-only keys; length-delimited SHA-256 lease identity.

Decision: Guarded effects derive a stable key from graph, run, node and principal scope and reuse the first receipt.

Tradeoffs and consequences: Determinism prevents duplicates inside the declared model; a downstream target that ignores the key can still duplicate work.

Validation: Principal changes produce different keys; lost-reply fixtures show one baseline duplicate and zero guarded duplicates.
