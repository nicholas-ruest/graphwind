# ADR-0003: ADK 2.0 graph compatibility boundary
Status: Accepted

Context: Google ADK Java 2.0.0 introduced graph routing, joins, loops, retries and suspension on 2026-12-14.

Alternatives: Invent a proprietary graph format; execute Java in-browser; implement a bounded pinned compatibility adapter.

Decision: `gw-integration-adk` imports a documented subset pinned to `0539ae5378…` and rejects unknown joins, effects and cycles.

Tradeoffs and consequences: Users gain a fresh, recognizable graph boundary without a JVM, but Graphwind cannot claim full ADK runtime equivalence.

Validation: Official-shape fixture success and malformed-value rejection tests execute in the fixed gate.
