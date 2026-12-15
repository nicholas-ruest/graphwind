# ADR-0011: Rejected input preserves accepted state
Status: Accepted

Context: A malformed import must not destroy the only graph a user can inspect.

Alternatives: Replace then validate; partial merge; validate transactionally before replacement.

Decision: Imports are size-bounded, parsed, version checked and fully validated before the accepted snapshot changes.

Tradeoffs and consequences: Large graphs are rejected and partial recovery is not attempted, favoring clarity over convenience.

Validation: Invalid JSON, unsupported versions and oversize payloads return typed errors; E2E confirms the accepted receipt remains.
