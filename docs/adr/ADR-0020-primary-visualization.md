# ADR-0020: Paired graph wind tunnel is the hero workflow
Status: Accepted

Context: A graph product can collapse into a generic dashboard, table or boxes-and-arrows editor.

Alternatives: Metrics dashboard; node editor; paired animated causal lanes with a divergence scrubber.

Decision: Baseline and guarded pulses traverse the same stages, effect rings anchor commits and the scrubber jumps to the first divergence.

Tradeoffs and consequences: Editing is intentionally bounded to fault and repair controls; general orchestration authoring is not a goal.

Validation: Desktop and mobile screenshots must visibly show both arms, fault, effects and supported/abstained state.
