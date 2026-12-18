## MODIFIED Requirements

### Requirement: Operator stint artifacts [r[hermes-orchestration.operator-stint-artifacts]]

Changebot MUST support a shell-side operator stint workflow that writes bounded, scheduler-friendly artifacts describing the stint objective, selected workflow, repo context snapshot, active OpenSpec queue summary, budget state, stage receipts, and final status under an explicit operator-provided state directory.

#### Scenario: Operator stint sample input is generated [r[hermes-orchestration.operator-stint-artifacts.scenario.sample-input]]

- GIVEN an operator needs to start a fresh stint without hand-authoring the full `OperatorStint` JSON shape
- WHEN the operator runs `operator-stint sample` with explicit repository or output overrides
- THEN Changebot MUST emit a bounded valid `OperatorStint` JSON document that the existing `operator-stint --input` path accepts
- AND the sample path MUST NOT discover provider credentials, tokens, remotes, or mutable output locations from ambient environment state
