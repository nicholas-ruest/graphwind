# ADR-0019: Motion conveys causality without being required
Status: Accepted

Context: The wind-tunnel animation makes divergence legible but can exclude motion-sensitive or keyboard-only users.

Alternatives: Static tables; animation-only meaning; paired animation and textual trace.

Decision: Every pulse, fault and commit has text/status equivalents, keyboard controls, visible focus and a reduced-motion mode.

Tradeoffs and consequences: Rendering code is more involved, but causality remains understandable without motion or color.

Validation: Playwright covers keyboard navigation and reduced motion; SVGs include title and description.
