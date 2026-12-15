# ADR-0023: MIT first-party release
Status: Accepted

Context: The daily application must be consistently distributable under MIT while retaining third-party notices.

Alternatives: Dual license; no repository license; canonical MIT for all first-party packages and UI.

Decision: Root license, Cargo workspace metadata, npm package, README and footer identify MIT and Nicholas Ruest, 2026.

Tradeoffs and consequences: Apache-2.0 dependencies remain under their own terms and are disclosed rather than rewritten.

Validation: The fixed gate checks canonical license text and all first-party metadata for conflicts.
