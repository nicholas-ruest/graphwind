# ADR-0008: Autogenous-style typed repair and rollback
Status: Accepted

Context: Diagnosis without a safe way to test a repair leaves the user with another manual translation step.

Alternatives: Free-form advice; automatic mutation; typed one-change repair with exact revert.

Decision: Graphwind proposes one bounded lease, principal or join mutation, screens its target and stores before/after values for exact rollback.

Tradeoffs and consequences: Repair coverage is intentionally narrow; Graphwind never edits a source repository or promotes automatically.

Validation: Undeclared and no-op mutations reject; apply/revert round trips are tested and visible.
