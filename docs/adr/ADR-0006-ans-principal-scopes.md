# ADR-0006: ANS principal-scoped effects
Status: Accepted

Context: A principal swap is meaningful only if identities and advertised capabilities affect execution.

Alternatives: Cosmetic actor labels; ambient role strings; source-derived Ruvnet Agent Name Service identities.

Decision: Nodes bind to `did:ans:<label>` principals and write effects require the exact declared principal and advertised scope.

Tradeoffs and consequences: The model catches scope drift but does not perform network discovery or authenticate a live agent.

Validation: Invalid names and scope escalation reject before effect commitment; read-only work remains separately modeled.
