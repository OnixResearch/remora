## ADDED Requirements

### Requirement: Review schedule last status artifact [r[code-review.scheduled-review-iteration.last-status-artifact]]

The system MUST write a bounded root `review-schedule-last-status.json` artifact for every successfully constructed `review-schedule status` report before fail-on exit enforcement returns a nonzero alert.

#### Scenario: Status sidecar records matched selectors [r[code-review.scheduled-review-iteration.last-status-artifact.scenario.matched-selectors]]

- GIVEN a schedule state directory whose latest root artifacts or pre-run failure sidecar produce a status report
- WHEN an operator runs `review-schedule status --state-dir <dir>` with configured or explicit fail-on selectors
- THEN the CLI MUST write `review-schedule-last-status.json` at the schedule state root
- AND the artifact MUST include bounded stable selector names, matched selector names, status health, alerting state, mode, pre-run failure count, and latest source artifact paths
- AND the artifact MUST be written before returning nonzero for matched fail-on selectors so cron dashboards can explain alerts without parsing stderr
- AND the artifact MUST NOT scan child run directories or include raw provider payloads, raw diffs, provider positions, tokens, or secrets
