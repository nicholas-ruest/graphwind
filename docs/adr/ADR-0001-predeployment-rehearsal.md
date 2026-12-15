# ADR-0001: Pre-deployment rehearsal boundary
Status: Accepted

Context: Agent graphs can look valid while retries or joins produce unsafe effects. Resume Rail already covers interrupted-session recovery.

Alternatives: Build a monitoring console; extend Resume Rail; or test authored graphs before deployment.

Decision: Graphwind is a local-first matched-arm rehearsal studio for authored graphs. It never connects to production or resumes work.

Tradeoffs and consequences: The boundary makes experiments reproducible but cannot observe undeclared runtime behavior. The UI must lead with fault selection and causal comparison.

Validation: `gw-simulator` executes both arms; Playwright proves the seeded rehearsal. Non-claim: a passing rehearsal is not production certification.
