## Why

Cron dashboards should find the newest scheduled review rollup without scanning retained child run directories or parsing every schedule artifact. A small top-level latest/index artifact keeps discovery retention-safe and provider-neutral.

## What Changes

- Add a bounded `review-schedule-index.json` artifact next to `review-schedule-report.json` and `review-schedule-rollup.json`.
- Include latest schedule report and latest rollup paths plus bounded retained rollup history.
- Preserve existing schedule report/rollup compatibility and avoid raw provider payloads, diffs, positions, or secrets.

## Capabilities

### Modified Capabilities
- `code-review`: scheduled review runs expose retention-safe dashboard discovery pointers.

## Impact

- Files: `src/cli.rs`, README/operator docs, code-review spec.
- APIs: additive JSON fields/artifact only.
- Testing: focused CLI artifact tests, full workspace verification, OpenSpec validation.
