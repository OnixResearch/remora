## ADDED Requirements

### Requirement: Scheduled Review Cron Example [r[code-review.scheduled-review-cron-example]]
The system MUST document a bounded operator example for invoking scheduled reviews and summarizing their latest rollup.

#### Scenario: Cron example preserves dashboard boundaries [r[code-review.scheduled-review-cron-example.scenario.boundary]]
- GIVEN an operator needs a cron-friendly scheduled review command sequence
- WHEN they consult the repo-local operator documentation
- THEN the documentation MUST show `review-schedule` followed by `review-schedule summarize --format text`
- AND it MUST name `review-schedule-report.json`, `review-schedule-rollup.json`, and `review-schedule-index.json` as stable artifacts
- AND it MUST say dashboards should use the index or summarize output rather than scanning retained child run directories

#### Scenario: Cron example explains failure behavior [r[code-review.scheduled-review-cron-example.scenario.failure-behavior]]
- GIVEN the scheduled review or summarize command fails
- WHEN the operator follows the example
- THEN the documentation MUST describe fail-closed nonzero exits and alert evidence without including raw credentials or provider payloads
