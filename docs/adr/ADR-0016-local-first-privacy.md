# ADR-0016: Local-first, no-login execution
Status: Accepted

Context: Workflow designs can contain sensitive topology, principals and effect descriptions.

Alternatives: Hosted analysis API; optional telemetry; in-browser WASM with local storage.

Decision: The public demo sends no graph to a backend, needs no account and stores only a versioned local snapshot.

Tradeoffs and consequences: Collaboration and server-side persistence are absent; users control browser storage and exports.

Validation: Network-observing E2E permits only static application assets and records no analytics or API calls.
