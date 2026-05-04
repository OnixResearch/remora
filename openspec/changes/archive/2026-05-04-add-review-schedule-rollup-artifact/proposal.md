## Why

Scheduled review runs now emit per-item `review-dashboard.json` artifacts, but cron dashboards still need a bounded queue-level summary without walking every run directory.

## What Changes

- Add a fixed `review-schedule-rollup.json` artifact next to `review-schedule-report.json`.
- Aggregate per-item dashboard counts when present.
- Include bounded status counts and artifact paths without raw provider payloads or secrets.

## Impact

- Files: `src/cli.rs`, review docs, code-review OpenSpec.
- Verification: focused schedule CLI test, full Rust/Nix checks, OpenSpec validation.
