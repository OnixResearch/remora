## MODIFIED Requirements

### Requirement: Scheduled Review Iteration [r[code-review.scheduled-review-iteration]]

Scheduled review execution MUST provide bounded, cron-safe queue iteration, artifact discovery, retention cleanup, and dashboard summarization without requiring operators to scan child run directories or parse raw provider artifacts.

#### Scenario: Schedule summary reads latest index [r[code-review.scheduled-review-iteration.scenario.summary-latest-index]]

- GIVEN `review-schedule-index.json` points to the latest schedule report and rollup artifact
- WHEN an operator runs `review-schedule summarize --state-dir <dir>`
- THEN the CLI MUST read the index and latest rollup without scanning `runs/`
- AND the output MUST include bounded status, finding, escalation, anchor, comment, reason-code, and latest artifact path fields
- AND the output MUST NOT include raw diffs, provider payloads, provider-specific positions, or secrets
