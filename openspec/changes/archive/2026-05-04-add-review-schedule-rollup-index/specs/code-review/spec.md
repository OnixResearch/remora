## MODIFIED Requirements

### Requirement: Scheduled Review Iteration [r[code-review.scheduled-review-iteration]]
The system MUST execute bounded scheduled review iterations from explicit queue config while emitting retention-safe dashboard discovery artifacts.

#### Scenario: Dry run produces planned artifacts [r[code-review.scheduled-review-iteration.scenario.dry-run-planned-artifacts]]
- GIVEN scheduled review is enabled with explicit repositories
- WHEN `review-schedule --dry-run` is invoked
- THEN the system MUST write a top-level schedule report, a bounded rollup artifact, a bounded index artifact, and per-item planned entries without resolving provider tokens or calling providers

#### Scenario: Schedule index points at latest rollup [r[code-review.scheduled-review-iteration.scenario.latest-rollup-index]]
- GIVEN scheduled review writes a schedule report and rollup artifact
- WHEN the schedule iteration completes
- THEN the system MUST write a top-level index artifact with latest schedule report and latest rollup paths
- AND the index MUST include only bounded retained rollup entries
- AND the index MUST NOT include raw diffs, provider payloads, provider positions, or secrets
