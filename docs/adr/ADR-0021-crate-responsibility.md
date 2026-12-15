# ADR-0021: One executed responsibility per Rust crate
Status: Accepted

Context: The automation requires at least twenty meaningful crates without artificial re-export shells.

Alternatives: One large core; empty quota crates; focused packages linked by deliberate interfaces.

Decision: Twenty-five crates own models, scheduling, joins, retries, effects, evidence, adapters, benchmark, contract and WASM facade. Every crate has a rule test and appears in the inventory.

Tradeoffs and consequences: Compilation has more packages and interface changes are explicit.

Validation: The fixed script fails if fewer than twenty manifests, sources or executed tests exist.
