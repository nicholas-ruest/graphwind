# ADR-0025: Explicit non-claims
Status: Accepted

Context: A visually persuasive simulation can be mistaken for formal verification or production safety evidence.

Alternatives: Marketing-level assurance language; hidden caveats; limits beside results and in every evidence artifact.

Decision: Graphwind states that authored synthetic fixtures test a bounded model only. It is not model checking, runtime equivalence, exactly-once infrastructure, a security certification or production monitoring.

Tradeoffs and consequences: Claims are narrower, making the result credible and falsifiable.

Validation: README, UI, benchmark and release receipt repeat the non-claims; tests prevent a “certified” label.
