## Why

Cron dashboards need a stable, bounded way to display the newest scheduled-review state from `review-schedule-index.json` without custom JSON joins or directory scans.

## What Changes

- Add a `review-schedule summarize --state-dir <dir>` CLI path.
- Read `review-schedule-index.json` and the latest `review-schedule-rollup.json`.
- Emit a compact JSON summary suitable for humans and cron dashboards.

## Impact

- Files: `src/cli.rs`, README, operator policy, code-review OpenSpec.
- APIs: CLI-only addition under existing `review-schedule` command.
- Testing: focused CLI fixture test plus full Rust/OpenSpec/Nix checks.
