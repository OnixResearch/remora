## ADDED Requirements

### Requirement: Schedule summary fail-on thresholds [r[code-review.scheduled-review-iteration.fail-on-thresholds]]

The system MUST allow `review-schedule summarize` to evaluate bounded machine-readable failure selectors and exit nonzero when selected outcomes are present.

#### Scenario: Fail on failed run count [r[code-review.scheduled-review-iteration.fail-on-thresholds.scenario.failed-count]]

- GIVEN the latest schedule rollup contains one or more failed runs
- WHEN `review-schedule summarize --fail-on failed` is executed
- THEN the command MUST fail closed with a nonzero error
- AND the error MUST identify the stable `failed` selector without requiring downstream JSON parsing

#### Scenario: Fail on classified failure code [r[code-review.scheduled-review-iteration.fail-on-thresholds.scenario.failure-code]]

- GIVEN the latest schedule rollup contains a matching `failure_code_counts` row
- WHEN `review-schedule summarize --fail-on provider_failure` is executed
- THEN the command MUST fail closed with a nonzero error
- AND the selector set MUST be bounded to known schedule failure codes plus the aggregate `failed` selector

#### Scenario: Reject unknown selector [r[code-review.scheduled-review-iteration.fail-on-thresholds.scenario.unknown-selector]]

- GIVEN an operator passes an unsupported `--fail-on` selector
- WHEN `review-schedule summarize` validates arguments
- THEN the command MUST fail closed before returning a success summary
