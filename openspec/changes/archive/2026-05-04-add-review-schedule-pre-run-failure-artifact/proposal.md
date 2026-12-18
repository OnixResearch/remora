## Why

Scheduled review failures that occur before `review-schedule-report.json` is written currently leave cron dashboards with only process stderr. Operators need a bounded machine-readable artifact for configuration, lock, and discovery failures that happen before normal schedule artifacts exist.

## What Changes

- Add a root `review-schedule-pre-run-failure.json` artifact for eligible pre-run failures when `--state-dir` is known.
- Teach `review-schedule status` to surface that artifact when no normal index/rollup summary is available.
- Document safe cron behavior and stable failure-code routing.

## Impact

- Files: `src/cli.rs`, schedule docs, code-review OpenSpec.
- Safety: bounded JSON only; no raw provider payloads, diffs, tokens, or secret-bearing config values.
- Verification: focused schedule tests, full Rust/Nix/OpenSpec checks.
