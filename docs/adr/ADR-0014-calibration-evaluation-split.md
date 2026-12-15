# ADR-0014: Calibration and evaluation stay disjoint
Status: Accepted

Context: Choosing thresholds on reported cases would overstate the candidate mechanism.

Alternatives: One fixture pool; leave thresholds adjustable; freeze twelve calibration cases before thirty-six held-out cases.

Decision: Calibration fixes the join threshold and fault mix. Evaluation identities and pass thresholds are hashed before execution.

Tradeoffs and consequences: The authored corpus remains small and synthetic, but the reported result is not selected on its own labels.

Validation: Evidence records calibration/evaluation hashes, counts, thresholds and exact result separately.
