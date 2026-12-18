## Why

Review reports now include individual escalation notes with stable `reason_code` values. Dashboards still need to scan the note array to build summaries.

## What Changes

- Add bounded aggregate counts by escalation `reason_code` to `review-report.json`.
- Preserve individual escalation notes and human reasons.
- Keep aggregation provider-neutral and token-free.

## Impact

- `src/cli.rs` report serialization and tests.
- Code-review OpenSpec and operator docs.
