# ADR-0004: Unitxt-compatible scenario cards
Status: Accepted

Context: A benchmark is useful only when cases and metrics are portable and bounded.

Alternatives: Ad-hoc fixtures; native Python Unitxt service; a pinned Rust subset.

Decision: `gw-integration-unitxt` accepts bounded cards for graph family, fault, expected state and five declared metrics, pinned to Unitxt 1.27.0.

Tradeoffs and consequences: The subset is reproducible and browser-safe but not a general Unitxt implementation.

Validation: Path traversal, oversized input, schema drift and unknown metrics fail closed; the 36 held-out fixture identities are hashed.
