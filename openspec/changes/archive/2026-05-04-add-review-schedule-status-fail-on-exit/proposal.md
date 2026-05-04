## Why

Operators should be able to use `review-schedule status` itself as a cron health gate. Status already computes bounded `alerting` from configured or explicit fail-on selectors, but the process exit does not yet expose that state.

## What Changes

- Make `review-schedule status --fail-on ...` fail closed with a nonzero exit when the computed status is alerting.
- Preserve bounded JSON/text status report shapes and stable selector names.
- Document cron usage for status as an alerting command.

## Impact

- Files: `src/cli.rs`, schedule docs, code-review OpenSpec.
- Testing: focused CLI tests for normal/degraded/alert status, OpenSpec validation, Rust workspace checks.
