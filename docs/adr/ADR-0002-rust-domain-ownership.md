# ADR-0002: Rust owns executable semantics
Status: Accepted

Context: Browser presentation must not silently drift from graph, lease, or repair rules.

Alternatives: TypeScript simulator; duplicated Rust/TypeScript rules; Rust/WASM authority.

Decision: Rust owns graph validation, scheduling, faults, effects, benchmarks, persistence validation and repairs. TypeScript renders returned contracts only.

Tradeoffs and consequences: WASM adds build complexity and a larger artifact, but yields one semantic implementation. WASM failure is explicit; no TypeScript fallback may simulate results.

Validation: `gw-contract` and typecheck guard the wire shape; source inventory rejects handwritten runtime JavaScript and non-Rust domain rules.
