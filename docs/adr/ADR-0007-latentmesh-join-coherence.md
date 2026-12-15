# ADR-0007: LatentMesh-derived join coherence
Status: Accepted

Context: “All predecessors finished” does not prove their branch states agree.

Alternatives: Completion-only joins; exact vector equality; bounded cosine-gap alignment adapted from LatentMesh.

Decision: Join vectors have equal finite dimensions from one to eight and abstain when cosine gap exceeds the calibrated threshold.

Tradeoffs and consequences: This reveals large semantic divergence but embeddings remain authored signals, not truth or equivalence proofs.

Validation: Orthogonal, dimension-mismatched and non-finite states exercise acceptance and rejection paths.
