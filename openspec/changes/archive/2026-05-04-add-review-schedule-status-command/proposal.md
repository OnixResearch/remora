## Why

Cron operators can run `review-schedule summarize`, but a health check should not require remembering which root artifacts or fail-on policy flags to combine.

## What Changes

- Add a bounded `review-schedule status --state-dir <dir>` command.
- Read only the root schedule index and latest rollup-derived summary data.
- Emit compact JSON/text health fields and classify configured fail-on threshold matches without scanning retained run directories or child provider artifacts.

## Verification

Run focused CLI tests, OpenSpec validation, full Cargo/check/clippy/nextest, `git diff --check`, and `nix flake check -L`.
