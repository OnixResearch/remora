## MODIFIED Requirements

### Requirement: Scheduled Review Iteration [r[code-review.scheduled-review-iteration]]

The scheduled review status command MUST expose alerting state through both bounded report data and process exit semantics.

#### Scenario: Status fail-on exits nonzero [r[code-review.scheduled-review-iteration.scenario.status-fail-on-exit]]

- GIVEN a schedule state directory whose latest root artifacts or pre-run failure sidecar produce `alerting=true` for configured or explicit fail-on selectors
- WHEN an operator runs `review-schedule status --state-dir <dir> --fail-on <selector>`
- THEN the CLI MUST use a nonzero exit so cron can alert without parsing JSON
- AND the status report fields and selector names MUST remain bounded and stable
- AND the status path MUST NOT scan child run directories or include raw provider payloads, raw diffs, provider positions, tokens, or secrets
