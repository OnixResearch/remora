## MODIFIED Requirements

### Requirement: Scheduled review iteration [r[code-review.scheduled-review-iteration]]

Changebot SHALL run bounded scheduled review iterations and expose cron-safe artifacts, summaries, and status checks.

#### Scenario: Schedule status reads root artifacts [r[code-review.scheduled-review-iteration.scenario.status-root-artifacts]]

- GIVEN a schedule state directory with `review-schedule-index.json` pointing at the latest rollup artifact
- WHEN an operator runs `review-schedule status --state-dir <dir>`
- THEN the CLI MUST read only the root index and latest rollup-derived summary data
- AND it MUST emit bounded stable JSON by default plus optional one-line text
- AND it MUST report stable health fields derived from failed runs and configured or explicit fail-on threshold selectors
- AND it MUST NOT scan retained child run directories, raw provider payloads, raw diffs, provider positions, tokens, or secrets
