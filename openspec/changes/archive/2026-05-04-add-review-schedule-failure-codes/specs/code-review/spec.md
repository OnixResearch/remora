## ADDED Requirements

### Requirement: Scheduled review failure classifications [r[code-review.scheduled-review-iteration.failure-classifications]]

The system MUST expose stable machine-readable failure classifications for scheduled review artifacts so cron dashboards do not parse human error strings.

#### Scenario: Child review failure is classified [r[code-review.scheduled-review-iteration.failure-classifications.scenario.child-review]]

- GIVEN a scheduled review item fails while executing the child review orchestration
- WHEN `review-schedule` writes item, rollup, and summary artifacts
- THEN the item MUST include a bounded `failure_code` value
- AND the rollup and summary MUST include stable aggregate `failure_code_counts`

#### Scenario: Known schedule failure families are bounded [r[code-review.scheduled-review-iteration.failure-classifications.scenario.known-families]]

- GIVEN persisted schedule errors for config validation, lock contention, provider access, and unknown failures
- WHEN schedule rollup or summary artifacts classify failures
- THEN the resulting codes MUST be bounded to stable values and MUST NOT copy tokens, raw provider payloads, raw diffs, or secrets
