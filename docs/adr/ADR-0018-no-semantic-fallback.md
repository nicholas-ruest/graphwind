# ADR-0018: No TypeScript semantic fallback
Status: Accepted

Context: A convenient fallback can make a broken WASM build look like a working product with different rules.

Alternatives: Duplicate simulator in TypeScript; hide the failure; expose an explicit unavailable state.

Decision: If WASM fails to initialize, controls disable and the UI names the failure. TypeScript never fabricates trace results.

Tradeoffs and consequences: A failed asset blocks the product instead of degrading gracefully, preserving evidence integrity.

Validation: Contract tests and a browser failure fixture assert the explicit unavailable state.
