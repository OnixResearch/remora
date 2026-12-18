## ADDED Requirements

### Requirement: Review schedule rollup artifact [r[code-review.review-schedule-rollup-artifact]]

Review scheduling MUST write a bounded queue-level rollup artifact for cron dashboards without requiring consumers to parse each item directory or raw provider payload.

#### Scenario: Schedule writes fixed rollup [r[code-review.review-schedule-rollup-artifact.scenario.fixed-rollup]]

- GIVEN `review-schedule` processes one or more queued items
- WHEN it writes the schedule report
- THEN it MUST also write `review-schedule-rollup.json`
- AND the schedule report MUST include the rollup artifact path
- AND the rollup MUST include bounded status counts and available per-run dashboard totals
- AND the rollup MUST NOT include provider secrets, raw provider payloads, raw diffs, or provider-specific position data
