## MODIFIED Requirements

### Requirement: Scheduled review iteration [r[code-review.scheduled-review-iteration]]

The scheduled review iteration behavior MUST expose bounded machine-readable status for normal and pre-run failures.

#### Scenario: Pre-run failure status exposes selector and count [r[code-review.scheduled-review-iteration.scenario.pre-run-failure-status-selector]]

- GIVEN `review-schedule --state-dir <dir>` writes `review-schedule-pre-run-failure.json` before normal index and rollup artifacts exist
- WHEN `review-schedule status --state-dir <dir>` is run with or without `--fail-on pre_run_failure`
- THEN the status output MUST include a bounded `pre_run_failure_count` field equal to one
- AND the `pre_run_failure` selector MUST mark the status as alerting without requiring stderr parsing
- AND normal index/rollup-derived status output MUST include `pre_run_failure_count` equal to zero
- AND the output MUST NOT include raw provider payloads, raw diffs, provider positions, tokens, or secrets
