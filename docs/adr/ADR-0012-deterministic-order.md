# ADR-0012: Arrival order is the replay authority
Status: Accepted

Context: Synthetic or provider timestamps can tie, skew or reorder causality.

Alternatives: Sort by time; sort by node name; assign monotonic ordinals at emission.

Decision: Trace events receive contiguous ordinals and receipts hash serialized arrival order.

Tradeoffs and consequences: Cross-process real-time reconstruction is not modeled, but local replays are stable and inspectable.

Validation: Ordinal gaps and receipt mismatch fail replay; the causal scrubber uses ordinals exclusively.
