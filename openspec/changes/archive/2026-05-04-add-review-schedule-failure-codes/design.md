## Context

`review-schedule` already writes per-run status/error strings, rollup counts, index pointers, and a compact summary. Operators still need a stable field to drive cron alert routing without parsing human messages.

## Decisions

- Add `ReviewScheduleFailureCode` with `config_error`, `lock_contention`, `provider_failure`, `child_review_failure`, and `other` JSON values.
- Add optional `failure_code` to each scheduled run and aggregate `failure_code_counts` rows to rollup/summary output.
- Classify direct child review failures from child run context, and classify known error strings for persisted reports; keep unknowns as `other`.
- Keep classification in the CLI artifact shell, not `changebot-core`.

## Risks

- Text-based fallback classification can drift. Mitigate by using child-run context for scheduled review execution and tests for known lock/provider/config strings.
