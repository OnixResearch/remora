## MODIFIED Requirements

### Requirement: Scheduled review iteration

Changebot SHALL run bounded scheduled review iterations and expose cron-safe artifacts and summaries.

#### Scenario: Schedule summary fail-on thresholds [r[code-review.scheduled-review-iteration.scenario.summary-fail-on]]

- GIVEN the latest schedule rollup contains failed runs or matching `failure_code_counts`
- WHEN an operator runs `review-schedule summarize --fail-on <selector>` or configures schedule summary fail-on defaults and runs `review-schedule summarize --config <config>` without explicit selectors
- THEN Changebot MUST emit the requested JSON/text summary and return a nonzero exit result when any selected threshold matches
- AND explicit CLI selectors MUST override configured defaults
- AND unknown selectors MUST fail closed during CLI/config validation
- AND selectors MUST be bounded and stable; supported selectors are `failed`, `config_error`, `lock_contention`, `provider_failure`, `child_review_failure`, and `other`
