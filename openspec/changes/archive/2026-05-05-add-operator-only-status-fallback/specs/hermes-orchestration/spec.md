## MODIFIED Requirements

### Requirement: Operator stint artifacts [r[hermes-orchestration.operator-stint-artifacts]]

Changebot MUST support a shell-side operator stint workflow that writes bounded, scheduler-friendly artifacts describing the stint objective, selected workflow, repo context snapshot, active OpenSpec queue summary, budget state, stage receipts, and final status under an explicit operator-provided state directory.

#### Scenario: Operator status works before schedule exists [r[hermes-orchestration.operator-stint-artifacts.scenario.operator-status-without-schedule]]

- GIVEN `operator-stint` has written a valid `operator-stint.json` under an explicit operator state directory
- AND the requested review-schedule state directory has no schedule summary or pre-run-failure artifacts yet
- WHEN the operator runs `review-schedule status --operator-state-dir <operator-dir>`
- THEN Changebot MUST return a bounded operator-only status report instead of failing on the missing schedule summary
- AND fail-on selectors for operator receipt health MUST still produce a nonzero exit when matched
