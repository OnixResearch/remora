# Scheduled review cron example

This example shows the bounded operator sequence for running Changebot scheduled reviews and emitting a compact cron dashboard summary.

## Command sequence

```bash
#!/usr/bin/env bash
set -eu

CONFIG_PATH="/etc/changebot/changebot.json"
STATE_DIR="/var/lib/changebot/review-schedule"

changebot review-schedule \
  --config "${CONFIG_PATH}" \
  --state-dir "${STATE_DIR}" \
  --execute

changebot review-schedule summarize \
  --state-dir "${STATE_DIR}" \
  --format text \
  --fail-on failed,provider_failure,child_review_failure
```

Use `--dry-run` instead of `--execute` when validating queue shape, discovery bounds, reasoning overrides, artifact paths, and retention behavior without resolving provider tokens or calling providers.

## Stable artifacts

Each successful schedule invocation writes these top-level artifacts under `STATE_DIR`:

- `review-schedule-report.json` — per-item status, skipped/failed counts, child artifact paths, and removed retained run directories.
- `review-schedule-rollup.json` — bounded aggregate counts from successful child `review-dashboard.json` artifacts.
- `review-schedule-index.json` — latest schedule/rollup pointers and bounded retained rollup entries.

Successful executed child reviews write bounded artifacts below `STATE_DIR/runs/<safe-repository-and-change-request-id>/`, including `review-dashboard.json`. Dashboard integrations should read `review-schedule-index.json` or `changebot review-schedule summarize` output; they should not scan retained child run directories.

## Failure behavior

`review-schedule` fails closed before provider calls when config, queue bounds, lock acquisition, reasoning overrides, or publication preconditions are invalid. A pre-existing `review-schedule.lock` is an overlap error. Per-item execution failures are recorded in the top-level report and rollup while the scheduler continues to the next bounded item.

`review-schedule summarize` fails closed if `review-schedule-index.json` is missing or points at an unreadable/malformed rollup. Alert on the nonzero exit, command stderr/stdout, and the `STATE_DIR` path. Add `--fail-on failed`, `--fail-on provider_failure`, or comma-separated selectors such as `--fail-on failed,provider_failure,child_review_failure` when cron should fail on classified outcomes without parsing JSON. When artifacts are present, route notifications using `failure_code_counts` codes (`config_error`, `lock_contention`, `provider_failure`, `child_review_failure`, `other`) instead of parsing human `error` strings. Do not include raw provider payloads, diffs, tokens, or token-bearing config values in alerts.

## Expected text summary shape

The text summary is one line intended for cron logs, for example:

```text
review-schedule execute: runs=3 ok=2 failed=1 planned=0 skipped=0 failure_codes=1 dashboards=2 findings=4 escalations=1 comments=2 anchors=9 latest_rollup=/var/lib/changebot/review-schedule-rollup.json
```

Use the default JSON format for machine dashboards that need stable reason-code aggregates.
