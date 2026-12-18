## ADDED Requirements

### Requirement: Scheduled review pre-run failure artifacts [r[code-review.scheduled-review-iteration.pre-run-failure-artifacts]]

The scheduled review CLI MUST write a bounded root pre-run failure artifact when a failure occurs before normal schedule report, rollup, and index artifacts can be completed and a `--state-dir` value is available.

#### Scenario: Pre-run failure emits bounded artifact [r[code-review.scheduled-review-iteration.pre-run-failure-artifacts.scenario.emit]]

- GIVEN `review-schedule --state-dir <dir>` fails during configuration, lock acquisition, queue construction, provider discovery, or other pre-run setup before normal report artifacts are written
- WHEN the failure is classified
- THEN the CLI MUST best-effort write `review-schedule-pre-run-failure.json` under the state directory
- AND the artifact MUST contain stable machine-readable `failure_code`, `health`, `status`, and bounded error text
- AND the artifact MUST NOT include raw provider payloads, raw diffs, provider positions, tokens, or secrets

#### Scenario: Status surfaces pre-run failure [r[code-review.scheduled-review-iteration.pre-run-failure-artifacts.scenario.status]]

- GIVEN the normal `review-schedule-index.json` is absent or unreadable and a bounded pre-run failure artifact exists
- WHEN an operator runs `review-schedule status --state-dir <dir>`
- THEN the CLI MUST emit bounded JSON/text health derived from the pre-run failure artifact
- AND the health MUST be `alert`
- AND the command MUST NOT scan retained child run directories or parse human stderr
