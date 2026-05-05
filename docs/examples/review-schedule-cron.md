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
  --config "${CONFIG_PATH}"

changebot review-schedule status \
  --state-dir "${STATE_DIR}" \
  --format text \
  --config "${CONFIG_PATH}"
```

Use `--dry-run` instead of `--execute` when validating queue shape, discovery bounds, reasoning overrides, artifact paths, and retention behavior without resolving provider tokens or calling providers.

## Stable artifacts

Each successful schedule invocation writes these top-level artifacts under `STATE_DIR`:

- `review-schedule-report.json` — per-item status, skipped/failed counts, child artifact paths, and removed retained run directories.
- `review-schedule-rollup.json` — bounded aggregate counts from successful child `review-dashboard.json` artifacts.
- `review-schedule-index.json` — latest schedule/rollup pointers and bounded retained rollup entries.
- `review-schedule-pre-run-failure.json` — best-effort bounded setup failure artifact when config, lock, queue, discovery, or other pre-run setup fails before normal artifacts are completed and `STATE_DIR` is known.
- `review-schedule-last-status.json` — latest bounded `review-schedule status` invocation, including fail-on selectors, matched selectors, health, alerting, pre-run failure count, failure-code counts, and source artifact paths.

Successful executed child reviews write bounded artifacts below `STATE_DIR/runs/<safe-repository-and-change-request-id>/`, including `review-dashboard.json`. Dashboard integrations should read `review-schedule-index.json`, `changebot review-schedule summarize`, or `changebot review-schedule status` output; they should not scan retained child run directories.

## Failure behavior

`review-schedule` fails closed before provider calls when config, queue bounds, lock acquisition, reasoning overrides, or publication preconditions are invalid. A pre-existing `review-schedule.lock` is an overlap error. Per-item execution failures are recorded in the top-level report and rollup while the scheduler continues to the next bounded item.

Use configured `schedule.summary_fail_on` defaults for normal cron routing. Re-run summarize or status with an explicit `--fail-on failed,provider_failure,child_review_failure` selector list when you need to override config defaults for an ad hoc cron check; use `--fail-on pre_run_failure` with status when setup-failure alerts should be routed separately.

`review-schedule summarize` fails closed if `review-schedule-index.json` is missing or points at an unreadable/malformed rollup. `review-schedule status` reads the same root artifacts and reports `health=ok`, `health=degraded`, or `health=alert`; when normal index/rollup artifacts are unavailable it can report `health=alert` and `pre_run_failure_count=1` from `review-schedule-pre-run-failure.json` without parsing stderr. `alert` means the configured or explicit fail-on selectors matched, while `degraded` means failures exist but no selected threshold matched. Alert on the nonzero exit, command stderr/stdout, and the `STATE_DIR` path. Add `--fail-on failed`, `--fail-on pre_run_failure`, `--fail-on provider_failure`, or comma-separated selectors such as `--fail-on failed,provider_failure,child_review_failure` when cron should fail on classified outcomes without parsing JSON. When artifacts are present, route notifications using `failure_code_counts` codes (`config_error`, `lock_contention`, `provider_failure`, `child_review_failure`, `other`) instead of parsing human `error` strings. Do not include raw provider payloads, diffs, tokens, or token-bearing config values in alerts.

## Expected text summary shape

The text summary is one line intended for cron logs, for example:

```text
review-schedule execute: runs=3 ok=2 failed=1 planned=0 skipped=0 failure_codes=1 dashboards=2 findings=4 escalations=1 comments=2 anchors=9 latest_rollup=/var/lib/changebot/review-schedule-rollup.json
review-schedule status: health=alert alerting=true runs=3 ok=2 failed=1 planned=0 skipped=0 pre_run_failures=0 failure_codes=1 dashboards=2 findings=4 comments=2 anchors=9 latest_rollup=/var/lib/changebot/review-schedule-rollup.json
```

Use the default JSON format for machine dashboards that need stable reason-code aggregates.
