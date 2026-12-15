# ADR-0010: Bounded deterministic fault model
Status: Accepted

Context: Random chaos produces hard-to-reproduce demos and can hide selection bias.

Alternatives: Probability-based faults; production interception; one named deterministic fault per rehearsal.

Decision: The first release supports none, pre-effect timeout, post-effect timeout, principal swap and stale join at declared nodes and attempts.

Tradeoffs and consequences: Results replay exactly, but distributed races, provider failures and compound faults remain out of scope.

Validation: Each fault has a fixed firing test and a corresponding browser journey or held-out case.
