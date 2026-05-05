## Why

Operators can now use `review-schedule status --fail-on ...` as a cron gate, but dashboards still need a small root artifact that records the latest status invocation and the exact bounded selector names that matched. Without it, cron integrations must parse stderr or rerun status to explain why an alert fired.

## What Changes

- Add a root `review-schedule-last-status.json` artifact written by successful status report construction before fail-on exit enforcement.
- Include bounded selector names, matched selector names, status health, alerting state, and source artifact paths without copying raw provider data.
- Document safe dashboard consumption and failure behavior.

## Impact

- Files: `src/cli.rs`, README/operator/cron docs, code-review OpenSpec.
- Verification: focused status tests, full Rust workspace checks, OpenSpec validation, flake check.
