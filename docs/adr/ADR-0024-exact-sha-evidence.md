# ADR-0024: Exact-SHA evidence and deployment
Status: Accepted

Context: Local success, hosted CI and a live demo can accidentally refer to different revisions.

Alternatives: Latest-branch deployment; screenshots without identity; SHA-keyed evidence and dependent Pages deployment.

Decision: CI validates one clean commit, uploads an artifact named by that SHA and only then deploys the same Pages artifact.

Tradeoffs and consequences: Any repair requires a full fresh run; provenance is unambiguous.

Validation: Publication checks local, origin, GitHub API, workflow head and deployment SHA equality before ledger append.
