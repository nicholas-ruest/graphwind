# ADR-0017: Bound all untrusted imports
Status: Accepted

Context: Browser-local parsing is still vulnerable to memory pressure and malicious nesting or identifiers.

Alternatives: Trust local files; stream arbitrary input; enforce byte, node, schema and identifier bounds.

Decision: Snapshots cap at 128 KiB, Unitxt cards at 32 KiB, graphs at 24 nodes, schema names at 64 bytes and ANS labels at 63 bytes.

Tradeoffs and consequences: Some legitimate large workflows require reduction before rehearsal.

Validation: Success and boundary rejection tests cover every selected adapter before state mutation.
