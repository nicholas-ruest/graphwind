# ADR-0005: OpenTelemetry-derived causal traces
Status: Accepted

Context: Paired runs need correlatable node and effect events rather than decorative animation.

Alternatives: UI-only timestamps; custom anonymous events; OpenTelemetry Rust spans projected into a bounded wire format.

Decision: Every ordinal event becomes a correlated span with node and principal attributes using OpenTelemetry Rust 0.33.1.

Tradeoffs and consequences: Standard concepts improve interoperability; synthetic deterministic time means Graphwind measures ordering, not wall-clock latency.

Validation: Duplicate span identifiers and orphan parents are rejected; span projection drives the scrubber.
